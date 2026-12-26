# nws

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension. The current watches, warnings and advisories for weather in the United States with their areas, from the National Weather Service.

It is a port of the functions for this source in the DuckDB extension [opendata](https://github.com/am2222/duckdb-opendata),
and keeps their names, arguments and columns.

| Function | |
| --- | --- |
| [`nws_warnings`](#nws_warnings) | Current watches, warnings and advisories |

An argument that is left out or NULL has its default. Some names are words of SQL and need quotes, e.g. `"where" => …`.

Geometries are WKT. SQL casts them: `geometry::geography`.

A value that does not have the type of its column is NULL.

## Access

The host has to grant the functions the origin `https://mapservices.weather.noaa.gov`. In a browser the source also has to allow requests from other origins (CORS).

The server rebuilds the layer about every two minutes. For some seconds it then answers that there are no warnings, so an
empty result is worth a second query.

## Functions

### nws_warnings

`nws_warnings(bbox, where => …, max_allowable_offset => …, page_size => …)`: Current watches, warnings and advisories.

```sql
SELECT * FROM nws_warnings(ARRAY[-125.0, 24.0, -66.0, 50.0]) LIMIT 10
```

| Argument | Type | Default | |
| --- | --- | --- | --- |
| `bbox` | double[] | required | `ARRAY[west, south, east, north]` in EPSG:4326 |
| `where` | varchar |  | ArcGIS WHERE clause on the layer's fields (not sent when NULL) |
| `max_allowable_offset` | double | 0.0001 | simplify geometry by this many degrees (0.0001 is about 10 m); 0 for full detail; at least 0 |
| `page_size` | bigint | 1000 | features per request (the service's maxRecordCount is 4000); at least 1 |

| Column | Type | |
| --- | --- | --- |
| `objectid` | bigint | Row id assigned by ArcGIS. |
| `prod_type` | varchar | Hazard Type |
| `msg_type` | varchar | Message Type |
| `phenom` | varchar | Hazard Abbreviation |
| `url` | varchar | URL |
| `expiration` | timestamp with time zone | Expiration |
| `onset` | timestamp with time zone | Onset |
| `ends` | timestamp with time zone | Ends |
| `issuance` | timestamp with time zone | Issuance |
| `event` | varchar | Event |
| `sig` | varchar | Alert Type |
| `wfo` | varchar | Forecast Office |
| `idp_filedate` | timestamp with time zone | GIS File Date |
| `idp_ingestdate` | timestamp with time zone | GIS Ingest Date |
| `cap_id` | varchar | Message ID |
| `geometry` | varchar (WKT) | esriGeometryPolygon, EPSG:4326 |

## How it reads

Planning sends no requests: the columns are part of the extension, and wrong arguments fail there.

One worker asks the ArcGIS server for pages of GeoJSON with only the columns of the function, or with
all fields if their names are too long for a URL. It asks for one page, then for 2
and 4 at a time, until a page is not full and the server does not say that there is more. Features are parsed a few
MB at a time, because they take several times the memory of their text.

Requests are sent up to 3 times if they fail or the server answers 500, 502, 503 or 504. Events for the log of the host are
`read`, with the `rows`, and `retry`, with the `url` and the `status`.

## Build and test

`bazel build //:nws` builds `bazel-bin/nws.wasm`. `bazel test //...` runs the tests, rustfmt and clippy:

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
| [nws_warnings](https://www.weather.gov/alerts) | Public Domain (U.S. Government work) | NOAA National Weather Service |
