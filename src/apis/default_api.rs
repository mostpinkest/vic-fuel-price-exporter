#![rustfmt::skip]
use serde::de::DeserializeOwned;

use crate::models;

macro_rules! endpoint {
    ($name:ident, $path:literal, $response:ty) => {
        pub struct $name;

        impl Endpoint for $name {
            const PATH: &'static str = $path;
            type Response = $response;
        }
    };
}

pub trait Endpoint {
    const PATH: &'static str;

    type Response: DeserializeOwned;
}

endpoint!(GetFuelBrands, "/fuel/reference-data/brands", models::BrandsResponse);
endpoint!(GetFuelPrice, "/fuel/prices", models::FuelPriceResponse);
endpoint!(GetFuelStations, "/fuel/reference-data/stations", models::FuelStationsResponse);
endpoint!(GetFuelTypes, "/fuel/reference-data/types", models::FuelTypesResponse);
