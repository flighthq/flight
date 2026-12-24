# flight-host-ipc-unix

Exchange messages over connected Unix-domain streams supplied by the embedding host. The
provider owns a duplicate of each attached descriptor. Attach each stream once and reserve
writes for the provider.

```sh
cargo add flight-host-ipc-unix
```

[Rust API](https://docs.rs/flight-host-ipc-unix) · [Flight](https://flighthq.dev) · MIT
