//! flight-compiler: target-native

mod abc_file;
mod abc_instruction;
mod types;

pub mod contract;

// Public lane: the exports of the pinned TS `index.ts` and their native counterparts.
pub use contract::AbcFile;
pub use contract::AbcInstruction;
pub use contract::abc_multiname_kind;
pub use contract::abc_opcode;
pub use contract::abc_trait_kind;
pub use contract::read_abc_file;
pub use contract::read_abc_instructions;
