// OpenAPI documentation configuration

use utoipa::OpenApi;
use crate::models::*;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Coffee Brewing Tracker API",
        version = "1.0.0",
        description = "API for tracking coffee brewing sessions"
    ),
    paths(
        crate::domains::grinders::handlers::create_grinder,
        crate::domains::grinders::handlers::get_grinders,
        crate::domains::grinders::handlers::get_grinder_by_id,
        crate::domains::grinders::handlers::delete_grinder,
        crate::domains::brew_methods::handlers::create_brew_method,
        crate::domains::brew_methods::handlers::get_brew_methods,
        crate::domains::brew_methods::handlers::get_brew_method_by_id,
        crate::domains::brew_methods::handlers::delete_brew_method,
    ),
    components(
        schemas(
            Grinder,
            CreateGrinderRequest,
            GrinderListResponse,
            BrewMethod,
            CreateBrewMethodRequest,
            BrewMethodListResponse,
            ErrorResponse,
        )
    ),
    tags(
        (name = "grinders", description = "Grinder management endpoints"),
        (name = "brew-methods", description = "Brew method management endpoints")
    )
)]
pub struct ApiDoc;
