# Cadence

Opinionated reusable components and utilites to use across iced-based desktop GUI applications. Used in [Melody](https://github.com/Curstantine/melody) and [Yoink](https://github.com/Curstantine/yoink).

## Installation

Add the workspace crates you need in your `Cargo.toml`:

```toml
[dependencies]
cadence-color = { git = "https://github.com/Curstantine/cadence.git" }
cadence-theme = { git = "https://github.com/Curstantine/cadence.git" }
cadence-font = { git = "https://github.com/Curstantine/cadence.git" }
cadence-path = { git = "https://github.com/Curstantine/cadence.git" }
cadence-component = { git = "https://github.com/Curstantine/cadence.git", features = ["catalog", "player"] }
cadence-window = { git = "https://github.com/Curstantine/cadence.git" }
iced = { git = "https://github.com/iced-rs/iced.git", rev = "98bd48fe011efc0ec5819fee0fa7673a7169ff11" }
```

## License & Attribution

- Licensed under the [MIT License](https://opensource.org/licenses/MIT).
- Vector SVG icons in `crates/component/src/icons.rs` are sourced from [Boxicons](https://boxicons.com/) (MIT licensed) and Fluent UI System Icons.
