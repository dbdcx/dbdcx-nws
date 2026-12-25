//! The layers, whose columns are those of the fields of the server.

use crate::layer::Layer;
use crate::value::Type::*;

pub static LAYERS: &[Layer] = &[
    // Current watches, warnings and advisories
    Layer {
        function: "nws_warnings",
        url: "https://mapservices.weather.noaa.gov/eventdriven/rest/services/WWA/watch_warn_adv/MapServer/1",
        id: "objectid",

        columns: &[
            ("objectid", BigInt),
            ("prod_type", Varchar),
            ("msg_type", Varchar),
            ("phenom", Varchar),
            ("url", Varchar),
            ("expiration", Varchar),
            ("onset", Varchar),
            ("ends", Varchar),
            ("issuance", Varchar),
            ("event", Varchar),
            ("sig", Varchar),
            ("wfo", Varchar),
            ("idp_filedate", BigInt),
            ("idp_ingestdate", BigInt),
            ("cap_id", Varchar),
            ("geometry", Geometry),
        ],
    },
];
