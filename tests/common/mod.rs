use rust_decimal_macros::dec;
use smart_pantry_service::models::barcodes::BarcodeDetails;

pub fn valid_details() -> BarcodeDetails {
    BarcodeDetails {
        name: "Hy-Vee Corn".to_string(),
        product_type: "canned corn".to_string(),
        package_size: dec!(425),
        unit: "g".to_string(),
    }
}
