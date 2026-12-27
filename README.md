<p align="center">
  <img src="assets/banner.svg" alt="Blood for Zed — A stupidly fast language. A first-class editor experience." width="100%">
</p>

<p align="center">
  <a href="https://github.com/WillCraig/blood-zed/releases"><img alt="GitHub release" src="https://img.shields.io/github/v/release/WillCraig/blood-zed?style=for-the-badge&logo=github&label=release&color=7c3aed"></a>
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-22c55e?style=for-the-badge"></a>
  <a href="https://zed.dev"><img alt="Zed 1.33+" src="https://img.shields.io/badge/Zed-1.33%2B-8b5cf6?style=for-the-badge"></a>
  <a href="https://blood-lang.org"><img alt="Blood 0.0.24" src="https://img.shields.io/badge/Blood-v0.0.24-e11d48?style=for-the-badge"></a>
  <a href="https://github.com/anomalyco/tree-sitter-blood"><img alt="Tree-sitter grammar" src="https://img.shields.io/badge/tree--sitter-grammar-0ea5e9?style=for-the-badge"></a>
  <br>
  <a href="https://github.com/WillCraig/blood-zed/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/WillCraig/blood-zed?style=for-the-badge&logo=github&color=f59e0b"></a>
  <a href="https://github.com/WillCraig/blood-zed/issues/5"><img alt="Zed registry status" src="https://img.shields.io/badge/Zed%20registry-in%20progress-f472b6?style=for-the-badge"></a>
  <a href="https://github.com/WillCraig/blood-zed/issues"><img alt="Issues" src="https://img.shields.io/github/issues/WillCraig/blood-zed?style=for-the-badge&logo=github&color=38bdf8"></a>
</p>

<p align="center">
  <strong>Blood</strong> is a stupidly fast systems language with typed effects, compile-time ownership checking, and built-in verification.<br>
  <strong>blood-zed</strong> brings it into <a href="https://zed.dev">Zed</a> with native Tree-sitter highlighting, <code>blood lsp</code>, runnable tests, and zero-friction toolchain setup.
</p>

<p align="center">
  <a href="https://blood-lang.org"><b>Website</b></a> ·
  <a href="#-quick-start"><b>Quick start</b></a> ·
  <a href="#-what-you-get"><b>Features</b></a> ·
  <a href="#-language-server"><b>Language server</b></a> ·
  <a href="#-grammar--queries"><b>Grammar</b></a> ·
  <a href="https://github.com/WillCraig/blood-zed/issues/5"><b>Registry approval</b></a>
</p>

<p align="center">
  <img src="assets/preview.svg" alt="blood-zed in Zed: syntax highlighting, hover popup, runnable test, and passing test terminal" width="100%">
</p>

> [!WARNING]
> Blood is early pre-alpha and changes without backward compatibility. The
> extension tracks the `anomalyco/tree-sitter-blood` grammar mirror and the
> current `blood lsp` protocol.

## ✨ What you get

| | Feature | Details |
| :-- | :-- | :-- |
| 🎨 | **Tree-sitter highlighting** | Rich syntax colors for namespaces, types, functions, fields, variants, strings, interpolations, attributes, operators, and doc comments. |
| 🧭 | **Outline & navigation** | Symbols for functions, structs, enums, traits, impls, services, layers, bundles, types, constants, namespaces, and tests. |
| 🧠 | **Language server** | `blood lsp` provides diagnostics, hover, go-to-definition, document symbols, workspace symbols, and folding ranges. |
| ▶️ | **Runnable programs & tests** | Inline run indicators on `fn main` and on `test "..."` blocks, bound to `blood run` and `blood test -k <name>`. |
| 🐞 | **Debugging** | Start a CodeLLDB or GDB session from the `fn main` indicator, with breakpoints and inline variable values. |
| ✂️ | **Snippets** | `fn`, `main`, `test`, `prop`, `struct`, `enum`, `impl`, `service`, `layer`, `match`, `provide`, and `derive`. |
| 📋 | **Task recipes** | `blood run current file`, `blood check`, `blood test`, `blood test current file`, and `blood build` — with automatic binary fallback. |
| 📦 | **Auto toolchain** | Finds `blood` on `PATH` or `~/.blood/bin/blood`; otherwise downloads the latest official release for Linux x86-64/arm64 or macOS arm64. |
| 🎯 | **Bracket magic** | Smart brackets for `()`, `[]`, `{}`, `"..."`, `"""..."""`, and `'...'` with string/comment exclusions. |
| 🔤 | **Blood-aware editing** | Comment toggling (`//` and `///`), 4-space indentation, `r#` raw-identifier word characters, and Blood shebang detection. |
| ⌨️ | **Vim text objects** | `af`/`if` for functions, `ac`/`ic` for types/traits/impls/services, and `gc` for comments. |
| 🩸 | **Made for Blood** | Handles `needs { ... }`, `fails { ... }`, `view`, `linear`, `@derive`, contextual keywords, and raw identifiers. |

## 🚀 Quick start

### 1. Get Blood

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh
sh install.sh
export PATH="$HOME/.blood/bin:$PATH"
blood --version
```

Don't have Blood yet? The extension can also auto-download the latest official
release when `blood` isn't found locally.

### 2. Install the extension

**While the Zed registry submission is in progress** ([tracking issue #5](https://github.com/WillCraig/blood-zed/issues/5)):

1. Clone this repository.
2. In Zed, run **`zed: extensions`** → **Install Dev Extension** and choose the
   repository directory.
3. Open a `.blood` file, or a project containing `package.blood` /
   `workspace.blood`.

> Once the registry PR lands, installing will be as simple as searching for
> **Blood** in `zed: extensions`. Star/watch this repo or follow
> [#5](https://github.com/WillCraig/blood-zed/issues/5) for approval updates.

The extension compiles to a small WebAssembly library from `src/blood.rs`
using Zed's `wasm32-wasip2` builder.

## 🧠 Language server

The extension launches **`blood lsp`** in the project worktree. In live Zed
testing it provides:

- ✅ Type/ownership diagnostics with inline squiggles and error counts
- ✅ Hover with signatures and docs
- ✅ Go-to-definition
- ✅ Document and workspace symbols
- ✅ Folding ranges

Point Zed at a specific Binary or tweak its environment:

```json
{
  "lsp": {
    "blood": {
      "binary": {
        "path": "/path/to/blood",
        "arguments": ["lsp"],
        "env": {
          "BLOOD_STD_STORE": "/path/to/std-store"
        }
      }
    }
  }
}
```

`~` is expanded in `binary.path`; `binary.arguments` defaults to `["lsp"]`.

### Toolchain resolution order

1. `lsp.blood.binary.path`
2. `blood` on `PATH`
3. `~/.blood/bin/blood`, `~/.blood/default/blood`, `~/.local/blood/blood`,
   `~/.local/bin/blood`, or `$BLOOD_HOME/bin/blood`
4. Latest downloaded official release in the extension work directory
5. Download the latest `anomalyco/blood` release (Linux x86-64/arm64, macOS arm64)

If you're on another platform, install Blood manually and make sure it's on
`PATH` or set `lsp.blood.binary.path`.

## ▶️ Run & test from Zed

Tests get an inline **▶** run indicator. Clicking it runs the matching task;
`blood test -k "greets"` for example:

```text
$ blood test -k "greets"
ok  listed=0 picked=1 executed=1 passed=1 failed=0 skipped=0 refused=0
✔ Task 'blood test greets' finished successfully
```

Available tasks from the task picker:

| Task | Command |
| :-- | :-- |
| `blood run current file` | Runnable-bound `blood run $ZED_FILE` |
| `blood check` | Type/ownership/lint check |
| `blood test` | Run the project tests |
| `blood test current file` | `blood test $ZED_RELATIVE_FILE` |
| `blood test $ZED_CUSTOM_test_name` | Runnable-bound test filter |
| `blood build` | Build the project |

Tasks resolve `blood` from `PATH`, then `~/.blood/bin/blood`, then
`~/.local/blood/blood`.

## 🐞 Debug from Zed

Set a breakpoint, click the **▶** indicator next to `fn main`, and pick
**debug: blood run current file**. The extension builds the program with
`blood build --dev --symbols` into `.blood/debug/` and starts CodeLLDB, or GDB
if you list it first in the `debuggers` setting. Your own `blood run` tasks get
a debug counterpart too.

Limits today, both from Blood itself:

- Tests can't be debugged: `blood test` leaves no binary to launch.
- `str`, enum, and tuple values show as unavailable in the debugger.

## 🎨 Syntax taste

```blood
namespace shop.cart

/// A line item.
@derive(Copy, Eq)
pub struct Line {
    qty: u64 = 1
}

pub fn Line.total(l: Line) -> u64 {
    l.qty * 3
}

test "line total" {
    let line = Line { qty: 2 }
    assert line.total() == 6
}
```

Highlights include `namespace`, `@derive` attributes, `pub`/`priv` visibility,
contextual keywords, variants, fields, interpolation names, and doc comments.

## 📦 Grammar & queries

- **Grammar**: [`anomalyco/tree-sitter-blood`](https://github.com/anomalyco/tree-sitter-blood),
  pinned in `extension.toml` to rev
  `53868306130cb4039580b2d12bf9d57684f93ab8` (generated `src/parser.c` and
  `src/scanner.c` live at the mirror's root).
- **Queries**: synced from upstream `editors/tree-sitter/queries/` plus Zed
  extras:
  - `languages/blood/highlights.scm`
  - `languages/blood/brackets.scm`
  - `languages/blood/indents.scm`
  - `languages/blood/outline.scm`
  - `languages/blood/textobjects.scm` (Vim text objects)
  - `languages/blood/runnables.scm` (program and test run indicators)
  - `languages/blood/debugger.scm` (inline debugger values)
- **Reference**: `reference/skills/blood/` is a snapshot of the upstream Blood
  skill (language, errors, traps, and checked examples).

Known upstream grammar deviations today: paren-less trailing-block calls without
`()` (for example `std.os.filter { s, mut o => ... }`) and a few other edge
forms can show parser errors, and block string interpolation is scanned as a
flat token. The trailing-block fix (`anomalyco/blood` #4445, released in
0.0.23) and the 0.0.22 `scanner.c` fix for multiline `assert`/`fail` dot
chains are in upstream releases but not in the pinned mirror rev yet (the
mirror last synced 2026-12-22); they will arrive with the next
`anomalyco/tree-sitter-blood` sync and `rev` bump. These are tracked
upstream in `tree-sitter-blood`.

## ✅ Verified in Zed

Originally verified with **Zed 1.33.0** on Linux x86-64, including the real
**Install Dev Extension** flow, `Blood` language detection and highlighting,
outline/indent/bracket/text-object/runnable queries, the inline test run
button, `blood lsp` hover and diagnostics, and clean-work-dir auto-download
of the official Blood release.

Re-verified for **Blood 0.0.24** (`41b020de`, 2026-12-26):

- [x] `blood lsp` 0.0.24 protocol smoke test: capabilities, hover, definition,
  document/workspace symbols, folding ranges, and `type_mismatch` diagnostics
- [x] All `languages/blood/*.scm` queries compile against the pinned grammar
- [x] `blood test -k <name>` runnable task command passes on 0.0.24
- [x] 0.0.24 release assets for Linux x86-64/arm64 and macOS arm64 match the
  downloader's naming and layout expectations
- [x] `cargo test` (4 unit tests), clippy, and `wasm32-wasip2` build pass

## 🛠 Development

```sh
cargo test
cargo build --release --target wasm32-wasip2
```

Zed's extension builder uses `wasm32-wasip2` and compiles the grammar into
`grammars/blood.wasm` with its WASI SDK. Generated artifacts (`extension.wasm`,
`grammars/`, `target/`) are gitignored.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full workflow and
[CHANGELOG.md](CHANGELOG.md) for release history.

## 🗺 Status & roadmap

- **Registry approval**: in progress — [track issue #5](https://github.com/WillCraig/blood-zed/issues/5)
- Next polish: richer runnable/task coverage, grammar sync automation, and
  formatter/LSP feature support as Blood grows
- Contributions, bug reports, and grammar fixes welcome!

## Credits

- **Blood language, compiler, grammar, and editor queries** by
  [Anomaly](https://github.com/anomalyco/blood) (MIT).
- **Zed extension, tests, docs, and flair** by
  [WillCraig](https://github.com/WillCraig).
- See [LICENSE](LICENSE) for the MIT license.

<p align="center">
  <i>Built for the Blood community. Bleed edge, stay fast.</i> 🩸
</p>
