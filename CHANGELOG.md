# Changelog

All notable changes to `blood-zed` are documented here.

## [0.1.0] - 2026-12-22

### Added

- Initial release of the Blood language extension for the Zed editor.
- Tree-sitter grammar integration pinned to `anomalyco/tree-sitter-blood` rev
  `53868306130cb4039580b2d12bf9d57684f93ab8`.
- Syntax highlighting, bracket matching, indentation, outline/symbol queries,
  Vim text objects, and runnable test queries.
- `blood lsp` language server integration with diagnostics, hover,
  go-to-definition, document symbols, workspace symbols, and folding ranges.
- Automatic toolchain discovery on `PATH`, `~/.blood/bin/blood`,
  `~/.blood/default/blood`, `~/.local/blood/blood`, `~/.local/bin/blood`, and
  `$BLOOD_HOME/bin/blood`.
- Automatic download of the latest official Blood release for Linux
  x86-64/arm64 and macOS arm64, with offline fallback to a cached download.
- Language server settings overrides via `lsp.blood.binary.path`,
  `arguments`, and `env`, including `~` expansion.
- Run & test tasks for `blood check`, `blood test`, `blood test current file`,
  and `blood build` with binary fallback outside `PATH`.
- Blood-aware language configuration: line comments, smart brackets, shebang
  detection, `r#` raw identifier support, and tab size.
- Reference snapshot of the upstream Blood skill under
  `reference/skills/blood/`.
- Native unit tests for environment merging, tilde expansion, version sorting,
  and home resolution.
- Live-verified in Zed 1.33.0 on Linux x86-64, including the real
  Install Dev Extension flow, highlighting, hover, diagnostics, runnable
  tests, and official release auto-download.

### Fixed

- Validate installed toolchain candidates through Zed's host `worktree.which`
  delegation instead of local metadata calls (WASI only preopens the extension
  work directory).
- Make tasks find `blood` when `~/.blood/bin` is not on the shell `PATH`.
- Sort cached downloaded toolchains numerically by version.

[0.1.0]: https://github.com/WillCraig/blood-zed/releases/tag/v0.1.0
