---
title: Installation and setup
weight: 2
---

Requires Rust 1.99+ and `laravel-rust` 0.2 or later. Until the crate is published, depend on it by
path or Git:

```toml
[dependencies]
thaidate-laravel-rust = { path = "../thaidate-rust" }
```

Register the provider for the view filters and the `THAIDATE_TIMEZONE` setting:

```rust
use laravel::{Application, config::Env};

let app = Application::configure()
    .replace_env(Env::default())
    .with_providers(|providers| {
        providers.add(thaidate::service_provider());
    })
    .create();
# let _ = app;
```

Features:

- `minijinja` (default): the `thaidate` and `thai_fiscal_year` view filters. It turns on the
  framework's own `minijinja` feature.

`ThaiDate`, `format()`, the parse functions and the `ThaiId` rule don't need the provider.
