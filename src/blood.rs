use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result, Worktree};

const BLOOD_REPO: &str = "anomalyco/blood";
const BLOOD_LANGUAGE_SERVER_ID: &str = "blood";

struct BloodExtension {
    cached_binary_path: Option<String>,
}

impl BloodExtension {
    fn installed_binary(worktree: &Worktree, shell_env: &[(String, String)]) -> Option<String> {
        if let Some(path) = worktree.which("blood") {
            return Some(path);
        }

        // WASI only preopens the extension work directory, so ask the host
        // `which` delegation to validate candidates outside the sandbox.
        let mut candidates: Vec<String> = Vec::new();
        let mut push_candidate = |path: PathBuf| {
            if let Some(path) = path.to_str() {
                candidates.push(path.to_string());
            }
        };
        if let Some(home) = home_dir(shell_env) {
            push_candidate(home.join(".blood").join("bin").join("blood"));
            push_candidate(home.join(".blood").join("default").join("blood"));
            push_candidate(home.join(".local").join("blood").join("blood"));
            push_candidate(home.join(".local").join("bin").join("blood"));
        }
        if let Some(root) = env_value(shell_env, "BLOOD_HOME") {
            push_candidate(PathBuf::from(root).join("bin").join("blood"));
        }

        candidates
            .into_iter()
            .find_map(|candidate| worktree.which(&candidate))
    }

    fn download_latest_binary(&mut self, language_server_id: &LanguageServerId) -> Result<String> {
        let (platform, arch) = zed::current_platform();
        let host = release_host(platform, arch)?;

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let release = zed::latest_github_release(
            BLOOD_REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )
        .map_err(|error| format!("failed to check for the latest Blood release: {error}"))?;

        let version = release.version.trim_start_matches('v').to_string();
        let asset_name = format!("blood-{version}-{host}.tar.gz");
        let download_url = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .map(|asset| asset.download_url.clone())
            .ok_or_else(|| {
                format!(
                    "the latest Blood release ({}) does not include {asset_name}",
                    release.version
                )
            })?;
        let version_dir = format!("blood-{version}");
        let binary_path = format!("{version_dir}/blood");
        let std_store_proof = format!("{version_dir}/std-store/sysroot.k2");

        let installed = fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file())
            && fs::metadata(&std_store_proof).is_ok_and(|stat| stat.is_file());

        if !installed {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            if fs::metadata(&version_dir).is_ok() {
                fs::remove_dir_all(&version_dir).map_err(|error| {
                    format!("failed to clear incomplete Blood install at '{version_dir}': {error}")
                })?;
            }
            zed::download_file(
                &download_url,
                &version_dir,
                zed::DownloadedFileType::GzipTar,
            )
            .map_err(|error| {
                format!("failed to download Blood {version} ({asset_name}) from {download_url}: {error}")
            })?;
            zed::make_file_executable(&binary_path)
                .map_err(|error| format!("failed to make '{binary_path}' executable: {error}"))?;
        }

        self.remove_other_downloads(&version_dir);
        self.cached_binary_path = Some(binary_path.clone());
        Ok(binary_path)
    }

    fn downloaded_binary() -> Option<String> {
        let mut candidates: Vec<(String, String)> = fs::read_dir(".")
            .ok()?
            .flatten()
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.starts_with("blood-") {
                    return None;
                }
                let binary_path = format!("{name}/blood");
                let std_store_proof = format!("{name}/std-store/sysroot.k2");
                (fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file())
                    && fs::metadata(&std_store_proof).is_ok_and(|stat| stat.is_file()))
                .then_some((name, binary_path))
            })
            .collect();
        candidates.sort_by_key(|entry| version_key(&entry.0));
        candidates.pop().map(|(_, path)| path)
    }

    fn remove_other_downloads(&self, keep_dir: &str) {
        let Ok(entries) = fs::read_dir(".") else {
            return;
        };
        for entry in entries.flatten() {
            let file_name = entry.file_name();
            let Some(name) = file_name.to_str() else {
                continue;
            };
            if name != keep_dir && name.starts_with("blood-") {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }
}

fn home_dir(env: &[(String, String)]) -> Option<PathBuf> {
    env_value(env, "HOME")
        .or_else(|| env_value(env, "USERPROFILE"))
        .map(PathBuf::from)
}

fn expand_tilde(path: String, env: &[(String, String)]) -> String {
    if path == "~" {
        return home_dir(env)
            .map(|home| home.to_string_lossy().into_owned())
            .unwrap_or(path);
    }
    if let Some(rest) = path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        if let Some(home) = home_dir(env) {
            return home.join(rest).to_string_lossy().into_owned();
        }
    }
    path
}

fn version_key(name: &str) -> Vec<u64> {
    name.trim_start_matches("blood-")
        .trim_start_matches('v')
        .split('.')
        .map(|part| {
            part.chars()
                .take_while(|ch| ch.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap_or(0)
        })
        .collect()
}

fn env_value(env: &[(String, String)], key: &str) -> Option<String> {
    env.iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value.clone())
}

fn merge_env(
    mut base: Vec<(String, String)>,
    overrides: Option<&HashMap<String, String>>,
) -> Vec<(String, String)> {
    if let Some(overrides) = overrides {
        for (key, value) in overrides {
            if let Some((_, existing)) = base.iter_mut().find(|(name, _)| name == key) {
                *existing = value.clone();
            } else {
                base.push((key.clone(), value.clone()));
            }
        }
    }
    base
}

fn release_host(platform: zed::Os, arch: zed::Architecture) -> Result<&'static str> {
    match (platform, arch) {
        (zed::Os::Linux, zed::Architecture::X8664) => Ok("linux-x86_64"),
        (zed::Os::Linux, zed::Architecture::Aarch64) => Ok("linux-arm64"),
        (zed::Os::Mac, zed::Architecture::Aarch64) => Ok("macos-arm64"),
        _ => Err(format!(
            "Blood does not publish a prebuilt toolchain for {platform:?}/{arch:?}. Install Blood manually (https://github.com/anomalyco/blood), add `blood` to PATH, or set `lsp.blood.binary.path` in your Zed settings."
        )),
    }
}

impl zed::Extension for BloodExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let (platform, _) = zed::current_platform();
        let shell_env = match platform {
            zed::Os::Mac | zed::Os::Linux => worktree.shell_env(),
            zed::Os::Windows => Vec::new(),
        };

        let mut args = vec!["lsp".to_string()];
        let mut env_overrides: Option<HashMap<String, String>> = None;

        if let Ok(settings) = LspSettings::for_worktree(BLOOD_LANGUAGE_SERVER_ID, worktree) {
            if let Some(binary) = settings.binary {
                if let Some(arguments) = binary.arguments {
                    args = arguments;
                }
                env_overrides = binary.env;
                if let Some(path) = binary.path {
                    return Ok(zed::Command {
                        command: expand_tilde(path, &shell_env),
                        args,
                        env: merge_env(shell_env, env_overrides.as_ref()),
                    });
                }
            }
        }

        let command = if let Some(path) = Self::installed_binary(worktree, &shell_env) {
            path
        } else if let Some(path) = self
            .cached_binary_path
            .clone()
            .filter(|path| fs::metadata(path).is_ok_and(|stat| stat.is_file()))
        {
            path
        } else {
            match self.download_latest_binary(language_server_id) {
                Ok(path) => path,
                Err(error) => {
                    if let Some(path) = Self::downloaded_binary() {
                        self.cached_binary_path = Some(path.clone());
                        path
                    } else {
                        return Err(error);
                    }
                }
            }
        };

        Ok(zed::Command {
            command,
            args,
            env: merge_env(shell_env, env_overrides.as_ref()),
        })
    }
}

zed::register_extension!(BloodExtension);

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn merge_env_overrides_and_appends() {
        let base = env(&[("PATH", "/bin"), ("HOME", "/home/test")]);
        let overrides = HashMap::from([
            ("PATH".to_string(), "/custom/bin".to_string()),
            ("BLOOD_STD_STORE".to_string(), "/store".to_string()),
        ]);
        let merged = merge_env(base, Some(&overrides));
        assert_eq!(env_value(&merged, "PATH").as_deref(), Some("/custom/bin"));
        assert_eq!(env_value(&merged, "HOME").as_deref(), Some("/home/test"));
        assert_eq!(
            env_value(&merged, "BLOOD_STD_STORE").as_deref(),
            Some("/store")
        );
        assert_eq!(merged.len(), 3);
    }

    #[test]
    fn tilde_expansion_uses_home() {
        let shell_env = env(&[("HOME", "/home/test")]);
        assert_eq!(
            expand_tilde("~/bin/blood".to_string(), &shell_env),
            "/home/test/bin/blood"
        );
        assert_eq!(expand_tilde("~".to_string(), &shell_env), "/home/test");
        assert_eq!(
            expand_tilde("/abs/blood".to_string(), &shell_env),
            "/abs/blood"
        );
        assert_eq!(expand_tilde("~/blood".to_string(), &env(&[])), "~/blood");
    }

    #[test]
    fn version_key_orders_numerically() {
        assert!(version_key("blood-0.0.20") > version_key("blood-0.0.9"));
        assert!(version_key("blood-0.1.0") > version_key("blood-0.0.19"));
        assert_eq!(version_key("blood-0.0.19"), vec![0, 0, 19]);
        assert_eq!(version_key("blood-v0.0.19"), vec![0, 0, 19]);
        assert_eq!(version_key("blood-0.0.20-rc1"), vec![0, 0, 20]);
    }

    #[test]
    fn home_dir_prefers_home_and_falls_back() {
        assert_eq!(
            home_dir(&env(&[("HOME", "/home/test")])),
            Some(PathBuf::from("/home/test"))
        );
        assert_eq!(
            home_dir(&env(&[("USERPROFILE", "C:/Users/test")])),
            Some(PathBuf::from("C:/Users/test"))
        );
        assert_eq!(home_dir(&env(&[])), None);
    }
}
