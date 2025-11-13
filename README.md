# viot

A Rust workspace containing libraries for the viot project.

## Repository

https://github.com/rlove/viot

## Crates

This workspace contains three crates:

### viot

The main viot library providing core functionality.

```toml
[dependencies]
viot = "0.0.1"
```

### viot-ui

User interface functionality for viot.

```toml
[dependencies]
viot-ui = "0.0.1"
```

### viot-markup

Markup functionality for viot.

```toml
[dependencies]
viot-markup = "0.0.1"
```

## Usage

Add the desired crate to your `Cargo.toml`:

```toml
[dependencies]
viot = "0.0.1"
viot-ui = "0.0.1"
viot-markup = "0.0.1"
```

Then use in your Rust code:

```rust
use viot;
use viot_ui;
use viot_markup;
```

## Building

To build all crates in the workspace:

```bash
cargo build
```

To run tests:

```bash
cargo test
```

## License

Licensed under either of:

- MIT License
