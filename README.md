# GlassCursor

A liquid glass mouse cursor for Windows 11. It magnifies and bends whatever is below it, live, like a small drop of glass.

![Arrow, hand, text cursor and busy ring made of glass on colourful waves](docs/preview.png)

*Drawn with the glass code of the program, much larger than the real cursor.*

## Install

Open PowerShell or Terminal and run:

```powershell
irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1 | iex
```

No administrator rights needed. The cursor starts right away and again at every login. Run the same command to update.

Choose size and strength of the glass:

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1))) -Size 48 -Strength 150
```

| Option | Default | Range |
|---|---|---|
| `-Size` | 32 | 24 to 96 pixels at 100 % scaling, grows with the display scaling |
| `-Strength` | 120 | 0 (flat glass) to 200, higher zooms and bends more |

## Is it safe? Why Windows may warn you

**The program is not code-signed.** A signing certificate costs money every year, which is a lot for a small free project. Windows does not know the publisher, so SmartScreen, Smart App Control or a virus scanner may warn about it or block it. That alone does not mean it is a virus, but you should not have to take my word for it:

- **Read it:** the complete source code is here, about 1,000 lines of Rust without any third-party libraries.
- **See how it was built:** the files in the [releases](https://github.com/hitzjano/GlassCursor/releases) are built from this source by GitHub, not on my computer. The [build logs](https://github.com/hitzjano/GlassCursor/actions) are public.
- **Check the download:** every file has a SHA-256 checksum next to it. The installer compares it and stops if it does not match.
- **Or build it yourself:** see [below](#build-it-yourself).

What it does on your computer: it reads the pixels around the pointer, replaces the cursor image and starts at login. It needs no administrator rights, has no network code, and stores or sends nothing.

## Uninstall

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/hitzjano/GlassCursor/main/install.ps1))) -Uninstall
```

This stops the program, brings your own cursors back and removes the file and the autostart entry.

## Lightweight

- One file of about 300 KB, no dependencies, no runtime, no window, no tray icon
- About 2.2 MB of memory
- About 0.1 % CPU on average

## How it works

The program copies the few pixels around the pointer, bends them and hands the result to Windows as the new image of the current system cursor. Windows still moves the pointer itself, so it does not lag behind the mouse.

During fast movements it shows one fixed picture of frosted glass, which is easier to follow. The live glass returns as soon as the pointer slows down.

The shape of the glass is the surface a drop of water takes on inside the outline of the cursor. It magnifies what is in its middle by half and keeps it in place, the rim bends the picture back towards its surroundings. `src/lens.rs` contains the glass, `src/main.rs` the Windows part.

## Good to know

- Programs that bring their own cursor keep it, for example many games and drawing programs.
- Windows that block screenshots, such as protected video, look black through the glass.
- If the program is killed, the last image stays. `& "$env:LOCALAPPDATA\Programs\GlassCursor\glass-cursor.exe" --stop` brings your own cursors back, and so does logging out and in.

## Build it yourself

```powershell
cargo build --release
```

`tests/smoke.ps1` runs the program on a real desktop and checks every cursor.

## Licence

[MIT](LICENSE). Not affiliated with Apple or Microsoft.
