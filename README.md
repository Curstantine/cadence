# Cadence

Opinionated reusable `iced` widgets, theming, icons, and UI components for Rust desktop apps — used in [Melody](https://github.com/Curstantine/melody) and [Yoink](https://github.com/Curstantine/yoink).

## Installation

Add `cadence` to your `Cargo.toml`:

```toml
[dependencies]
cadence = { git = "https://github.com/Curstantine/cadence.git" }
iced = { git = "https://github.com/iced-rs/iced.git", rev = "98bd48fe011efc0ec5819fee0fa7673a7169ff11" }
```

To enable specific optional modules or serialization support:

```toml
[dependencies]
cadence = { git = "https://github.com/Curstantine/cadence.git", features = ["toml", "settings", "titlebar"] }
iced = { git = "https://github.com/iced-rs/iced.git", rev = "98bd48fe011efc0ec5819fee0fa7673a7169ff11" }
```

## License & Attribution

- Licensed under the [MIT License](https://opensource.org/licenses/MIT).
- Vector SVG icons in `src/icons.rs` are sourced from [Boxicons](https://boxicons.com/) (MIT licensed).
