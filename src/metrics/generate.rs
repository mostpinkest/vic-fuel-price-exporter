use tokio::sync::mpsc::{Sender, error::SendError};

use crate::models::{FuelPriceResponse, FuelTypesResponse};

pub async fn metrics(
    price_response: &FuelPriceResponse,
    fuel_type_response: &FuelTypesResponse,
    tx: Sender<String>,
) -> Result<(), SendError<String>> {
    tx.send(
        "# TYPE vic_fuel_type info
# HELP vic_fuel_type Metadata about an individual fuel type available at Victorian stations\n"
            .to_owned(),
    )
    .await?;
    for fuel_type in &fuel_type_response.fuel_types {
        tx.send(format!(
            "vic_fuel_price{{fuel_type=\"{}\",name=\"{}\"}} 1\n",
            fuel_type.id, fuel_type.name
        ))
        .await?;
    }

    tx.send("# TYPE vic_fuel_station info
# HELP vic_fuel_station Metadata about an individual fuel station in Victoria. Identified by its id\n".to_owned()).await?;
    for details in &price_response.fuel_price_details {
        let location_labels = match (
            details.fuel_station.location.latitude,
            details.fuel_station.location.longitude,
        ) {
            (Some(latitude), Some(longitude)) => {
                format!(",latitude=\"{latitude}\",longitude=\"{longitude}\"")
            }
            _ => String::new(),
        };

        let contact_phone_label = match details.fuel_station.contact_phone {
            Some(Some(ref contact_phone)) => format!(",contactPhone=\"{contact_phone}\""),
            _ => String::new(),
        };

        tx.send(format!(
            "vic_fuel_station_info{{station_id=\"{}\",name=\"{}\",brand_id=\"{}\",address=\"{}\"{}{}}} 1 {}.{:0>9}\n",
            details.fuel_station.id,
            details.fuel_station.name,
            details.fuel_station.brand_id,
            details.fuel_station.address,
            contact_phone_label,
            location_labels,
            details.updated_at.as_second(),
            details.updated_at.subsec_nanosecond()
        )).await?;
    }

    tx.send(
        "# TYPE vic_fuel_price gauge
# HELP vic_fuel_price The price in AUD cents of a particular fuel at a Victorian station\n"
            .to_owned(),
    )
    .await?;
    for station_details in &price_response.fuel_price_details {
        for price_details in &station_details.fuel_prices {
            tx.send(format!(
                "vic_fuel_price{{station_id=\"{}\",fuel_type=\"{}\"}} {:.1} {}.{:0>9}\n",
                station_details.fuel_station.id,
                price_details.fuel_type,
                price_details.price.unwrap_or_default(),
                price_details.updated_at.as_second(),
                price_details.updated_at.subsec_nanosecond()
            ))
            .await?;
        }
    }

    tx.send(
        "# TYPE vic_fuel_available stateset
# HELP vic_fuel_available The availability of a particular fuel at a Victorian station\n"
            .to_owned(),
    )
    .await?;
    for station_details in &price_response.fuel_price_details {
        for price_details in &station_details.fuel_prices {
            tx.send(format!(
                "vic_fuel_available{{station_id=\"{}\",fuel_type=\"{}\",vic_fuel_available=\"available\"}} {} {}.{:0>9}\n",
                station_details.fuel_station.id,
                price_details.fuel_type,
                u8::from(price_details.is_available),
                price_details.updated_at.as_second(),
                price_details.updated_at.subsec_nanosecond()
            ))
            .await?;
            tx.send(format!(
                "vic_fuel_available{{station_id=\"{}\",fuel_type=\"{}\",vic_fuel_available=\"unavailable\"}} {} {}.{:0>9}\n",
                station_details.fuel_station.id,
                price_details.fuel_type,
                u8::from(!price_details.is_available),
                price_details.updated_at.as_second(),
                price_details.updated_at.subsec_nanosecond()
            ))
            .await?;
        }
    }

    tx.send("# EOF\n".to_owned()).await?;
    Ok(())
}
