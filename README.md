# lls

**lls** is a fast, colorful, human-friendly alternative to `ls`, written in Rust.

## Features

- Color-coded directories, executables, archives, and images.
- Hidden-file filtering and optional long listing.
- Sort by name, size, or modification time; directories first by default.
- Human-readable file sizes and permission display.
- No runtime dependencies beyond the compiled binary.

## Installation

### From source

Install the [Rust toolchain](https://www.rust-lang.org/tools/install), then:

```bash
git clone https://github.com/asimawdah/lls.git
cd lls
cargo install --path .
```

The executable is installed to `~/.cargo/bin/lls`. Ensure that directory is in your `PATH`.

### Build a standalone binary

```bash
cargo build --release
./target/release/lls --help
```

## Usage

```bash
lls                 # list the current directory
lls /var/log        # list a directory
lls -a              # include hidden entries
lls -l              # permissions, size, and type
lls -lh             # long format with human-readable sizes
lls -S              # largest files first
lls -t              # newest entries first
lls --no-color      # disable colors
```

## Options

| Option | Description |
|---|---|
| `-a, --all` | Include hidden entries |
| `-l, --long` | Show permissions, size, and type |
| `-d, --dirs-first` | Put directories before files |
| `-S, --size` | Sort by size, largest first |
| `-t, --time` | Sort by modification time, newest first |
| `-h, --human-readable` | Use readable size units in long format |
| `--no-color` | Disable colors |
| `-V, --version` | Print version |

## Development

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

## License

MIT. See [LICENSE](LICENSE).
