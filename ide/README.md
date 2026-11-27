# Geber Studio

Geber Studio is a Windows desktop IDE for Geber, with a VS Code-inspired dark
workspace: project explorer, multiple editor tabs, syntax colors, line numbers,
run/check actions, integrated Windows command terminal, output, diagnostics,
search, and keyboard shortcuts.

## Install on Windows

The repository contains the Windows installer recipe at
`ide/GeberStudio.iss`. GitHub Actions builds a standalone setup program that
includes the Geber compiler and Python runtime:

1. Open the repository on GitHub and select **Actions → Windows installer → Run
   workflow**.
2. When the workflow finishes, open its run and download the
   `GeberStudio-Windows-Installer` artifact.
3. Run `GeberStudioSetup.exe`. It installs under your Windows user profile and
   does not require administrator rights. Rust and Python do not need to be
   installed on the target PC.

The workflow also builds an installer when a tag named `geber-studio-v*` is
pushed, and runs automatically for changes pushed to `main`. The setup file can
then be downloaded from the run's artifacts or attached to a GitHub Release.

## Run from source

For IDE development, install Python 3.10 or newer with Tkinter and Rust stable.
From the repository root, run:

```powershell
py ide/geber_ide.py
```

The source version calls Cargo to build/run the compiler if no bundled Geber
executable is present. Open a folder using **Открыть папку**, then double-click
a `.gbr` file in the explorer. **F5** runs the current file;
**Ctrl+Shift+B** checks its syntax. Ctrl+N, Ctrl+O, Ctrl+S, and Ctrl+W create,
open, save, and close tabs. Ctrl+F searches in the active editor. The **Терминал**
panel runs Windows shell commands with the project folder as its working folder.

## Current language support

The compiler currently supports `program "title"`, `start`, `show "text"`, and
`finish`. Variables, calculations, and the chemistry library are not yet
callable from `.gbr` programs. The IDE is a complete editor shell around the
current language milestone; it does not pretend that unfinished language
features already work.

## Build the installer locally

On Windows with stable Rust, Python, PyInstaller, and Inno Setup installed:

```powershell
cargo build --release --manifest-path compiler/Cargo.toml
New-Item -ItemType Directory -Force ide/bundle/compiler | Out-Null
Copy-Item compiler/target/release/geber.exe ide/bundle/compiler/geber.exe
python -m pip install pyinstaller
pyinstaller --noconfirm --clean --onefile --windowed --name GeberStudio --add-data "ide/bundle/compiler/geber.exe;compiler" ide/geber_ide.py
New-Item -ItemType Directory -Force dist/installer | Out-Null
iscc ide/GeberStudio.iss
```
