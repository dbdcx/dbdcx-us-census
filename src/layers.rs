//! The layers, whose columns are those of the fields of the server.

use crate::layer::Layer;
use crate::value::Type::*;

pub static LAYERS: &[Layer] = &[
    // Census tracts (TIGERweb, current)
    Layer {
        function: "census_tracts",
        url: "https://tigerweb.geo.census.gov/arcgis/rest/services/TIGERweb/Tracts_Blocks/MapServer/0",
        id: "OBJECTID",

        columns: &[
            ("GEOID", Varchar),
            ("STATE", Varchar),
            ("COUNTY", Varchar),
            ("NAME", Varchar),
            ("AREALAND", Double),
            ("AREAWATER", Double),
            ("geometry", Geometry),
        ],
    },
    // Census block groups (TIGERweb, current)
    Layer {
        function: "census_block_groups",
        url: "https://tigerweb.geo.census.gov/arcgis/rest/services/TIGERweb/Tracts_Blocks/MapServer/1",
        id: "OBJECTID",

        columns: &[
            ("GEOID", Varchar),
            ("STATE", Varchar),
            ("COUNTY", Varchar),
            ("NAME", Varchar),
            ("AREALAND", Double),
            ("AREAWATER", Double),
            ("geometry", Geometry),
        ],
    },
];
