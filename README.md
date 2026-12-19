# Deskhand

Deskhand lets an AI agent use your Windows PC. It reads apps the way a screen reader does, falls back to OCR for apps that don't expose their controls, and clicks, types and fills in forms. It is an MCP server written in Rust, and everything runs on your machine.

![Deskhand reading, clicking, typing and filling in forms in Calculator and a test form](assets/demo.gif)

## Install

1. Download `deskhand-0.1.0-windows-x64.zip` from [Releases](../../releases) and unzip it to `%LOCALAPPDATA%\Programs\deskhand`.
2. Register it with Claude Code, then restart Claude Code or run `/mcp`:

   ```powershell
   claude mcp add -s user deskhand -- "$env:LOCALAPPDATA\Programs\deskhand\deskhand.exe" mcp
   ```

Other MCP clients work the same way: the command is `deskhand.exe mcp`.

From WSL, register the same Windows exe by its `/mnt/c/...` path. Paths under `/mnt/<drive>/` are translated; files that live only inside WSL have to be copied under `/mnt/c` first.

From source (Rust and the VS Build Tools): `.\scripts\install.ps1 -Register`. For `listen`, download the speech model once with `.\scripts\install.ps1 -SpeechModel base`.

## Use

Ask your agent in plain words:

- *Open Calculator and work out 128 × 46.*
- *Fill in the order form in the open window and stop before Submit.*
- *Record 10 seconds of the screen and tell me what changed.*
- *Listen to what is playing and write down the words.*

## Tools

Two tools cover everything, so the agent's tool list stays short.

`observe` looks at the screen: `elements`, `text`, `screenshot`, `record`, `listen`, `windows`, `monitors`, `apps`, `clipboard`, `status`.

```json
{ "mode": "elements", "window": "Calculator" }
```

`act` runs up to 50 steps in one call and returns what changed: `click`, `type`, `key`, `mouse`, `set`, `focus`, `window`, `pick`, `wait`, `clipboard`, `notify`.

```json
{ "steps": [{ "do": "click", "target": "window:\"Calculator\" >> name:\"Seven\"" }, { "do": "key", "keys": "enter" }] }
```

Add `"background": true` to work behind your windows without using your mouse, keyboard or focus.

## Safety

- **Ctrl+Alt+Esc** stops all input at once. Press it again to resume.
- It waits while you are using the mouse or keyboard, and an overlay shows what it is doing.
- It never touches password managers, admin windows or UAC prompts, or anything on your deny list.

## Config

`%APPDATA%\deskhand\config.toml`. Every key is optional.

```toml
[guard]
deny = [{ process = "keepass.exe" }, { title = "Bank" }]
deny_paths = ['D:\Private']

[act]
background = true

[record]
fps = 30
max_seconds = 120
```

The other sections are `screenshot`, `overlay`, `cursor` and `log`. An invalid file is reported instead of being ignored.

## Compared with Freefall and Skydive clones

Freefall and the OpenSkydive copies are finished voice assistants for macOS. Deskhand is the layer underneath: a tool server for Windows that any MCP client can call. It has no voice front end of its own.

## Develop

```powershell
.\scripts\check.ps1
cargo build --release
```

`check.ps1` runs `cargo fmt --check`, `clippy -D warnings` and the tests.

## License

MIT
