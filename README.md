# pdfgarage

A command-line toolkit for manipulating PDF files, written in Rust.

## Features

- ✅ **merge** — Merge all PDFs in a folder into a single file
- 🔜 More commands coming (split, rotate, extract, compress...)

## Requirements

- Rust 1.85 or later (`rustc --version` to check)
- Cargo

## Installation

Clone the repository and build in release mode:

```bash
git clone <repo-url>
cd pdfgarage
cargo build --release
```

The compiled binary is located at `target/release/pdfgarage`. You can copy it somewhere in your `PATH` to use it anywhere:

```bash
sudo cp target/release/pdfgarage /usr/local/bin/
```

## Usage

### General help

```bash
pdfgarage --help
```

### Help for a specific command

```bash
pdfgarage merge --help
```

### Merging PDFs

The `merge` command takes a directory as an argument and merges all `.pdf` files it contains (sorted alphabetically) into a single document.

**With the default output name** (creates `merged.pdf` in the current directory):

```bash
pdfgarage merge /home/me/Documents/invoices
```

**Specifying the output file:**

```bash
pdfgarage merge /home/me/Documents/invoices --output /home/me/Documents/invoices-2026.pdf
```

Or with the `-o` shortcut:

```bash
pdfgarage merge /home/me/Documents/invoices -o invoices-2026.pdf
```

### Concrete example

```bash
$ pdfgarage merge ~/Documents/report
3 PDF file(s) found:
  - /home/me/Documents/report/01-intro.pdf
  - /home/me/Documents/report/02-analysis.pdf
  - /home/me/Documents/report/03-conclusion.pdf

Merged PDF created: merged.pdf
```

## Important notes

- Files are merged **in alphabetical order of their filename**. To control the order, prefix your files with numbers (`01-`, `02-`, etc.).
- Bookmarks from the source PDFs are not preserved in the merged document — only the pages are.
- PDFs encrypted with a non-empty password are not currently supported.

## Development

The project follows a modular architecture to make it easy to add new commands:

```
pdfgarage/
├── Cargo.toml
└── src/
    ├── main.rs           # entry point, command dispatch
    ├── cli.rs             # argument definitions (clap)
    └── commands/
        ├── mod.rs
        └── merge.rs       # "merge" command logic
```

To add a new command:

1. Create `src/commands/name.rs` with a `run(...)` function
2. Register it in `src/commands/mod.rs` (`pub mod name;`)
3. Add the corresponding variant to the `Commands` enum in `src/cli.rs`
4. Add the matching arm in `main.rs`

### Testing without building a release binary

```bash
cargo run -- merge /path/to/folder -o output.pdf
```

## License

TBD.
