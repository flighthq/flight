// The flight-ffi build script: the generator is the flight-ffi-gen library, shared with its
// standalone CLI, and this only hands it the environment Cargo gives a build script.
fn main() {
    flight_ffi_gen::generate_from_cargo_env();
}
