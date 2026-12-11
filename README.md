# keyTap

A lightweight terminal typing test written in Rust.

## Description

Keytap is a terminal-based typing speed tester that lets you practice typing and measure your speed and accuracy without leaving the terminal. It includes timed and word-based tests, live WPM and accuracy tracking, character highlighting, randomly generated words, and a results screen.It supports Windows, Linux, and macOS.

### Screenshots

![Keytap typing test](assets/screenshot.gif)

## Getting Started

## Dependencies

- Windows, Linux, or macOS.
- A terminal with ANSI color support
- Rust and Cargo if building from source.

### Installing

- Go to the Releaases section of this repository.
- Downloadthe archive for your operating system and architecture.
- Extract the archive to a folder of you choice.
- No additional configuration is required

### Execute program

**Windows**

Open PowerShell in the folder and run or double click:

```powershell
.\keytap.exe
```

**Linux and macOS**

Open a terminal in the folder and run:

```sh
chmod +x keytap
./keytap
```

**Building from source**

Clone this repository, open the project directory, and run:

```sh
cargo run --release
```

**Controls**

| Key | Action |
|---|---|
| Up / Down | Navigate the menu |
| j / k | Navigate the menu |
| Enter | Select a test |
| Backspace | Correct a character |
| Esc | Go back or exit |
| R | Retry the test |
| M | Return to the menu |
| Q | Quit from the results screen |

## Help

- If the interface does not display correctly, try enlarging your terminal window.
- if the executable does not opem, try running it directly from you terminal.
- Make sure you downloaded the correct binary for your operating system and architecture.
- If you encounter a bug, open an issue in this repository

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.