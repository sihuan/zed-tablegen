# Zed TableGen

> 中文文档:[README.zh-CN.md](README.zh-CN.md)

[Zed](https://zed.dev) extension adding language support for LLVM
[TableGen](https://llvm.org/docs/TableGen/) (`.td`) files.

It pairs a [tree-sitter grammar](https://github.com/tree-sitter-grammars/tree-sitter-tablegen)
for syntax highlighting with the [`tablegen-lsp`](https://github.com/arata-nvm/tablegen-lsp)
language server for completion, diagnostics, go-to-definition, find references,
hover, document symbols, and inlay hints.

## How the language server is obtained

On first use the extension resolves the `tablegen-lsp` server binary in this
order:

1. An explicit path in your Zed settings (`lsp."tablegen-lsp".binary.path`).
2. A `tablegen-lsp` (or `lsp`) binary found on `$PATH`.
3. The matching prebuilt binary downloaded from the
   [`tablegen-lsp` GitHub releases](https://github.com/arata-nvm/tablegen-lsp/releases).
   The released binaries statically link LLVM, so no separate LLVM install is
   needed at runtime.

> Prebuilt binaries exist for Linux (x86_64/aarch64), macOS (Apple Silicon),
> and Windows (x86_64/aarch64). **Intel macOS has no prebuilt binary** — build
> `tablegen-lsp` from source and point `binary.path` at it.

## Install (development extension)

The extension is not yet on the Zed extension registry, so install it as a dev
extension:

1. Clone this repository onto the machine running the **Zed UI**.
2. In Zed: `zed: install dev extension` (command palette) and select the cloned
   directory.

Zed compiles the WASM extension and the tree-sitter grammar locally.

## Using it over Zed Remote / SSH

In Zed remote development the **UI runs on your local machine** while
**language servers run on the remote host**. Zed automatically propagates your
locally-installed extensions to the remote, so:

- Install this extension as a dev extension in your **local** Zed (step above).
- Zed syncs it to the remote and runs it there, where it downloads the
  **remote platform's** `tablegen-lsp` binary (e.g. `x86_64-unknown-linux-gnu`)
  and runs the server next to your code.

You do **not** install anything in the remote's headless server directly.

## Settings

```jsonc
{
  "lsp": {
    "tablegen-lsp": {
      // Optional: use a specific server binary instead of downloading one.
      "binary": {
        "path": "/path/to/tablegen-lsp",
        "arguments": [],
        "env": { "RUST_LOG": "info" }
      },
      // Passed to the server as LSP initializationOptions.
      "initialization_options": {
        "includePath": ["include", "../llvm/include"],
        "defaultSourceRootPath": ""
      }
    }
  }
}
```

- `includePath` — extra directories searched for `include`d `.td` files.
- `defaultSourceRootPath` — a root `.td` file evaluated regardless of which
  file is open. Only files reachable from the source root get full LSP
  features.

## License

MIT
