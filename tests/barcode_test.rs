mod common;
use smart_pantry_service::models::barcodes::{
    BarcodeDetails, get_barcode_in_database, put_barcode_in_database,
};
use sqlx::PgPool;

use crate::common::valid_details;

#[sqlx::test]
async fn save_inserts_a_barcode(db: PgPool) {
    put_barcode_in_database(&db, "012345678905", &valid_details())
        .await
        .unwrap();

    let name: String = sqlx::query_scalar("SELECT name FROM barcodes WHERE barcode = $1")
        .bind("012345678905")
        .fetch_one(&db)
        .await
        .unwrap();

    assert_eq!(name, "Hy-Vee Corn");
}

#[sqlx::test]
async fn get_a_barcode_from_db(db: PgPool) {
    let details = valid_details();
    let barcode = "012345678905";

    sqlx::query(
        "INSERT INTO barcodes (barcode, name, product_type, package_size, unit)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(barcode)
    .bind(&details.name)
    .bind(&details.product_type)
    .bind(details.package_size)
    .bind(&details.unit)
    .execute(&db)
    .await
    .unwrap();

    let barcode_details = get_barcode_in_database(&db, barcode).await.unwrap();

    assert_eq!(barcode_details, Some(details));
}
