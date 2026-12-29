CREATE TABLE pantry_items (
    id            bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    barcode       text REFERENCES barcodes(barcode),
    name          text NOT NULL,
    product_type  text NOT NULL CHECK (product_type = lower(trim(product_type))),
    package_size  numeric(10,2) NOT NULL CHECK (package_size > 0),
    amount_left   numeric(10,2) NOT NULL CHECK (amount_left >= 0),
    unit          text NOT NULL CHECK (unit IN ('g', 'ml', 'count')),
    created_at    timestamptz NOT NULL DEFAULT now(),
    deleted_at    timestamptz
);
