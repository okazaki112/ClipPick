<div align="center">

# 拾零 · ClipPick

**基于 Rust + CPUI 的键盘优先剪贴板工具。全局热键呼出、瞬时面板、直接粘贴到你正在使用的应用——无需鼠标，无云端，无冗余。**

[![版本](https://img.shields.io/badge/版本-0.0.1-14B8A6)](CHANGELOG.md)
[![平台](https://img.shields.io/badge/平台-Windows%2010%2019045%2B%20%2F%2011-lightgrey)](#下载)
[![许可证](https://img.shields.io/badge/许可证-MIT-green)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.89%2B-orange)](https://www.rust-lang.org/)

[English](./README.md) | 简体中文

</div>

> **0.0.1 全新重构。** ClipPick 不再是"需要点击的窗口"。它常驻后台，热键呼出，直接粘贴到当前应用。

## 使用流程

```
复制任意内容  →  Ctrl+Shift+X  →  Ctrl+↓ 选择  →  Ctrl+Enter
                                                    │
                                    文本直接落入你正在输入的应用
```

无需切换窗口，无需"右键复制再粘贴"。双手不离键盘。

## 为什么选择拾零

- **键盘优先** — 对标 Raycast 与 Maccy，搜索、选择、粘贴全程不用鼠标。
- **直接粘贴** — 将条目写入剪贴板，焦点归还当前应用，再用 Win32 `SendInput` 模拟 `Ctrl+V`，文本落到你正在输入的位置。
- **托盘常驻** — 后台运行无窗口。右键托盘图标可打开面板 / 设置 / 退出。
- **轻巧原生** — 纯 Rust + CPUI，纯 CPU 光栅化，无 WebView、无账号、无云端，单个小巧二进制。
- **实时历史** — 复制新内容面板自动刷新，最新一条永远是 `Ctrl+1`。

## 功能

| 功能 | 说明 |
|---|---|
| 全局热键 | 任意位置 `Ctrl+Shift+X` 显示 / 隐藏浮层面板 |
| 快捷粘贴 1–9 | `Ctrl+1`…`Ctrl+9` 直接粘贴第 N 条 |
| 键盘导航 | `Ctrl+↑/↓` 选择，`Ctrl+Enter` 粘贴，`Ctrl+Esc` 关闭 |
| 实时面板 | 无边框、置顶、自动刷新，标题栏可拖动 |
| 系统托盘 | 左键打开面板，右键菜单含 面板 / 设置 / 退出 |
| 自动记录 | 复制的不同内容自动去重记录，最新在前 |
| 隐私忽略 | 按关键词跳过敏感内容（默认 password / 密码 / token / 密钥） |
| 暂停恢复 | 通过托盘或设置临时停止记录 |
| 容量控制 | 50 / 200 / 500 / 1000 条 |
| 持久化 | 保存 / 加载历史到本地文件，导出可读文本 |
| 外观 | 明暗主题 + 三档字号 |

## 下载

从 [Releases](https://github.com/okazaki112/ClipPick/releases/latest) 获取 Windows x64 构建：

- **`clip-pick-windows-x64.exe`** — 独立可执行文件，免安装
- **`clip-pick-portable-windows-x64.zip`** — 程序 + 文档 + 许可证
- **`clip-pick-setup-windows-x64.exe`** — NSIS 安装包（中文界面）

## 开始使用

1. 运行程序，首次启动会自动弹出浮层面板。
2. 复制几段文本，面板自动刷新，最新一条显示为 `Ctrl+1`。
3. 按 `Ctrl+Shift+X` 隐藏 / 呼出；用 `Ctrl+1~9` 直接粘贴，或 `Ctrl+↓` + `Ctrl+Enter`。
4. 在系统托盘找到「拾零 ClipPick」：左键打开面板，右键打开菜单。

> 本应用按设计**没有主窗口**。设置位于托盘菜单 →「设置…」。

## 从源码构建

需要 Rust 1.89+（edition 2024），Windows 环境：

```bash
cargo build --release
cargo test
```

发布产物为 `target/release/clip-pick.exe`。构建与截图均由 GitHub Actions 完成。

## 架构

| 模块 | 职责 |
|---|---|
| `main.rs` | 应用状态、后台常驻（`run_in_background`）、热键/托盘事件分发 |
| `hotkey.rs` | 全局热键注册（`global-hotkey`）+ 事件通道 |
| `tray.rs` | 系统托盘图标与右键菜单（`tray-icon` + `muda`） |
| `panel.rs` | 浮层快捷面板 + Win32 `SendInput` 直接粘贴 |
| `settings.rs` | 设置窗口（唯一的"主"窗口） |
| `model.rs` | 纯数据层：历史、去重、过滤、排序——不依赖 UI/IO |
| `storage.rs` | 本地保存 / 加载（`CP2` 格式）与可读导出 |
| `theme.rs` | 极光青设计令牌 |

## 许可证

MIT — 见 [LICENSE](LICENSE)。
