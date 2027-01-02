# Contributing to blood-zed

Thanks for helping make Blood feel native in Zed! 🩸

## Development setup

Requirements:

- Zed 1.33+ (Linux x86-64/arm64 or macOS arm64)
- Rust with the `wasm32-wasip2` target
- Git and `clang` (Zed's extension builder downloads its own WASI SDK for the
  Tree-sitter grammar on first dev install)

```sh
rustup target add wasm32-wasip2
cargo test
cargo build --release --target wasm32-wasip2
```

To try your changes in Zed:

1. Open `zed: extensions`.
2. Click **Install Dev Extension** and select this repository.
3. Open a `.blood` file (or `package.blood` / `workspace.blood`).

After changing Rust code, run **`zed: extensions` → Blood → Rebuild** (or
reinstall the dev extension). Editing queries or `languages/blood/*` may
require rebuilding/reloading the extension.

## Checks before opening a PR

```sh
cargo fmt --check
cargo clippy --release --target wasm32-wasip2 -- -D warnings
cargo test
cargo build --release --target wasm32-wasip2
```

Validate the manifests:

```sh
python3 - <<'PY'
import json, tomllib
tomllib.load(open("extension.toml", "rb"))
tomllib.load(open("languages/blood/config.toml", "rb"))
json.load(open("languages/blood/tasks.json"))
PY
```

Validate queries against the pinned Tree-sitter grammar if you change `.scm`
files. From a `tree-sitter-blood` checkout:

```sh
for q in languages/blood/*.scm; do
  tree-sitter query "$q" path/to/file.blood >/dev/null || exit 1
done
```

## Updating the grammar or queries

- Grammar: prefer `https://github.com/anomalyco/tree-sitter-blood` when that
  mirror is current. Blood 0.0.30 is pinned to the generated snapshot at
  `https://github.com/WillCraig/tree-sitter-blood` because the official
  mirror has not synced since 2026-12-22. Bump `rev` in `extension.toml`
  when the grammar updates.
- Upstream query source:
  `editors/tree-sitter/queries/` in `anomalyco/blood`. Copy changes into
  `languages/blood/`; keep Zed-specific `textobjects.scm`, `runnables.scm`,
  `tasks.json`, and `config.toml` in sync.
- Refresh `reference/skills/blood/` when the upstream Blood skill changes.

## Design notes

- **WASI sandbox:** extension code can only open paths inside its work
  directory. Use `worktree.which(...)` (host delegation) for paths outside the
  sandbox, and use relative paths inside the work directory for downloads.
- **Toolchain resolution:** keep the order documented in the README; avoid
  breaking offline fallback to cached downloads.
- **Language server id:** `blood` (settings live at `lsp.blood.*`).
- **No hosted CI yet:** GitHub Actions is blocked by account billing, so run
  the checks locally and include results in your PR.

## Reporting issues

Please include:

- Zed version and OS/architecture
- `blood --version` (or "auto-downloaded")
- A minimal `.blood` snippet or screenshot
- Relevant lines from Zed's log (`zed: open log`)

Security issues should follow standard responsible disclosure practices rather
than public issues.
