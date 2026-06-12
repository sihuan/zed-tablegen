# Zed TableGen

为 [Zed](https://zed.dev) 编辑器提供 LLVM [TableGen](https://llvm.org/docs/TableGen/)
(`.td`)文件的语言支持的扩展。

它把 [tree-sitter 语法](https://github.com/tree-sitter-grammars/tree-sitter-tablegen)
(语法高亮)与 [`tablegen-lsp`](https://github.com/arata-nvm/tablegen-lsp)
语言服务器(补全、诊断、跳转定义、查找引用、悬停、文档符号、inlay hints)结合在一起。

> English version: [README.md](README.md)

## 语言服务器从哪里来

首次使用时,扩展按以下顺序解析 `tablegen-lsp` 服务器二进制:

1. Zed 设置中显式指定的路径(`lsp."tablegen-lsp".binary.path`)。
2. `$PATH` 上的 `tablegen-lsp`(或 `lsp`)二进制。
3. 从 [`tablegen-lsp` 的 GitHub releases](https://github.com/arata-nvm/tablegen-lsp/releases)
   下载与当前平台匹配的预编译二进制。这些二进制**静态链接了 LLVM**,运行时无需另外安装 LLVM。

> 预编译二进制覆盖 Linux(x86_64/aarch64)、macOS(Apple Silicon)、
> Windows(x86_64/aarch64)。**Intel 版 macOS 没有预编译二进制** —— 需自行从源码
> 构建 `tablegen-lsp` 并把 `binary.path` 指向它。

## 安装(开发扩展)

该扩展尚未上架 Zed 扩展市场,请以开发扩展方式安装:

1. 把本仓库 clone 到运行 **Zed 界面** 的机器上。
2. 在 Zed 中执行命令 `zed: install dev extension`(命令面板),选择 clone 下来的目录。

Zed 会在本机编译 WASM 扩展和 tree-sitter 语法。

## 在 Zed 远程开发(Remote / SSH)下使用

在 Zed 远程开发中,**界面跑在你的本地机器**,而**语言服务器跑在远程主机**。
Zed 会自动把你本地安装的扩展同步到远程,因此:

- 在你的**本地** Zed 里以开发扩展方式安装本扩展(见上一节)。
- Zed 会把它同步到远程并在那里运行,自动下载**远程平台**对应的 `tablegen-lsp`
  二进制(例如 `x86_64-unknown-linux-gnu`),在你的代码旁运行语言服务器。

你**不需要**在远程的无界面服务进程里单独安装任何东西。

## 配置

```jsonc
{
  "lsp": {
    "tablegen-lsp": {
      // 可选:使用指定的服务器二进制,而不是自动下载。
      "binary": {
        "path": "/path/to/tablegen-lsp",
        "arguments": [],
        "env": { "RUST_LOG": "info" }
      },
      // 作为 LSP initializationOptions 传给服务器。
      "initialization_options": {
        "includePath": ["include", "../llvm/include"],
        "defaultSourceRootPath": ""
      }
    }
  }
}
```

- `includePath` —— 查找被 `include` 的 `.td` 文件时额外搜索的目录。
- `defaultSourceRootPath` —— 一个根 `.td` 文件,无论当前打开哪个文件都从它开始求值。
  只有能从该源根可达的文件才会获得完整的 LSP 功能。

## 许可证

MIT
