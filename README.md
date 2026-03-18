# clipboard-cli

A simple CLI tool to copy text to the clipboard. Works on macOS and Linux.

## Installation

```bash
git clone <repo-url>
cd clipboard-cli
cargo build --release
```

Add to your PATH:
```bash
export PATH="$PATH:$(pwd)/target/release"
```

Or add to your shell config (`~/.zshrc` or `~/.bashrc`):
```bash
echo 'export PATH="$PATH:/path/to/clipboard-cli/target/release"' >> ~/.zshrc
source ~/.zshrc
```

## Requirements

- **macOS**: No additional installation needed (uses built-in `pbcopy`)
- **Linux**: Install `xclip` or `xsel`:
  ```bash
  # Ubuntu/Debian
  sudo apt install xclip
  
  # Fedora/RHEL
  sudo dnf install xclip
  
  # Arch Linux
  sudo pacman -S xclip
  ```

## Usage

### Pipe from stdin
```bash
ls -la | clipboard
git status | clipboard
cat file.txt | clipboard
```

### Pass text as argument
```bash
clipboard "Hello World"
clipboard "some text to copy"
```

### From command substitution
```bash
clipboard $(cat file.txt)
```

## License

MIT
