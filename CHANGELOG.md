# Changelog

All notable changes to `blood-zed` are documented here.

## [0.1.3] - 2027-01-02

### Updated for Blood 0.0.30

- Verified against Blood 0.0.30 (latest compiler release): `blood lsp`
  protocol and capabilities are unchanged (hover, definition,
  document/workspace symbols, folding ranges, `type_mismatch`
  diagnostics) — smoke-tested against the 0.0.30 binary.
- Auto-download now selects the latest compiler release (`v0.0.30`, and
  later CalVer tags such as `v2027.1.1`) from `anomalyco/blood`. The
  repository also publishes tool releases (`bwc`, `blood-tools`, …)
  that sort ahead of the compiler on GitHub's release list, which made
  `latest_github_release` miss the Blood toolchain archives.
- Grammar: pin generated Blood 0.0.30 parser
  `f79ccee0d9553287871b9fb97df063a41a29ebc5` from
  `WillCraig/tree-sitter-blood`. The official
  `anomalyco/tree-sitter-blood` mirror is still at
  `53868306130cb4039580b2d12bf9d57684f93ab8` (2026-12-22). The new
  parser includes the 0.0.23 trailing-block fix and later scanner
  updates. Block string interpolation is still scanned as a flat token.
- Highlights: capture `function.call` on `call_block_expr` so
  paren-less trailing-block calls color as calls.
- Synced the `reference/skills/blood/` snapshot to upstream `v0.0.30`
  (commit `c28f09053cb2fdabfd3bd6ee6aa8222ad3614309`), including the new
  `references/packages.md`.
- `blood test -k <name>` still passes on 0.0.30. Release assets for
  Linux x86-64/arm64 and macOS arm64 keep the downloader's naming and
  layout.
- Extension version bumped to 0.1.3.

## [0.1.2] - 2026-12-26

### Updated for Blood 0.0.24

- Verified against Blood 0.0.24 (latest release): LSP internals changed
  substantially since 0.0.22, but the protocol and capabilities are unchanged
  (hover, definition, document/workspace symbols, folding ranges,
  diagnostics) — smoke-tested against the 0.0.24 binary.
- Synced the `reference/skills/blood/` snapshot to upstream `v0.0.24`
  (commit `41b020de0f8213cccfbd1d538d937ca0eb4b9c1a`); upstream removed
  `gen-std-sig`, `gen-errors`, and `check-examples` from the skill.
- Highlights: `fn_item` query now anchors on the trailing header node so
  `fn Type.method` captures the final segment (`method`), synced from
  upstream dev (#7172) and validated against the pinned grammar.
- Grammar pin unchanged (`53868306130cb4039580b2d12bf9d57684f93ab8`):
  upstream still pins the same rev at v0.0.24. The mirror has not synced
  since 2026-12-22, so the 0.0.23 trailing-block grammar fix (#4445) and
  the 0.0.22 `scanner.c` dot-chain fix will arrive with the next sync.
- Extension version bumped to 0.1.2.

## [0.1.1] - 2026-12-25

### Updated for Blood 0.0.22

- Verified against Blood 0.0.22 (latest release): the `blood lsp` protocol
  and capabilities are unchanged (hover, definition, document/workspace
  symbols, folding ranges, diagnostics) — smoke-tested against the 0.0.22
  binary, including `type_mismatch` diagnostics.
- Synced the `reference/skills/blood/` snapshot to upstream `v0.0.22`
  (commit `0d07ddcf89721ce27cff19f8a346029fc0f28937`).
- Highlights: enum variant names now also capture `@constant`, synced from
  upstream `editors/zed/languages/blood/highlights.scm`.
- Grammar pin unchanged (`53868306130cb4039580b2d12bf9d57684f93ab8`):
  upstream still pins the same rev at v0.0.22 and `grammar.js` is unchanged
  since 0.0.19. The pinned mirror predates upstream's `scanner.c` fixes
  (0.0.22 multiline `assert`/`fail` dot chains; dev #4445 trailing-block
  calls) — those will arrive with the next `tree-sitter-blood` mirror sync.
- Extension version bumped to 0.1.1.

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

[0.1.3]: https://github.com/WillCraig/blood-zed/releases/tag/v0.1.3
[0.1.2]: https://github.com/WillCraig/blood-zed/releases/tag/v0.1.2
[0.1.1]: https://github.com/WillCraig/blood-zed/releases/tag/v0.1.1
[0.1.0]: https://github.com/WillCraig/blood-zed/releases/tag/v0.1.0
