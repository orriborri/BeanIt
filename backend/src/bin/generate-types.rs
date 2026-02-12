// Binary to generate TypeScript types from Rust structs

use coffee_brewing_backend::models::*;
use coffee_brewing_backend::domains::brews::handlers::BrewListQuery;
use ts_rs::TS;

fn main() {
    // Export all TypeScript types
    BrewSession::export().expect("Failed to export BrewSession");
    CreateBrewRequest::export().expect("Failed to export CreateBrewRequest");
    BrewListResponse::export().expect("Failed to export BrewListResponse");
    BrewListQuery::export().expect("Failed to export BrewListQuery");
    ErrorResponse::export().expect("Failed to export ErrorResponse");
    
    // Export grinder types
    Grinder::export().expect("Failed to export Grinder");
    CreateGrinderRequest::export().expect("Failed to export CreateGrinderRequest");
    GrinderListResponse::export().expect("Failed to export GrinderListResponse");

    // Export brew method types
    BrewMethod::export().expect("Failed to export BrewMethod");
    CreateBrewMethodRequest::export().expect("Failed to export CreateBrewMethodRequest");
    BrewMethodListResponse::export().expect("Failed to export BrewMethodListResponse");

    println!("TypeScript types generated successfully!");
}
