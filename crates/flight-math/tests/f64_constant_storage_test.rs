//! flight-compiler: rust-only

// The storage width of the math constants is a Rust layout fact; TypeScript numbers are always f64.
use flight_math::*;

mod constant_precision {
    use super::*;

    #[test]
    fn exposes_double_precision_constants() {
        assert_eq!(std::mem::size_of_val(&EPSILON), std::mem::size_of::<f64>());
        assert_eq!(std::mem::size_of_val(&CIRCLE_KAPPA), 8);
    }
}
