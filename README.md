# GlassCursor

A liquid glass mouse cursor for Windows 11. It bends whatever is below it, live, like a small drop of glass.

![Text cursor, arrow, hand, busy ring and move cursor bending the lines below them](docs/preview.png)

*Enlarged three times, taken on Windows 11.*

## Install

Open PowerShell or Terminal and run:

```powershell
irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1 | iex
```

No administrator rights needed. The cursor starts right away and again at every login. Run the same command to update.

Choose size and distortion:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1))) -Size 48 -Strength 150
```

| Option | Default | Range |
|---|---|---|
| `-Size` | 40 | 24 to 96 pixels at 100 % scaling, grows with the display scaling |
| `-Strength` | 120 | 0 (no distortion) to 200 |

## Uninstall

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1))) -Uninstall
```

This stops the program, brings your own cursors back and removes the file and the autostart entry.

## Lightweight

- One file of about 300 KB, no dependencies, no runtime, no window, no tray icon
- About 4 MB of memory
- 1 to 3 % of one CPU core while the mouse moves, close to 0 % while it rests (measured on GitHub's Windows machines)

## How it works

The program copies the few pixels around the pointer, bends them and hands the result to Windows as the new image of the current system cursor. Windows still moves the pointer itself, so it does not lag behind the mouse.

The shape of the glass is the surface a drop of water takes on inside the outline of the cursor. The middle shows the original pixels one to one and stays sharp, only the rim bends. `src/lens.rs` contains the glass, `src/main.rs` the Windows part.

Nothing is stored or sent. The program has no network code, only the installer downloads something.

## Good to know

- Programs that bring their own cursor keep it, for example many games and drawing programs.
- Windows that block screenshots, such as protected video, look black through the glass.
- If the program is killed, the last image stays. `& "$env:LOCALAPPDATA\Programs\GlassCursor\glass-cursor.exe" --stop` brings your own cursors back, and so does logging out and in.
- The file is not signed. Smart App Control, if it is turned on, may block it.

## Build it yourself

```powershell
cargo build --release
```

`tests/smoke.ps1` runs the program on a real desktop and checks every cursor.

## Licence

[MIT](LICENSE). Not affiliated with Apple or Microsoft.
