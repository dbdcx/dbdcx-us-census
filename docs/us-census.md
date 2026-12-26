# us-census

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The census tracts and block groups of the United States with their outlines, from TIGERweb of the U.S. Census Bureau.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`census_tracts`](#census_tracts) | Census tracts (TIGERweb, current) |
| [`census_block_groups`](#census_block_groups) | Census block groups (TIGERweb, current) |

An argument that is left out or NULL has its default. Some names are words of SQL and need quotes, e.g. `"where" => …`.

Geometries are WKT. SQL casts them: `geometry::geography`.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://tigerweb.geo.census.gov`. In a browser the source also has to allow requests from other origins (CORS).

## Functions

### census_tracts

`census_tracts(bbox, where => …, page_size => …)`: Census tracts (TIGERweb, current).

```sql
SELECT * FROM census_tracts(ARRAY[-90.35, 32.20, -90.05, 32.45]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause, e.g. STATE = '28' |
| `page_size` | bigint | 1000 | features per request; at least 1 |

| Column | Type | |
| --- | --- | --- |
| `GEOID` | varchar | Census tract geographic identifier: 11 digits = state FIPS (2) + county FIPS (3) + tract code (6), e.g. 28051950300. |
| `STATE` | varchar | state FIPS |
| `COUNTY` | varchar | county FIPS |
| `NAME` | varchar | Tract name with its legal/statistical description, e.g. Census Tract 9503. |
| `AREALAND` | double | land area, m² |
| `AREAWATER` | double | water area, m² |
| `geometry` | varchar (WKT) | polygon, EPSG:4326 |

### census_block_groups

`census_block_groups(bbox, where => …, page_size => …)`: Census block groups (TIGERweb, current).

```sql
SELECT * FROM census_block_groups(ARRAY[-90.35, 32.20, -90.05, 32.45], page_size => 40) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause, e.g. STATE = '28' |
| `page_size` | bigint | 1000 | features per request; at least 1 |

| Column | Type | |
| --- | --- | --- |
| `GEOID` | varchar | Block group geographic identifier: 12 digits = state FIPS (2) + county FIPS (3) + tract code (6) + block group (1), e.g. 280490101022. |
| `STATE` | varchar | state FIPS |
| `COUNTY` | varchar | county FIPS |
| `NAME` | varchar | Block group name with its legal/statistical description, e.g. Block Group 2. |
| `AREALAND` | double | land area, m² |
| `AREAWATER` | double | water area, m² |
| `geometry` | varchar (WKT) | polygon, EPSG:4326 |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One worker asks the ArcGIS server for pages of GeoJSON with only the columns of the function, or with
all fields if their names are too long for a URL. It asks for one page, then for 2
and 4 at a time, until a page is not full and the server does not say that there is more. Features are parsed a few
MB at a time, because they take several times the memory of their text.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:us-census` builds `bazel-bin/us-census.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

- `unit_test` tests the parts of the reader.
- `read_test` runs the compiled extension with `dbdcx-driver`, which answers its requests with short excerpts of real answers
  in `tests/`.
- `hyper_test_chromium` installs the extension in Hyper and plans the functions there. It sends no requests.

### How this repository uses the SDK

The SDK is the Bazel module `dbdcx`, pinned to a commit in `MODULE.bazel`. It brings the rule `dbdcx_rust`, the crate
`dbdcx` with its Arrow crates, the test hosts and the lint tests. Bazel reads some things only from the root module, so
this repository repeats them and has to update them with the pin:

- the Rust toolchain (`MODULE.bazel`)
- `.bazelversion`, and the flags of `.bazelrc`, e.g. for the isolated crates of the SDK
- the SDK workflow commit in `.github/workflows/build.yml` and `.github/workflows/release.yml`

To change the SDK and the extension together, point Bazel to a local checkout in `.bazelrc.user`, which git ignores:

```
common --override_module=dbdcx=/absolute/path/to/dbdc-extension-sdk
```

Afterwards push the SDK, update `commit` in `MODULE.bazel` and in both workflows, and test without the override.

## License

The functions are from [duckdb-opendata](https://github.com/am2222/duckdb-opendata), which is under the
[MIT license](../LICENSE-duckdb-opendata). The data:

| Source | License | Attribution |
| --- | --- | --- |
| [census](https://tigerweb.geo.census.gov/tigerwebmain/TIGERweb_main.html) | Public Domain (U.S. Government work) | U.S. Census Bureau TIGERweb |
