//! The crate's public interface. Every name a client imports is listed here
//! and reached at the crate root.

// The util.
pub use crate::util::CognitoUtil;

// The context view, with the items `define_ctx_view!` generates next to it.
pub use crate::context::*;

// The seam between the util and the AWS SDK, which a test swaps.
pub use crate::util::{CognitoBackend, CtxHasCognitoBackend};

// Errors.
pub use crate::errors::CognitoCalloutError;
