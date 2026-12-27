use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use zed_extension_api::{
    self as zed, serde_json::json, settings::LspSettings, LanguageServerId, Result, Worktree,
};

const BLOOD_REPO: &str = "anomalyco/blood";
const BLOOD_LANGUAGE_SERVER_ID: &str = "blood";

/// How the `blood run current file` task in `languages/blood/tasks.json` ends.
const RUN_FILE: &str = r#"exec "$b" run "$ZED_FILE""#;

/// Sets `$b` to the toolchain, with the same lookup as `languages/blood/tasks.json`.
const FIND_BLOOD: &str = r#"b=$(command -v blood 2>/dev/null || true); [ -n "$b" ] || b="$HOME/.blood/bin/blood"; [ -x "$b" ] || b="$HOME/.local/blood/blood"; [ -x "$b" ] || { echo 'blood not found in PATH, ~/.blood/bin, or ~/.local/blood' >&2; exit 127; }; "#;

const BUILD_ENTRY: &str = r#"exec "$b" build --dev --symbols "$@""#;

/// `blood build` takes an entry such as `app.main`, not a file, so read the
/// file's namespace first.
const BUILD_FILE: &str = r#"f=$1; shift; exec "$b" build --dev --symbols "$(sed -n 's/^namespace *\([A-Za-z0-9_.#]*\).*/\1/p' "$f" | head -n 1).main" "$@""#;

/// `.blood/` is in the `.gitignore` that `blood new` writes.
const DEBUG_BINARY: &str = "$ZED_WORKTREE_ROOT/.blood/debug/zed-$ZED_STEM";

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

/// Turns a `blood run` task into a build with debug symbols, plus the arguments
/// for the program itself. Returns `None` for every other task.
fn debug_build(task: &zed::TaskTemplate) -> Option<(zed::TaskTemplate, Vec<String>)> {
    // Zed splices task arguments into the shell unquoted, so tasks quote them
    // themselves, but it does quote the arguments of a debug build.
    let args: Vec<&str> = task.args.iter().map(|arg| arg.trim_matches('"')).collect();
    let (target, program_args) = match (task.command.as_str(), args.as_slice()) {
        (command, []) if command.ends_with(RUN_FILE) => (Some("$ZED_FILE"), Vec::new()),
        ("blood", ["run", rest @ ..]) => {
            let split = rest.iter().position(|arg| *arg == "--");
            let (run_args, program_args) = match split {
                Some(index) => (&rest[..index], &rest[index + 1..]),
                None => (rest, &rest[rest.len()..]),
            };
            let mut target = None;
            for arg in run_args {
                match *arg {
                    "--dev" | "--release" | "--symbols" => {}
                    flag if flag.starts_with('-') => return None,
                    _ if target.is_some() => return None,
                    entry => target = Some(entry),
                }
            }
            (target, program_args.to_vec())
        }
        _ => return None,
    };

    let is_file = target.is_some_and(|name| name == "$ZED_FILE" || name.ends_with(".blood"));
    let build = if is_file { BUILD_FILE } else { BUILD_ENTRY };
    let mut build_args = vec![
        "-c".to_string(),
        format!("{FIND_BLOOD}{build}"),
        "blood-build".to_string(),
    ];
    build_args.extend(target.map(str::to_string));
    build_args.extend(["-o".to_string(), DEBUG_BINARY.to_string()]);

    let template = zed::TaskTemplate {
        label: format!("{} (debug build)", task.label),
        command: "sh".to_string(),
        args: build_args,
        env: task.env.clone(),
        // The package may sit below the worktree root, and Blood only looks upwards.
        cwd: Some("$ZED_DIRNAME".to_string()),
    };
    Some((
        template,
        program_args.into_iter().map(str::to_string).collect(),
    ))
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

    fn dap_locator_create_scenario(
        &mut self,
        locator_name: String,
        build_task: zed::TaskTemplate,
        resolved_label: String,
        debug_adapter_name: String,
    ) -> Option<zed::DebugScenario> {
        let (template, program_args) = debug_build(&build_task)?;
        let cwd = build_task.cwd.as_deref().unwrap_or("$ZED_WORKTREE_ROOT");
        Some(zed::DebugScenario {
            label: resolved_label,
            adapter: debug_adapter_name,
            build: Some(zed::BuildTaskDefinition::Template(
                zed::BuildTaskDefinitionTemplatePayload {
                    locator_name: Some(locator_name),
                    template,
                },
            )),
            config: json!({ "args": program_args, "cwd": cwd }).to_string(),
            tcp_connection: None,
        })
    }

    fn run_dap_locator(
        &mut self,
        _locator_name: String,
        build_task: zed::TaskTemplate,
    ) -> Result<zed::DebugRequest, String> {
        // `debug_build` always puts the output path last.
        let program = build_task
            .args
            .last()
            .cloned()
            .ok_or("the Blood debug build has no output path")?;
        Ok(zed::DebugRequest::Launch(zed::LaunchRequest {
            program,
            cwd: build_task.cwd,
            args: Vec::new(),
            envs: Vec::new(),
        }))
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

    fn task(command: &str, args: &[&str]) -> zed::TaskTemplate {
        zed::TaskTemplate {
            label: "task".to_string(),
            command: command.to_string(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            env: Vec::new(),
            cwd: None,
        }
    }

    #[test]
    fn debug_build_ignores_other_tasks() {
        assert!(debug_build(&task("cargo", &["run"])).is_none());
        assert!(debug_build(&task("blood", &["test"])).is_none());
        assert!(debug_build(&task("blood", &["run", "--target", "wasm32"])).is_none());
    }

    #[test]
    fn debug_build_splits_entry_and_program_args() {
        let run = task(
            "blood",
            &["run", "--release", "\"app.main\"", "--", "-v", "x"],
        );
        let (build, program_args) = debug_build(&run).unwrap();
        assert!(build.args[1].ends_with(BUILD_ENTRY));
        assert_eq!(build.args[3..], ["app.main", "-o", DEBUG_BINARY]);
        assert_eq!(program_args, ["-v", "x"]);
    }

    #[test]
    fn debug_build_accepts_the_bundled_run_task() {
        let tasks: zed::serde_json::Value =
            zed::serde_json::from_str(include_str!("../languages/blood/tasks.json")).unwrap();
        let run = tasks
            .as_array()
            .unwrap()
            .iter()
            .find(|task| task["tags"][0] == "blood-main")
            .unwrap();
        let command = run["command"].as_str().unwrap();
        assert!(command.starts_with(FIND_BLOOD));

        let (build, _) = debug_build(&task(command, &[])).unwrap();
        assert!(build.args[1].ends_with(BUILD_FILE));
        assert_eq!(build.args[3..], ["$ZED_FILE", "-o", DEBUG_BINARY]);
    }
}
