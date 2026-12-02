# Royal Primogeniture

A Rust implementation of royal primogeniture and succession ordering.

## Building

To build the project, you'll need Rust installed.

After installing rust, use Cargo to build the project:

```bash
# Debug build
cargo build

# Release build
cargo build --release
```

## Running

You can run the project using Cargo or execute the compiled binary directly.

```bash
# Run using Cargo
cargo run

# Run the debug binary directly
./target/debug/interview
```

### Command-line Arguments

Any arguments can be passed to the application using `--` after the Cargo command.

For example, to pass `2` as an argument:

```bash
cargo run -- 2
```

Any arguments provided after `--` are forwarded to the application.

You can also pass arguments directly when running the compiled binary:

```bash
./target/debug/interview 2
```
