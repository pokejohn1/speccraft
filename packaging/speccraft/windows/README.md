# Speccraft installer for Windows

Added by the Speccraft fork; not part of the original WordCraft (whose own packaging is in
`packaging/windows`).

## Make the installer

In PowerShell, in the repository folder (e.g. `C:\dev\speccraft`), after `git pull`:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\speccraft\windows\build-installer.ps1
```

You get, in `dist\speccraft`:

- `Speccraft-0.1.N-setup.msi`: the installer.
- `Speccraft-0.1.N-portable.zip`: `Speccraft.exe` on its own, to run without installing.

N is the number of commits, so each new pull gives a higher version.

The first run takes a while: it builds Speccraft once with the C runtime linked in, so it runs on
computers without the Visual C++ redistributable. `-SkipBuild` packages the last build again.

It needs Rust and git (which you have), and the .NET SDK for WiX, the installer tool. If .NET is
missing the script says how to get it (`winget install Microsoft.DotNet.SDK.8`). If WiX is missing it
installs WiX 5 for your account.

## What the installer does

- Installs for you only, with no administrator rights, to `%LOCALAPPDATA%\Programs\Speccraft`.
- Adds Speccraft to the Start menu and the desktop. The last page offers to start it.
- Double-clicking a `.speccraft` project file opens the project in Speccraft. Word files list
  Speccraft under **Open with**; Word stays their default.
- Installing a newer one replaces the older one. Your settings, projects and masters are left alone.
- It is separate from WordCraft: it never replaces WordCraft, and WordCraft never replaces it.
- Remove it in Settings › Apps like any program.

Speccraft doesn't update itself (it would fetch plain WordCraft). To update, pull, run the script
again and install the new `.msi`.

The installer is not signed, so SmartScreen may warn that the publisher is unknown: choose
**More info › Run anyway**.
