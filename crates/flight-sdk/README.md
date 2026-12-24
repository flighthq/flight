# flight-sdk

Use the public Flight APIs through one dependency. For a smaller dependency graph, choose
individual Flight crates or select only the render backends you need.

The default features enable `canvas`, `gl` and `wgpu`. The optional `glsl-to-wgsl` feature enables
`wgpu` and shader translation. To use only the Canvas renderer, add this dependency to `Cargo.toml`.

```toml
[dependencies]
flight-sdk = { version = "0.8", default-features = false, features = ["canvas"] }
```

[Rust API](https://docs.rs/flight-sdk) · [Flight](https://flighthq.dev) · MIT
