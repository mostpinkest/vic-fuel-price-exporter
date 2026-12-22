use serde::de::DeserializeOwned;

use crate::models;

pub trait Endpoint {
    type Response: DeserializeOwned;

    const PATH: &'static str;
}

macro_rules! endpoint {
    ($name:ident, $path:literal, $response:ty) => {
        pub struct $name;

        impl Endpoint for $name {
            type Response = $response;
            const PATH: &'static str = $path;
        }
    };
}

endpoint!(GetFuelBrands, "/fuel/reference-data/brands", models::BrandsResponse);
endpoint!(GetFuelPrice, "/fuel/prices", models::FuelPriceResponse);
endpoint!(GetFuelStations, "/fuel/reference-data/stations", models::FuelStationsResponse);
endpoint!(GetFuelTypes, "/fuel/reference-data/types", models::FuelTypesResponse);
