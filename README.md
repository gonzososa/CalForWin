# Cal for Windows

Cal for Windows is a native Rust command-line tool that displays calendars in the terminal.

It provides familiar Unix-style calendar views while fitting naturally into PowerShell and Command Prompt.

## Features

- Display the current month
- Display a month and year
- Display an entire year
- Display the previous, current, and next month
- Use local dates automatically
- Install as `cal.exe` on the Windows `PATH`
- Run without an external runtime

## Installation

Clone the repository and run the installer from PowerShell:

```powershell
git clone https://github.com/gonzososa/CalForWin.git
cd CalForWin
.\install.ps1
```

Restart your terminal after installation. The executable is installed in:

```text
%LOCALAPPDATA%\Programs\cal
```

## Usage

```powershell
cal                 # Current month
cal 12 2026         # December 2026
cal 2026            # Entire year
cal -3              # Previous, current, and next month
cal -y 2026         # Entire year
cal --help          # Command help
```

Month names and weekday labels use the following layout:

```text
December 2026
Su Mo Tu We Th Fr Sa
       1  2  3  4  5
 6  7  8  9 10 11 12
13 14 15 16 17 18 19
20 21 22 23 24 25 26
27 28 29 30 31
```

## Build from Source

Cal for Windows requires Rust and Cargo.

```powershell
rustup default stable-x86_64-pc-windows-msvc
cargo build --release
```

The executable is written to:

```text
target\release\cal.exe
```

To rerun the installer after rebuilding:

```powershell
.\install.ps1
```

## Tests

Run the test suite with:

```powershell
cargo test
```

The tests cover leap-year rules, month lengths, weekday calculation, adjacent-month navigation, argument validation, and calendar rendering.

## Uninstall

Remove the executable:

```powershell
Remove-Item "$env:LOCALAPPDATA\Programs\cal\cal.exe"
```

Then remove `$env:LOCALAPPDATA\Programs\cal` from the user's `Path` environment variable.
