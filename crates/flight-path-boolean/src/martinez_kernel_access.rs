//! flight-compiler: rust-only
//! TypeScript exposes the shared kernel directly as martinezPathBooleanKernel.

use crate::martinez_kernel::{MARTINEZ_PATH_BOOLEAN_KERNEL, PathBooleanKernel};

/// Borrows the process-static Martinez path boolean kernel.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn martinez_path_boolean_kernel() -> &'static PathBooleanKernel {
    return &MARTINEZ_PATH_BOOLEAN_KERNEL;
}
