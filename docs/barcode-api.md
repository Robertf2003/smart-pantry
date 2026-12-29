# Barcode API

Looks up a product by barcode, and saves it the first time it is scanned.

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/barcodes/{barcode}` | Check whether a barcode is known |
| PUT | `/api/barcodes/{barcode}` | Create or update a barcode |

## User flow

```
scan -> GET /api/barcodes/{barcode}
          |- 200 -> show the product, ready to inventory
          |- 400 -> ask the user to scan again
          |- 404 -> user fills in the details
                      -> PUT /api/barcodes/{barcode}
                           |- 201 -> show the product, ready to inventory
                           |- 422 -> show what to fix
```

## Fields

| Field | Type | Rules |
|---|---|---|
| `barcode` | string | 8 to 14 digits. Set by the URL, not the PUT body |
| `name` | string | Required, not blank |
| `product_type` | string | Required, not blank. Saved trimmed and in lowercase |
| `package_size` | number | Required, greater than 0 |
| `unit` | string | `g`, `ml` or `count` |

A 13-digit barcode that starts with 0 is saved and looked up without that 0,
because some scanners add it to 12-digit US barcodes.

## Example 1: known barcode

```bash
curl -i http://localhost:8080/api/barcodes/012345678905
```

`200 OK`

```json
{
  "barcode": "012345678905",
  "name": "Hy-Vee Corn",
  "product_type": "canned corn",
  "package_size": 425,
  "unit": "g"
}
```

## Example 2: new barcode

The lookup finds nothing:

```bash
curl -i http://localhost:8080/api/barcodes/098765432109
```

`404 Not Found`

```json
{ "error": "barcode not found" }
```

The user fills in the details and the app saves them:

```bash
curl -i -X PUT http://localhost:8080/api/barcodes/098765432109 \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Walmart Corn",
    "product_type": "Canned Corn",
    "package_size": 822,
    "unit": "g"
  }'
```

`201 Created`

```json
{
  "barcode": "098765432109",
  "name": "Walmart Corn",
  "product_type": "canned corn",
  "package_size": 822,
  "unit": "g"
}
```

The next GET for this barcode returns `200` with the same body.

## Example 3: fix an existing barcode

PUT replaces the whole entry, so send every field, not only the changed one.

```bash
curl -i -X PUT http://localhost:8080/api/barcodes/098765432109 \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Great Value Corn",
    "product_type": "canned corn",
    "package_size": 822,
    "unit": "g"
  }'
```

`200 OK`, with the updated body.

If `product_type` changes, pantry items with this barcode are updated too, so
totals stay correct.

## Example 4: errors

Not a barcode (GET or PUT):

```bash
curl -i http://localhost:8080/api/barcodes/abc
```

`400 Bad Request`

```json
{ "error": "barcode must be 8 to 14 digits" }
```

Invalid details, such as `"package_size": 0`:

`422 Unprocessable Entity`

```json
{ "error": "package_size must be greater than 0" }
```

## Status codes

| Status | GET | PUT |
|---|---|---|
| 200 | Found | Updated an existing barcode |
| 201 | - | Created a new barcode |
| 400 | Not a barcode | Not a barcode |
| 404 | Not saved yet | - |
| 422 | - | Invalid details |

## Not included yet

- **Authentication:** PUT will require it later. Until then, anyone who can
  reach the server can change a barcode.
- **Open Food Facts:** could prefill the form after a 404.
- **Pantry items:** adding a scanned package to the inventory.
