# National Rust Decompiler

A Rust decompiler for analyzing compiled Rust binaries. This tool helps reverse-engineer Rust executables by extracting binary information, analyzing sections, and disassembling code.

## Features

- **Binary Analysis**: Supports ELF, PE, and Mach-O binary formats
- **Section Information**: Extracts detailed information about all binary sections
- **Disassembly**: Uses Capstone engine to disassemble executable code
- **Multiple Output Formats**: Export results in JSON or plain text
- **Architecture Support**: x86, x86_64, ARM, ARM64

## Installation

```bash
# Clone the repository
git clone https://github.com/RSflaggywars/national-rust-decompiler.git
cd national-rust-decompiler

# Build the project
cargo build --release
```

## Usage

```bash
# Basic usage
cargo run --release -- <binary_file>

# With output directory
cargo run --release -- <binary_file> -o ./output

# Verbose mode with sections
cargo run --release -- <binary_file> -v

# JSON output format
cargo run --release -- <binary_file> -o ./output -f json

# Symbols only (no disassembly)
cargo run --release -- <binary_file> --symbols-only
```

## Command Line Options

- `<input>`: Input binary file to decompile (required)
- `-o, --output <OUTPUT>`: Output directory for decompiled results
- `-v, --verbose`: Enable verbose output
- `--symbols-only`: Only analyze symbols without disassembly
- `-f, --format <FORMAT>`: Output format (json, text) [default: text]

## Example

```bash
cargo run --release -- target/release/my_rust_binary -v -o ./analysis
```

## Dependencies

- `goblin`: Binary parsing library
- `object`: Object file parsing
- `capstone`: Disassembly framework
- `clap`: Command line argument parsing
- `serde`/`serde_json`: Serialization for JSON output
- `colored`: Terminal color output

## Development

This is a work-in-progress decompiler. Current capabilities include:

- Binary format detection
- Section extraction and analysis
- Basic disassembly infrastructure
- Output generation

Future improvements may include:
- Control flow graph reconstruction
- Function signature recovery
- Struct layout analysis
- Rust-specific pattern recognition

## Contributors

- **rigged** - Contributor
- **Devin** - AI Assistant

## License

MIT License

## Disclaimer

This tool is for educational and security research purposes only. Always ensure you have permission to analyze any binaries you decompile.
