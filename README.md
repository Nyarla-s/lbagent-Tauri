# LBagent

A desktop chat application built with Rust and Tauri that supports OpenAI-like providers.

## Quick Start for Users

### Installation

Download the installer from the [GitHub Releases](https://github.com/your-username/your-repo/releases) page and install it like any other application.

> **Note:** Remember to replace the link with your actual repository URL.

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

### rag and function call are planed