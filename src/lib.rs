//! NWS: U.S. Weather Warnings. layers.rs has the layers of an ArcGIS server, and layer.rs their table function.
//!
//! A port of functions of the DuckDB extension opendata (https://github.com/am2222/duckdb-opendata), MIT license,
//! Copyright 2026 The duckdb-opendata contributors.

mod features;
mod geometry;
mod http;
mod layer;
mod layers;
mod pages;
mod value;

use layer::ReadLayer;

dbdcx::export! {
    table "nws_warnings" => ReadLayer,
}
