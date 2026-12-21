# qctidy-cli

[Source code and documentation](https://github.com/AnotherGoat/qctidy#readme)

Command-line interface for QCTidy. Installs the `qctidy` binary.

## Installation

From crates.io:

```bash
cargo install qctidy-cli
```

Using a prebuilt binary with [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

```bash
cargo binstall qctidy-cli
```

From a local checkout:

```bash
cargo install --path crates/cli
```

Installing from source requires Rust 1.90.0 or newer.

## Usage

```bash
qctidy check --input circuit.json
qctidy rules
```

See the [repository README](https://github.com/AnotherGoat/qctidy#readme) for all commands, installation details and supported formats and gates.

## License

Similar to many popular Rust projects, this is licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this project by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

Copyright (c) 2026 The QCTidy Authors
