// Binary to generate OpenAPI spec JSON file

use coffee_brewing_backend::openapi::ApiDoc;
use utoipa::OpenApi;
use std::fs;

fn main() {
    let spec = ApiDoc::openapi().to_pretty_json().expect("Failed to serialize OpenAPI spec");
    fs::write("openapi.json", &spec).expect("Failed to write openapi.json");
    println!("OpenAPI spec written to openapi.json");
}
