<img src="assets/icon.svg" width="64" height="64" alt="">

# blood-zed

Zed language extension for [Blood](https://blood-lang.org), a fast systems
language with typed effects, compile-time ownership checking, and built-in
verification.

## Features

- **Syntax highlighting** via the `tree-sitter-blood` grammar.
- **Outline and symbol navigation** for functions, structs, enums, traits,
  impls, services, types, constants, namespaces, and tests.
- **Bracket matching, auto-closing pairs, indentation, and comment toggling.**
  Blood only has `//` and `///` line comments; `/* ... */` is not valid.
- **Text objects** in Vim mode (`af`/`if`, `ac`/`ic`, `gc`).
- **Runnable tests** for `test "..." { ... }` (inline run indicator) and tasks
  for `blood check`, `blood test`, `blood test current file`, and `blood build`.
  Tasks use `blood` from `PATH`, falling back to `~/.blood/bin/blood` and
  `~/.local/blood/blood`.
- **Language server** (`blood lsp`): diagnostics, hover, go-to-definition,
  document symbols, workspace symbols, and folding ranges.
- **Automatic toolchain discovery/download** (Linux x86-64/arm64 and macOS
  arm64): uses `blood` from `PATH` or `~/.blood/bin/blood` if present, otherwise
  downloads the latest official Blood release with its `std-store`.

> Blood is early pre-alpha and changes without backward compatibility. The
> extension tracks the `anomalyco/tree-sitter-blood` grammar mirror and the
> current `blood lsp` protocol.

## Installing

### Local development

1. Clone this repository.
2. In Zed, run **`zed: extensions`** → **Install Dev Extension** and choose the
   repository directory.
3. Open a `.blood` file, or a project containing `package.blood` /
   `workspace.blood`.

The extension compiles to a small WebAssembly library from `src/blood.rs`.

### Toolchain and language server

If `blood` is already installed with the official installer, the extension
finds `~/.blood/bin/blood` automatically. Otherwise it downloads the latest
`anomalyco/blood` release into the extension's working directory on first LSP
start. Only Linux x86-64/arm64 and macOS arm64 have prebuilt archives; on other
platforms install Blood manually and make sure `blood` is on `PATH`, or point
Zed at it:

```json
{
  "lsp": {
    "blood": {
      "binary": {
        "path": "/path/to/blood",
        "arguments": ["lsp"]
      }
    }
  }
}
```

`lsp.blood.binary.env` can add or override environment variables. The server
is launched as `blood lsp` in the project worktree.

To install Blood manually:

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh
sh install.sh
export PATH="$HOME/.blood/bin:$PATH"
```

## Grammar and queries

- Grammar: [`anomalyco/tree-sitter-blood`](https://github.com/anomalyco/tree-sitter-blood),
  pinned in `extension.toml` to rev `53868306130cb4039580b2d12bf9d57684f93ab8`
  (the mirror contains the generated `src/parser.c` and `src/scanner.c` at its
  root).
- Query files in `languages/blood/` are synced from
  `editors/tree-sitter/queries/` in [`anomalyco/blood`](https://github.com/anomalyco/blood)
  with `textobjects.scm` and `runnables.scm` added for Zed. When upstream
  queries change, copy them over and bump the grammar `rev` if needed.
- `reference/skills/blood/` contains the upstream Blood skill snapshot for
  reference.

Known grammar deviations from the compiler today: paren-less trailing-block
calls without `()` (for example `std.os.filter { s, mut o => ... }`) and a few
other edge forms can show parser errors, and block string interpolation is
scanned as a flat token. These are upstream tree-sitter grammar limitations.

## Development

```sh
cargo test
cargo build --release --target wasm32-wasip2
```

Zed's extension builder uses the `wasm32-wasip2` target and compiles the
grammar into `grammars/blood.wasm` with its WASI SDK. Those generated artifacts
(`extension.wasm`, `grammars/`) are gitignored.

Quick query checks with the `tree-sitter` CLI from a `tree-sitter-blood`
checkout (or clone it next to this repository):

```sh
for q in languages/blood/*.scm; do
  tree-sitter query "$q" /path/to/some.blood >/dev/null
done
```

## Credits

Blood language, grammar, and editor queries are by
[Anomaly](https://github.com/anomalyco/blood) (MIT). See [LICENSE](LICENSE).
