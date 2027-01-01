# ascii

A terminal tool for exploring ASCII codes and converting text to decimal, `0x`-prefixed hexadecimal, or 8-bit binary.

On an interactive terminal, running `ascii` opens a full-screen UI with a searchable code table and a live Convert view. `-s` prints the compact table instead, and `-c` keeps the script-friendly terminal converter.

It is written in Rust with Ratatui and Crossterm.

## Installation

You can either download a pre-built Windows executable or build from source on Windows, macOS, or Linux.

### Option 1: Download a pre-built binary (Windows)

Pre-built Windows executables are published on the [Releases page](https://github.com/RLangit/TUI-Ascii-Table/releases/latest).

1. Open the [latest release](https://github.com/RLangit/TUI-Ascii-Table/releases/latest) and download `ascii.exe` from the **Assets** section.
2. Run it directly from the download folder:
   ```powershell
   .\ascii.exe
   ```
3. To run it from anywhere, put `ascii.exe` on your `PATH`. For example, in PowerShell:
   ```powershell
   New-Item -ItemType Directory -Force "$env:USERPROFILE\bin" | Out-Null
   Copy-Item .\ascii.exe "$env:USERPROFILE\bin\ascii.exe"
   ```
   Then add `%USERPROFILE%\bin` to your user `PATH` and open a new terminal:
   ```powershell
   $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
   [Environment]::SetEnvironmentVariable("Path", "$userPath;$env:USERPROFILE\bin", "User")
   ```
   Check that it works:
   ```powershell
   ascii --help
   ```

If no pre-built binary is available for your platform, use the build-from-source instructions below.

### Option 2: Build from source

You need a recent stable [Rust toolchain](https://rustup.rs/) (the project uses Rust edition 2024) and a working C linker.

- **Windows:** install the MSVC C++ build tools (for example, Visual Studio Build Tools with the "Desktop development with C++" workload) or use a GNU Rust toolchain.
- **macOS:** install the Xcode Command Line Tools.
- **Linux:** install a C compiler such as `gcc` or `clang`.

Clone the repository, build the release binary, and run it:

```sh
git clone https://github.com/RLangit/TUI-Ascii-Table.git
cd TUI-Ascii-Table
cargo build --release
```

The executable is written to `target/release/ascii.exe` on Windows and `target/release/ascii` on macOS and Linux. You can run it straight from there:

```powershell
.\target\release\ascii.exe
```

```sh
./target/release/ascii
```

To install it into Cargo's binary directory (which is already on your `PATH` when using `rustup`):

```sh
cargo install --path .
```

Then run `ascii` from any folder.

If you prefer to copy the binary manually, put it in a directory on your `PATH`:

```powershell
New-Item -ItemType Directory -Force "$env:USERPROFILE\bin" | Out-Null
Copy-Item .\target\release\ascii.exe "$env:USERPROFILE\bin\ascii.exe"
```

```sh
install -Dm755 target/release/ascii ~/.local/bin/ascii
```

You can also try the program without installing it:

```sh
cargo run --release
cargo run --release -- -s
cargo run --release -- -c
```

The `--` separates Cargo's flags from the program's flags.

## Quick start

Once installed, run:

```powershell
ascii                    # open the full-screen ASCII UI
ascii -s                 # print the compact ASCII table
ascii -c                 # convert text to decimal codes
ascii -c -x              # convert text to 0x-prefixed hexadecimal codes
ascii -c -b              # convert text to 8-bit binary codes
ascii --help             # show help
```

## Usage

```text
ascii                     Open the full-screen ASCII table UI
ascii -s                  Print the simple ASCII table
ascii -c                  Convert text to decimal codes in the terminal
ascii -c -x               Convert text to 0x-prefixed hex codes in the terminal
ascii -c -b               Convert text to 8-bit binary codes in the terminal
ascii --help              Show help
```

| Flag | Meaning |
| --- | --- |
| `-s`, `--simple` | Print the compact 26-line ASCII table instead of opening the UI |
| `-c`, `--convert` | Use the terminal converter instead of the UI |
| `-x`, `--hexa` | Output `0x`-prefixed hexadecimal codes instead of decimal (requires `-c` / `--convert`) |
| `-b`, `--binary` | Output 8-bit binary codes instead of decimal (requires `-c` / `--convert`) |
| `--help` | Show help |

Short flags can be combined:

```powershell
ascii -cx                 # same as ascii -c -x (hexadecimal)
ascii -cb                 # same as ascii -c -b (binary)
ascii -sc                 # same as ascii -c: -s only skips the UI
ascii -scx                # same as ascii -c -x
ascii -scb                # same as ascii -c -b
```

`-x` is **hexadecimal mode** (its long form is `--hexa`), and `-b` is **binary mode**. They cannot be used together. Use `--help` for help; `-h` is not a flag and is rejected as an unknown option.

With no flags, `ascii` checks whether input and output are interactive terminals:

- Both are terminals: open the full-screen UI.
- Either is piped or redirected: print the simple ASCII table, with no escape codes. This keeps `ascii | ...` and non-interactive scripts working.

`-s` / `--simple` always prints the simple table. `-c` / `--convert` always uses the terminal converter, even on a terminal.

## Full-screen UI

Run `ascii` in a terminal at least 80 columns wide and 24 rows tall. On Windows, Windows Terminal or a modern PowerShell console is recommended. The UI uses the alternate screen, restores the terminal on exit or panic, and redraws when the window is resized.

There are two focused views. `Tab` (or `Shift+Tab`) switches between them. `Ctrl+C` quits from either view.

### Table view

The Table view starts with all 128 codes and a selectable list alongside a details pane:

```text
 ascii   [Table]   Convert                                             128 codes
┌ Codes ────────────────────────────────────┐ ┌ Selected ──────────────────────┐
│  DEC HEX  CHAR NAME                       │ │ NUL                            │
│▸   0 0x00 NUL  Null                      █│ │ Null                           │
│    1 0x01 SOH  Start of Heading          █│ │                                │
│    2 0x02 STX  Start of Text             ││ │ Decimal   0                    │
│    3 0x03 ETX  End of Text               ││ │ Hex       0x00                 │
│    4 0x04 EOT  End of Transmission       ││ │ Octal     000                  │
│    5 0x05 ENQ  Enquiry                   ││ │ Binary    00000000             │
│    6 0x06 ACK  Acknowledge               ││ │                                │
│    7 0x07 BEL  Bell                      ││ │ Category  Control              │
│    8 0x08 BS   Backspace                 ││ │                                │
│    9 0x09 HT   Horizontal Tab            ││ │                                │
│   10 0x0A LF   Line Feed                 ││ │                                │
│   11 0x0B VT   Vertical Tab              ││ │                                │
│   12 0x0C FF   Form Feed                 ││ │                                │
│   13 0x0D CR   Carriage Return           ││ │                                │
│   14 0x0E SO   Shift Out                 ││ │                                │
│   15 0x0F SI   Shift In                  ││ │                                │
│   16 0x10 DLE  Data Link Escape          ││ │                                │
│   17 0x11 DC1  Device Control 1          ││ │                                │
└───────────────────────────────────────────┘ └────────────────────────────────┘
 Selected  NUL  Null  0  0x00
 ↑↓/jk Move  gg/G Top/Bottom  PgUp/PgDn Page  / Filter  Tab Convert  q Quit
```

- Columns show the decimal value, `0x` hex value, character abbreviation or literal, and full name. Space is `SP`; controls use their standard abbreviations; code 127 is `DEL`.
- The selected row has a `▸` marker and a reversed highlight. A scrollbar appears when the list is longer than the window.
- The details pane shows the selected symbol, name, decimal, `0x` hex, three-digit octal, eight-bit binary, and category (`Control`, `Whitespace`, `Printable`, or `Delete`).

#### Filtering

Press `/` to edit the filter. Matching happens as you type, and the match count updates in the header.

- Matching is case-insensitive and checks the start of the decimal value, the `0x` hex value, the two hex digits, the symbol, every word in the name, or the exact category name.
- Several space-separated terms must all match. For example, `uppercase letter a` finds code 65, `0x4` finds codes `0x40`–`0x4F`, `tab` finds Horizontal Tab and Vertical Tab, `space` finds code 32, and `printable` lists printable characters.
- `Enter` applies the filter and returns focus to the list. `Esc` clears it. `Ctrl+U` clears the filter text while editing.
- Pressing `/` again edits the applied filter with the cursor at the end.
- If nothing matches, both panes explain how to clear the filter.
- `gg` and `G` jump to the first and last match of the current filter (or of the full table when no filter is applied).

| Key | Action in Table view |
| --- | --- |
| `↑` / `↓`, `k` / `j` | Move selection one row |
| `gg` | Jump to the top of the list (vim style: press `g` twice) |
| `G` | Jump to the bottom of the list |
| `PgUp` / `PgDn` | Move one page |
| `Home` / `End` | Jump to first / last match |
| `/` | Edit the filter (or apply it with `Enter`) |
| `Esc` | Clear the filter |
| `Tab`, `Shift+Tab` | Switch to Convert view |
| `q` | Quit |

A single `g` waits for the second `g`; pressing any other key cancels it and runs that key normally. While the filter is being edited, typing `q` enters `q` in the filter and `g` enters `g`; use `Ctrl+C` to quit.

### Convert view

Press `Tab` in Table view to open the Convert view. Type printable ASCII text and see decimal, `0x`-prefixed hexadecimal, and 8-bit binary codes update live:

```text
 ascii    Table   [Convert]                                      Live conversion
┌ Input ───────────────────────────────────────────────────────────────────────┐
│ > Hi there                                                                   │
└──────────────────────────────────────────────────────────────────────────────┘
┌ Decimal ─────────────────────────────────────────────────────────────────────┐
│ 72 105 32 116 104 101 114 101                                                │
│                                                                              │
│                                                                              │
│                                                                              │
└──────────────────────────────────────────────────────────────────────────────┘
┌ Hexadecimal (0x) ────────────────────────────────────────────────────────────┐
│ 0x48 0x69 0x20 0x74 0x68 0x65 0x72 0x65                                      │
│                                                                              │
│                                                                              │
│                                                                              │
└──────────────────────────────────────────────────────────────────────────────┘
┌ Binary ──────────────────────────────────────────────────────────────────────┐
│ 01001000 01101001 00100000 01110100 01101000 01100101 01110010 01100101      │
│                                                                              │
│                                                                              │
│                                                                              │
└──────────────────────────────────────────────────────────────────────────────┘
 8 characters
 ←→ Edit  Ctrl+U Clear  ↑↓ Scroll  Tab/Esc Table  Ctrl+C Quit
```

- All three results are always shown. Output wraps at spaces and scrolls when it is taller than the panes.
- The input line scrolls horizontally to keep the cursor visible.
- Only printable ASCII (codes 32–126) can be typed in the UI. Other characters, including emoji and non-ASCII letters, are ignored and a message explains why. Spaces inside the input are kept and converted.
- New input makes the results follow the bottom again. When scrolling, each pane stops at its own last line, so all three show their own ending when scrolled all the way down.

| Key | Action in Convert view |
| --- | --- |
| Printable ASCII | Insert at the cursor |
| `←` / `→` | Move the cursor |
| `Home` / `End` | Move to the start / end |
| `Backspace` / `Delete` | Delete before / at the cursor |
| `Ctrl+U` | Clear the input |
| `↑` / `↓`, `PgUp` / `PgDn` | Scroll the results |
| `Tab`, `Shift+Tab`, `Esc` | Return to Table view |
| `Ctrl+C` | Quit |

`q` types `q` here; use `Ctrl+C` or return to Table view to quit.

### Small terminals

The UI needs at least 80 × 24 cells. Below that size it shows the current dimensions and a resize message instead of a broken layout. Resizing back restores the UI.

## Simple table

`ascii -s` (or `--simple`) prints all 128 ASCII codes in one compact table, unchanged from earlier versions. It is arranged in six panels side by side with 22 rows each, so the whole table takes 26 lines and 79 columns and fits a standard 80×30 terminal without scrolling. Piping the default command prints the same table.

```text
+------------+------------+------------+------------+------------+------------+
|DEC HEX CHAR|DEC HEX CHAR|DEC HEX CHAR|DEC HEX CHAR|DEC HEX CHAR|DEC HEX CHAR|
+------------+------------+------------+------------+------------+------------+
|  0  00 NUL | 22  16 SYN | 44  2C ,   | 66  42 B   | 88  58 X   |110  6E n   |
|  1  01 SOH | 23  17 ETB | 45  2D -   | 67  43 C   | 89  59 Y   |111  6F o   |
|  2  02 STX | 24  18 CAN | 46  2E .   | 68  44 D   | 90  5A Z   |112  70 p   |
|  3  03 ETX | 25  19 EM  | 47  2F /   | 69  45 E   | 91  5B [   |113  71 q   |
...
| 21  15 NAK | 43  2B +   | 65  41 A   | 87  57 W   |109  6D m   |            |
+------------+------------+------------+------------+------------+------------+
```

Read down each panel, from left to right. The six panels cover codes `0–21`, `22–43`, `44–65`, `66–87`, `88–109`, and `110–127`.

Control characters are shown by their standard abbreviations (`NUL`, `BEL`, `ESC`, and so on). Space is shown as `SP`, and code 127 is `DEL`. Hex values in the simple table are plain two-digit values without `0x`.

## Conversion mode

Pass `-c` (or `--convert`) to use the terminal converter instead of the UI:

```text
$ ascii -c
Enter text: Hi
72 105
Enter text: A B
65 32 66
Enter text:
```

Add `-x` (or `--hexa`) to print two-digit uppercase hexadecimal codes with a lowercase `0x` prefix:

```text
$ ascii -c -x
Enter text: Hi
0x48 0x69
Enter text:
```

Add `-b` (or `--binary`) to print 8-bit binary codes:

```text
$ ascii -c -b
Enter text: Hi
01001000 01101001
Enter text:
```

`-x` / `--hexa` and `-b` / `--binary` cannot be used together.

### Conversion behavior

- Each character produces one code. Codes are separated by a single space.
- Decimal codes are unpadded (`65`). Hexadecimal codes are two-digit uppercase values prefixed with `0x` (`0x41`, `0x09`, `0x7F`). Binary codes are always eight bits (`01000001`, `00001001`, `01111111`).
- Spaces, tabs, and other whitespace in the input are preserved and converted. Only the line ending is removed.
- Words and whole sentences can be converted. For example, `Hello, World!` becomes `72 101 108 108 111 44 32 87 111 114 108 100 33` in decimal, `0x48 0x65 0x6C 0x6C 0x6F 0x2C 0x20 0x57 0x6F 0x72 0x6C 0x64 0x21` in hexadecimal, or `01001000 01100101 01101100 01101100 01101111 00101100 00100000 01010111 01101111 01110010 01101100 01100100 00100001` in binary.
- Any character outside ASCII (codes 0–127), such as `é` or an emoji, is rejected with its position. No partial result is printed for that line, and later lines are still converted.
- A blank line or end-of-file exits. A previously shown terminal prompt is written to stderr, so results on stdout stay clean when input is piped.
- Exit status is `0` on success, `1` if any input line was rejected, and `2` for invalid flags.

Because prompts go to stderr, conversion also works with piped input:

```powershell
"Hi" | ascii -c
# 72 105

"Hi" | ascii -c -x
# 0x48 0x69

"Hi" | ascii -c -b
# 01001000 01101001
```

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success, including `--help` and a normal UI exit |
| `1` | An input line was rejected, the UI failed, or reading/writing failed |
| `2` | Invalid command-line flags |

## Development

Clone the repository and run the checks with a standard Rust toolchain:

```sh
cargo test
cargo fmt --all --check
cargo clippy --all-targets -- -D warnings
```

Build an optimized executable with:

```sh
cargo build --release
```

Tests cover argument parsing, all 128 table rows, decimal, hexadecimal, and binary conversion, whitespace handling, rejected non-ASCII input, UI state and editing keys, vim-style `gg` / `G` jumps, both views rendered through Ratatui's test backend at 80×24, scrolling and long output, and the compiled executable's output and exit codes.
