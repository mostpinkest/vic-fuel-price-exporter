#[allow(unused)]
mod default_api;
pub use self::default_api::*;
mod query;
pub use self::query::*;

pub const BASE_PATH: &str = "https://api.fuel.service.vic.gov.au/open-data/v1";
