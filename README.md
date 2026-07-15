# just_fmt

> Just a crate for formatting some things

## Features

- `default`: Enables `case-fmt` and `path-fmt`
- `all`: Enables `case-fmt`, `path-fmt`, and `strip-ansi`
- `case-fmt`: Provides conversion for common naming case styles.
- `path-fmt`: Provides string formatting capabilities.
- `strip-ansi`: Introduces [`strip-ansi-escapes@0.2.1`](https://docs.rs/strip-ansi-escapes/0.2.1/strip_ansi_escapes/index.html), providing `path-fmt` with the ability to strip ANSI escape codes

## Installation

Add the dependency to your `Cargo.toml`:

```toml
[dependencies]
just_fmt = "0.2.0"
```

## License

This project is dual-licensed under MIT and Apache 2.0.
See the LICENSE file for details.
