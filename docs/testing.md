---
title: Testing
weight: 5
---

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --all-targets --no-default-features
cargo test --doc --all-features
```

The README and these guides are compiled and run as doctests through `build.rs`.
