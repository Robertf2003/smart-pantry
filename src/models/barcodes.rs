use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use sqlx::{PgPool, query, query_as};
use thiserror::Error;

#[derive(sqlx::FromRow, Debug, PartialEq, Eq)]
pub struct BarcodeDetails {
    pub name: String,
    pub product_type: String,
    pub package_size: Decimal,
    pub unit: String,
}

const VALID_UNITS: [&str; 3] = ["g", "ml", "count"];

#[derive(Error, Debug, PartialEq, Eq)]
pub enum ValidationError {
    #[error("Barcode should only include numbers")]
    BarcodeIncludesNonNumerics,
    #[error("Barcode should be either 12 or 13 digits")]
    InvalidLength,
    #[error("Invalid units, please use one of the following [{}]", VALID_UNITS.join(", "))]
    InvalidUnit,
    #[error("Field '{0}' cannot be empty")]
    EmptyField(&'static str),
    #[error("Product size has to be a positive non-zero")]
    SizeIsNotNonzeroPositive,
}

#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("invalid barcode details: {0:?}")]
    Invalid(ValidationError),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum GetError {
    #[error("invalid barcode details: {0:?}")]
    Invalid(ValidationError),
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}
pub fn validate(barcode_details: &BarcodeDetails) -> Result<(), ValidationError> {
    // Name validation
    if barcode_details.name.is_empty() {
        return Err(ValidationError::EmptyField("name"));
    }

    // Product type validation
    if barcode_details.product_type.is_empty() {
        return Err(ValidationError::EmptyField("product_type"));
    }

    // Package size validation
    if barcode_details.package_size <= dec!(0) {
        return Err(ValidationError::SizeIsNotNonzeroPositive);
    }

    // Unit validation
    if barcode_details.unit.is_empty() {
        return Err(ValidationError::EmptyField("unit"));
    }

    if !VALID_UNITS.contains(&barcode_details.unit.as_str()) {
        return Err(ValidationError::InvalidUnit);
    }

    Ok(())
}

pub fn validate_barcode(barcode: &str) -> Result<(), ValidationError> {
    if barcode.len() < 12 || 13 < barcode.len() {
        return Err(ValidationError::InvalidLength);
    }
    if !barcode.parse::<u64>().is_ok() {
        return Err(ValidationError::BarcodeIncludesNonNumerics);
    }
    Ok(())
}

pub async fn put_barcode_in_database(
    db: &PgPool,
    barcode: &str,
    barcode_details: &BarcodeDetails,
) -> Result<(), SaveError> {
    let res_of_barcode = validate_barcode(barcode);
    if res_of_barcode.is_err() {
        return res_of_barcode.map_err(SaveError::Invalid);
    }

    let res_of_barcode_details = validate(barcode_details);
    if res_of_barcode_details.is_err() {
        return res_of_barcode_details.map_err(SaveError::Invalid);
    }

    query!(
        "INSERT INTO barcodes (barcode, name, product_type, package_size, unit) VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (barcode) DO UPDATE
         SET name = EXCLUDED.name,
             product_type = EXCLUDED.product_type,
             package_size = EXCLUDED.package_size,
             unit = EXCLUDED.unit",
        barcode,
        barcode_details.name,
        barcode_details.product_type,
        barcode_details.package_size,
        barcode_details.unit
    )
    .execute(db)
    .await?;

    Ok(())
}

pub async fn get_barcode_in_database(
    db: &PgPool,
    barcode: &str,
) -> Result<Option<BarcodeDetails>, GetError> {
    validate_barcode(barcode).map_err(GetError::Invalid)?;

    let barcode_details = query_as!(
        BarcodeDetails,
        "SELECT name, product_type, package_size, unit 
        FROM barcodes 
        WHERE barcode = $1",
        barcode
    )
    .fetch_optional(db)
    .await?;

    Ok(barcode_details)
}
#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    fn valid_details() -> BarcodeDetails {
        BarcodeDetails {
            name: "Hy-Vee Corn".to_string(),
            product_type: "canned corn".to_string(),
            package_size: dec!(425),
            unit: "g".to_string(),
        }
    }

    #[rstest]
    #[case::valid_grams_unit("g",  Ok(()))]
    #[case::valid_ml_unit("ml", Ok(()))]
    #[case::valid_oz_unit("count", Ok(()))]
    fn accepts_valid_units(#[case] unit: &str, #[case] expected: Result<(), ValidationError>) {
        let mut barcode_details = valid_details();
        barcode_details.unit = unit.to_string();
        assert_eq!(validate(&barcode_details), expected)
    }

    #[rstest]
    #[case::invalid_grams_unit("oz", Err(ValidationError::InvalidUnit))]
    #[case::invalid_ml_unit("lb", Err(ValidationError::InvalidUnit))]
    #[case::invalid_oz_unit("asd", Err(ValidationError::InvalidUnit))]
    #[case::empty_unit("", Err(ValidationError::EmptyField("unit")))]
    fn rejects_invalid_units(#[case] unit: &str, #[case] expected: Result<(), ValidationError>) {
        let mut barcode_details = valid_details();
        barcode_details.unit = unit.to_string();
        assert_eq!(validate(&barcode_details), expected)
    }

    #[rstest]
    #[case::valid_product("Canned corn",  Ok(()))]
    #[case::valid_oz_unit("", Err(ValidationError::EmptyField("name")))]
    fn barcode_details_name_validation(
        #[case] product_name: &str,
        #[case] expected: Result<(), ValidationError>,
    ) {
        let mut barcode_details = valid_details();
        barcode_details.name = product_name.to_string();
        assert_eq!(validate(&barcode_details), expected)
    }

    #[rstest]
    #[case::valid_product_type("canned-corn",  Ok(()))]
    #[case::empty_product_type("", Err(ValidationError::EmptyField("product_type")))]
    fn barcode_details_product_type_validation(
        #[case] product_type: &str,
        #[case] expected: Result<(), ValidationError>,
    ) {
        let mut barcode_details = valid_details();
        barcode_details.product_type = product_type.to_string();
        assert_eq!(validate(&barcode_details), expected)
    }

    #[rstest]
    #[case::valid_package_size(dec!(10),  Ok(()))]
    #[case::valid_package_size(dec!(10.5),  Ok(()))]
    #[case::valid_oz_unit(dec!(-10.5), Err(ValidationError::SizeIsNotNonzeroPositive))]
    fn barcode_details_package_size_validation(
        #[case] package_size: Decimal,
        #[case] expected: Result<(), ValidationError>,
    ) {
        let mut barcode_details = valid_details();
        barcode_details.package_size = package_size;
        assert_eq!(validate(&barcode_details), expected)
    }

    #[rstest]
    #[case::valid_12_digits("123456789123",  Ok(()))]
    #[case::valid_13_digits("1234567891234", Ok(()))]
    fn accepts_valid_barcode(#[case] barcode: &str, #[case] expected: Result<(), ValidationError>) {
        assert_eq!(validate_barcode(barcode), expected)
    }

    #[rstest]
    #[case::invalid_too_short("12345", Err(ValidationError::InvalidLength))]
    #[case::invalid_too_long("12345678901234", Err(ValidationError::InvalidLength))]
    #[case::invalid_contains_letter(
        "12345678901a",
        Err(ValidationError::BarcodeIncludesNonNumerics)
    )]
    #[case::invalid_contains_symbols(
        "12345678901a",
        Err(ValidationError::BarcodeIncludesNonNumerics)
    )]
    #[case::invalid_empty_string("", Err(ValidationError::InvalidLength))]
    fn errs_on_invalid_barcode(
        #[case] barcode: &str,
        #[case] expected: Result<(), ValidationError>,
    ) {
        assert_eq!(validate_barcode(barcode), expected)
    }
}
