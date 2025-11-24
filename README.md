# sulkhash
Sulk? Hash!

A multi-component project including a CLI tool and future web services.

## Project Structure

```
sulkhash/
├── cli/          # Rust-based sulk CLI tool
└── (future)      # Web frontend and other components
```

## Components

### CLI Tool (`cli/`)

The `sulk` command-line tool provides various utilities:

- `sulk hash` - Computes SHA256 hash of stdin input

#### Usage

```bash
echo "foo" | sulk hash
```

#### Development

```bash
cd cli
cargo build
cargo run -- hash < input.txt
```

## Getting Started

See individual component directories for specific setup instructions.
