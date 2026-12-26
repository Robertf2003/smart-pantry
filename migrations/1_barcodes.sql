CREATE TABLE barcodes (
    barcode       text PRIMARY KEY CHECK (barcode ~ '^[0-9]{8,14}$'),
    name          text NOT NULL,
    product_type  text NOT NULL CHECK (product_type = lower(trim(product_type))),
    package_size  numeric(10,2) NOT NULL CHECK (package_size > 0),
    unit          text NOT NULL CHECK (unit IN ('g', 'ml', 'count'))
);
