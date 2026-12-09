# Bavella

A dark theme for Neovim, tmux, Terminal.app, Claude Code, lazygit, delta and fzf, all
generated from one palette. It starts from [vague](https://github.com/vague-theme/vague.nvim).

## Table of contents

- [Bavella](#bavella)
  - [Table of contents](#table-of-contents)
  - [Download](#download)
  - [Install](#install)
    - [Neovim](#neovim)
    - [tmux](#tmux)
    - [Terminal.app](#terminalapp)
    - [Claude Code](#claude-code)
    - [lazygit](#lazygit)
    - [delta](#delta)
    - [fzf](#fzf)
  - [Change a color](#change-a-color)
  - [Authors](#authors)
  - [License](#license)

## Download

```bash
git clone git@github.com:tun43p/bavella.git
```

## Install

The generated files are committed: installing needs no build.

### Neovim

The repository is a plugin. With `vim.pack` (Neovim 0.12):

```lua
vim.pack.add({ "https://github.com/tun43p/bavella" })
require("bavella").setup({ transparent = true }) -- optional: let the terminal's background show through
vim.cmd.colorscheme("bavella")
```

### tmux

Source it before your own styles. Every color is also a user option for your formats,
such as `#[fg=#{@bavella_bg},bg=#{@bavella_constant}]`.

```tmux
source-file /path/to/bavella/extras/tmux/bavella.conf
```

### Terminal.app

Open `extras/terminal/Bavella.terminal`, then set it as the default profile in
Terminal > Settings > Profiles. The background is 80% opaque.

### Claude Code

```bash
ln -s /path/to/bavella/extras/claude/bavella.json ~/.claude/themes/bavella.json
```

Then pick Bavella in `/theme`, or set `"theme": "custom:bavella"` in `~/.claude/settings.json`.
Restart Claude Code once if `~/.claude/themes/` did not exist yet.

### lazygit

Load it after your own config:

```bash
export LG_CONFIG_FILE="$HOME/Library/Application Support/lazygit/config.yml,/path/to/bavella/extras/lazygit/bavella.yml"
```

### delta

In `~/.gitconfig`:

```gitconfig
[include]
	path = /path/to/bavella/extras/delta/bavella.gitconfig
[delta]
	features = bavella
```

### fzf

```bash
export FZF_DEFAULT_OPTS_FILE=/path/to/bavella/extras/fzf/bavella.fzfrc
```

## Change a color

Every color lives in [`palette.toml`](./palette.toml). Edit it, then regenerate every file:

```bash
cargo run
```

`lua/bavella/palette.lua` comes from the palette, every other file from its template in
`templates/`, where `{{name}}` stands for a color of the palette. `cargo test` checks the generator.

## Authors

- **tun43p** - _Initial work_ - [tun43p](https://github.com/tun43p).

## License

This project is licensed under the MIT License, see the [LICENSE](./LICENSE)
file for details. The palette and the Neovim highlight groups derive from
[vague.nvim](https://github.com/vague-theme/vague.nvim), also MIT.
