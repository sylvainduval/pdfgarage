# pdfgarage

A command-line toolkit for manipulating PDF files, written in Rust — with optional file manager integration for both KDE (Dolphin) and GNOME (Nautilus).

## Features

- ✅ **merge** — Merge all PDFs in a folder into a single file
- ✅ **File manager integration** — Right-click a folder → **PDF Garage > Merge** (Dolphin and Nautilus)
- 🔜 More commands coming (split, rotate, extract, compress...)

## Requirements

- Rust 1.85 or later (`rustc --version` to check) — only needed to build from source
- Cargo — only needed to build from source

## Installation

### Option A — Debian package (recommended, includes file manager integration)

Build the `.deb` package:

```bash
cargo install cargo-deb   # one-time setup
cargo deb
```

The package is generated at `target/debian/pdfgarage_0.1.0-1_amd64.deb`. Install it with:

```bash
sudo apt reinstall ./target/debian/pdfgarage_0.1.0-1_amd64.deb
```

Using `apt reinstall ./file.deb` (rather than `dpkg -i`) is recommended: it also pulls in recommended packages such as `libnotify-bin`, which powers the desktop notification shown after a merge from the file manager.

**On GNOME/Nautilus**, the context menu additionally requires `python3-nautilus`, listed as a suggested (not required) package:

```bash
sudo apt install python3-nautilus
```

Without it, the Nautilus extension file is simply inert — nothing breaks, the menu just won't appear. On KDE/Dolphin, nothing extra is needed.

To uninstall:

```bash
sudo apt remove pdfgarage
```

### Option B — Build the binary only (no file manager integration)

```bash
cargo build --release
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

### Merging PDFs from the command line

The `merge` command takes a directory as an argument and merges all `.pdf` files it contains (sorted alphabetically) into a single document.

**With the default output name** (creates `merged.pdf` in the current directory):

```bash
pdfgarage merge /home/sylvain/Documents/invoices
```

**Specifying the output file:**

```bash
pdfgarage merge /home/sylvain/Documents/invoices --output /home/sylvain/Documents/invoices-2026.pdf
```

Or with the `-o` shortcut:

```bash
pdfgarage merge /home/sylvain/Documents/invoices -o invoices-2026.pdf
```

### Concrete example

```bash
$ pdfgarage merge ~/Documents/report
3 PDF file(s) found:
  - /home/sylvain/Documents/report/01-intro.pdf
  - /home/sylvain/Documents/report/02-analysis.pdf
  - /home/sylvain/Documents/report/03-conclusion.pdf

Merged PDF created: merged.pdf
```

### Merging PDFs from the file manager

If installed via the `.deb` package, right-clicking any folder shows a **PDF Garage** submenu with a **Merge** entry — on both Dolphin (KDE) and Nautilus (GNOME, requires `python3-nautilus`).

Behavior:

- All PDFs inside the selected folder are merged.
- The resulting file is created **next to** the folder (i.e. in its parent directory), not inside it — named after the folder, e.g. selecting `~/Documents/test/` creates `~/Documents/test.pdf`.
- If a file with that name already exists, a numeric suffix is appended automatically: `test-1.pdf`, `test-2.pdf`, and so on.
- A desktop notification confirms success or reports failure (requires `libnotify-bin`).

## Important notes

- Files are merged **in alphabetical order of their filename**. To control the order, prefix your files with numbers (`01-`, `02-`, etc.).
- Bookmarks from the source PDFs are not preserved in the merged document — only the pages are.
- PDFs encrypted with a non-empty password are not currently supported.

## Development

The project follows a modular architecture to make it easy to add new commands:

```
pdfgarage/
├── Cargo.toml
├── src/
│   ├── main.rs           # entry point, command dispatch
│   ├── cli.rs             # argument definitions (clap)
│   └── commands/
│       ├── mod.rs
│       └── merge.rs       # "merge" command logic
└── debian/                 # Debian packaging (cargo-deb)
    ├── postinst
    ├── postrm
    ├── pdfgarage-merge-gui.sh       # shared wrapper script (merge), used by both Dolphin and Nautilus
    ├── pdfgarage-folders.desktop    # Dolphin service menu (folder actions)
    └── pdfgarage_nautilus.py        # Nautilus extension (folder actions)
```

To add a new command:

1. Create `src/commands/name.rs` with a `run(...)` function
2. Register it in `src/commands/mod.rs` (`pub mod name;`)
3. Add the corresponding variant to the `Commands` enum in `src/cli.rs`
4. Add the matching arm in `main.rs`

To add file manager integration for a new command:

- **Dolphin**: see `debian/pdfgarage-folders.desktop` (for folder-based actions) as a template — a similar `pdfgarage-files.desktop` should be created for actions targeting a single PDF file (`MimeType=application/pdf`), sharing the same `X-KDE-Submenu=PDF Garage` so it appears in the same dropdown.
- **Nautilus**: add a new `Nautilus.MenuItem` to the submenu built in `debian/pdfgarage_nautilus.py`, connected to a new handler that calls the corresponding wrapper script.

### Testing without building a release binary

```bash
cargo run -- merge /path/to/folder -o output.pdf
```

### Testing the wrapper script directly

```bash
/usr/bin/pdfgarage-merge-gui.sh /path/to/folder
```

## License

TBD.
