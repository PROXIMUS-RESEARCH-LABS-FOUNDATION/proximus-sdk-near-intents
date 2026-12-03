//! NEAR Intents deposit review guards. This package never signs or transfers tokens.
#[allow(dead_code)]
mod core;
mod intents;
pub use core::*;
pub use intents::*;

mod protection;
pub use protection::*;

mod payment;
pub use payment::*;
