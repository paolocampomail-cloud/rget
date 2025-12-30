# rget

`rget` is a simple command-line file downloader written in Rust, inspired by `wget`. It allows you to download files from the internet with a progress bar indicator.

## Features

- Download files from HTTP/HTTPS URLs.
- Display download progress with a progress bar.
- Handles Content-Length headers to show total size and ETA.
- Saves files with their original filenames (or defaults to "output").

## Installation & Building

To build `rget` from source, you need to have Rust and Cargo installed.

1.  Clone the repository:
    ```bash
    git clone https://github.com/paolocampomail-cloud/rget.git
    cd rget
    ```

2.  Build the project:
    ```bash
    cargo build --release
    ```

The executable will be located in `target/release/rget`.

## Usage

You can run `rget` directly using `cargo` or by executing the built binary.

### Using Cargo

```bash
cargo run -- <URL>
```

Example:
```bash
cargo run -- https://www.rust-lang.org/logos/rust-logo-512x512.png
```

### Using the Binary

```bash
./target/release/rget <URL>
```

Example:
```bash
./target/release/rget https://www.rust-lang.org/logos/rust-logo-512x512.png
```

## Help

To see the help message and available options:

```bash
cargo run -- --help
```

