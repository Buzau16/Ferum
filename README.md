# Ferrum

A lightweight, modular Rust library for building command-line applications using a flexible builder API.

Ferrum aims to simplify CLI development while providing developers with control over application configuration, argument handling, and terminal interaction.

## Features

- Application builder
- Application metadata and semantic versioning
- Custom short and long command-line flags
- Typed argument definitions
- Modular and extensible architecture

## Installation

Clone the repository:

```bash
git clone https://github.com/Buzau16/Ferrum.git
```

Add Ferrum to your `Cargo.toml`:

```toml
[dependencies]
ferrum = { git = "https://github.com/Buzau16/Ferrum.git" }
```

## Quick Start

```rust
use ferrum::AppBuilder::AppBuilder;

fn main() {
    let app = AppBuilder::Create("MyApp")
        .Description("My first Ferrum application!")
        .Version((0, 1, 0))
        .Build();
}
```

## Project Status

Ferrum is currently in early development. The API is experimental and may introduce breaking changes.

## Contributing

Contributions, feature requests, suggestions, and bug reports are welcome.

## License

See the LICENSE file for details.