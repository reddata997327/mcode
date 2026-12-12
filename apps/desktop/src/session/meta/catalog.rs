//! Row lookup and family costs for a large session catalog.

pub use mcode_runtime::catalog::*;

pub(crate) static CATALOG: mcode_kernel::Slot<Catalog> = mcode_kernel::Slot::new();
