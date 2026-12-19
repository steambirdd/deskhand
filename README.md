# Deskhand

Deskhand lets an AI agent use your Windows PC. It is an MCP server written in Rust, and everything runs on your machine.

![Deskhand reading, clicking, typing and filling in forms in Calculator and a test form](assets/demo.gif)

## What it can do

- Read any app's screen, with OCR for apps that hide their controls
- Click, type, press keys, drag and fill in forms
- Take screenshots and record the screen
- Work in the background without taking your mouse or keyboard

## Install

1. Download `deskhand-0.1.0-windows-x64.zip` from [Releases](../../releases) and unzip it to `%LOCALAPPDATA%\Programs\deskhand`.
2. Add it to Claude Code, then restart Claude Code:

   ```powershell
   claude mcp add -s user deskhand -- "$env:LOCALAPPDATA\Programs\deskhand\deskhand.exe" mcp
   ```

Other MCP clients use the same command: `deskhand.exe mcp`.

## Use

Ask your agent in plain words:

- *Open Calculator and work out 128 × 46.*
- *Fill in the form in the open window and stop before Submit.*
- *Take a screenshot of my screen and tell me what's on it.*

Press **Ctrl+Alt+Esc** at any time to stop it.

## License

MIT
