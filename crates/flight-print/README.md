# flight-print

Create a job with `create_print_job`. Use `create_print_page` to validate each rendered page,
append pages in order with `add_print_job_page`, then pass the host capability and job to
`submit_print_job`.

```sh
cargo add flight-print
```

[Rust API](https://docs.rs/flight-print) · [Flight](https://flighthq.dev) · MIT
