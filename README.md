# LBagent

一款基于 **Rust** 和 **Tauri** 构建的桌面端聊天应用，全面兼容 OpenAI 及各类 API 格式相似的大模型服务商。

---

## 🚀 快速开始（用户）

### 安装
前往 [GitHub Releases](../../releases) 页面下载最新安装包，双击运行并按照常规软件的安装流程操作即可。

### 卸载
如需卸载，请运行 `uninstall.exe`，并在提示时勾选“删除所有相关文件”选项以彻底清理。

> **📂 数据存储**  
> 您的聊天记录、提示词（Prompts）、运行日志以及大模型 API Key 均安全保存在本地目录：  
> `%USERPROFILE%\.lb_agent` （Windows 环境）

---

## 🛠️ 快速开始（开发者）

### 环境准备
请确保本地已安装以下开发工具及对应版本：

| 依赖工具 | 版本要求 |
| :--- | :--- |
| **Node.js** | `22.22.1` |
| **pnpm** | `12.23.0` |
| **Rust** | `1.99.0` |

### 数据库配置
需要在 `src-tauri/` 目录下创建 `.env` 文件，并配置 SQLite 数据库的连接路径。

Windows 环境配置示例：
```env
DATABASE_URL="sqlite://x:/xx/stock.db"
```

---

## 🗺️ 开发计划 (Roadmap)
- [ ] **Function Call (函数调用)**：支持大模型工具调用，实现与外部系统和 API 的深度集成。



A desktop chat application built with Rust and Tauri that supports OpenAI-like providers.

## Quick Start for Users

### Installation

Download the installer from the [GitHub Releases](https://github.com/Nyarla-s/lbagent-Tauri/releases) page and install it like any other application.

### Uninstallation

If you want to uninstall, run `uninstall.exe` and choose the option to remove all files.

> **Data storage:** Your messages, prompts, logs, and LLM API keys are stored at `%USERPROFILE%\.lb_agent` on Windows.

## Quick Start for Developers

### Environment Preparation

You need the following tools installed:

- Node.js `22.22.1`
- pnpm `12.23.0`
- Rust `1.99.0`

You also need to create a `.env` file at `src-tauri/.env` and configure the SQLite database URL. For example, on Windows:

```env
DATABASE_URL="sqlite://x:/xx/stock.db"

## rag and function call are planed
