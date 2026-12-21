//! flight-compiler: rust-only — TypeScript exposes the corresponding constants directly.

use super::contact_feature_id::*;

/// Returns `FEATURE_INDEX_LIMIT`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
// flight-lint: allow(contract-vocabulary) D1 range declaration: the limit is 2^25, exact in TS numbers
pub fn feature_index_limit() -> i64 {
    return FEATURE_INDEX_LIMIT;
}
