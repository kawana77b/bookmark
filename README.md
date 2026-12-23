# bookmark

## Description

`bookmark` is a tool that allows you to bookmark and navigate directories via the CLI command line.  
This tool is available in `bash`, `fish` and `powershell` shells.

Once installed, `bookmark` command and `bm` and `bma` commands are available.

## Usage

Bookmark the current directory:

```bash
bma # or 'bookmark add'
```

Go to the selected directory from the bookmark list:

```bash
bm
```

Type to narrow down the list. Items containing all of the words separated by spaces are shown, ignoring the case.

| Key                                 | Action                  |
| ----------------------------------- | ----------------------- |
| `↑` / `↓`, `Ctrl`+`P` / `Ctrl`+`N`  | Move the cursor         |
| `PageUp` / `PageDown`               | Move the cursor by page |
| `Enter`                             | Select                  |
| `Ctrl`+`U`                          | Clear the input         |
| `Esc`, `Ctrl`+`C`                   | Cancel                  |

Open the bookmark list and delete the selected directory:

```bash
bookmark remove
```

Delete non-existent directories from the database:

```bash
bookmark refresh
```

## Install & Setup

Currently binaries are released for **Windows (amd64) and Linux (amd64, arm64)**.

Binaries for each platform are available from the [release page](https://github.com/kawana77b/bookmark/releases).  
Place the executable in your shell's `$PATH`ed directory.

The following script must be added to the shell configuration file.

### bash

Add the following to `~/.bashrc`

```bash
eval "$(bookmark init bash)"
```

### fish

Add the following to `~/.config/fish/config.fish`

```fish
bookmark init fish | source
```

### powershell

Add the following to your `$PROFILE`

```powershell
Invoke-Expression (& {
    (bookmark init powershell | Out-String)
})
```

## Completion

`bookmark completion <shell>` outputs a completion script for the `bookmark` command. This setting is optional.

### bash

Add the following to `~/.bashrc`

```bash
source <(bookmark completion bash)
```

### fish

Run the following once

```fish
mkdir -p ~/.config/fish/completions
bookmark completion fish > ~/.config/fish/completions/bookmark.fish
```

Run it again after updating `bookmark`.

### powershell

Add the following to your `$PROFILE`

```powershell
Invoke-Expression (& {
    (bookmark completion powershell | Out-String)
})
```

## Configuration

The colors of the list can be changed in `config.toml`. This file is optional and is not created automatically.  
Create it in the `bookmark` directory at the following location:

- `%AppData%` (Windows)
- `$XDG_CONFIG_HOME` or `$HOME/.config` (Linux)

```toml
[picker]
match = "bright-cyan"   # parts matching the input
selected_fg = "black"   # text of the selected line
selected_bg = "#ffcc00" # background of the selected line
```

Every item can be omitted. If neither `selected_fg` nor `selected_bg` is given, the colors of the terminal are reversed.

A color is one of the following:

- A name: `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, or one of them with `bright-`, e.g. `bright-red`
- A number from `0` to `255`
- `"#rrggbb"`

If there is a mistake in the file, a warning is shown and the default colors are used. No colors are used if `NO_COLOR` is set.

## Database

This tool uses a SQLite database. The database is created in the `bookmark` directory at the following location:

- `%LocalAppData%` (Windows)
- `$HOME/.cache` (Linux)

The location of the path can be checked with `bookmark status`

**If you want to delete the database completely, please manually delete `bookmark` directory.**

## Development

This tool is written in Rust. The bundled SQLite is compiled from source, so a C compiler is also required.

The repository includes a [Dev Container](https://containers.dev/) with Rust, [just](https://github.com/casey/just) and cargo-about.  
Open the repository in VS Code and run **Dev Containers: Reopen in Container**.

```bash
just fmt     # format the code
just lint    # check the formatting and run the linter
just test    # run the linter and the tests
just build   # build the binary for this machine into ./target/release
just run     # run the debug build, e.g. `just run status`
just clean   # remove the build output
just credits # regenerate CREDITS
```

Pull requests are linted, tested and built for all platforms by GitHub Actions. The same workflow can also be started manually.

To release, update `version` in `Cargo.toml`, merge it into `main` and run `just release`.  
This pushes the tag, and GitHub Actions builds the binaries for all platforms and creates a draft release.

## Lisence

The source code license for this repository is MIT.  
Feel free to fork it, as it is a personal tool.  
I am a learner of the program, so please feel free to send me any bug report, feedback or advice you may have :wink:
