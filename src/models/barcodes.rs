use thiserror::Error;

#[derive(sqlx::FromRow)]
pub struct BarcodeDetails {
    pub name: String,
    pub product_type: String,
    pub package_size: Decimal,
    pub unit: String,
}

#[derive(Error, Debug, PartialEq, Eq)]
pub enum ValidationError {
    #[error("Barcode should only include numbers")]
    BarcodeIncludesNonNumerics,
    #[error("Barcode should be either 12 or 13 digits")]
    InvalidLength,
}

pub fn validate() -> Result<(), ValidationError> {
    Err(ValidationError::BarcodeIncludesNonNumerics)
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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    // fn valid_details() -> BarcodeDetails {
    //     BarcodeDetails {
    //         name: "Hy-Vee Corn".to_string(),
    //         product_type: "canned corn".to_string(),
    //         package_size: 425,
    //         unit: "g".to_string(),
    //     }
    // }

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
