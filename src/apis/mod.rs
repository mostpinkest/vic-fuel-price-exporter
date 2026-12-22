#[expect(unused, reason = "Generated code")]
#[rustfmt::skip]
mod default_api;
pub use self::default_api::*;
mod query;
pub use self::query::*;
pub mod configuration;
