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
        crate::domains::coffee_beans::handlers::create_coffee_bean,
        crate::domains::coffee_beans::handlers::get_coffee_beans,
        crate::domains::coffee_beans::handlers::get_coffee_bean_by_id,
        crate::domains::coffee_beans::handlers::delete_coffee_bean,
    ),
    components(
        schemas(
            Grinder,
            CreateGrinderRequest,
            GrinderListResponse,
            BrewMethod,
            CreateBrewMethodRequest,
            BrewMethodListResponse,
            CoffeeBean,
            CreateCoffeeBeanRequest,
            CoffeeBeanListResponse,
            ErrorResponse,
        )
    ),
    tags(
        (name = "grinders", description = "Grinder management endpoints"),
        (name = "brew-methods", description = "Brew method management endpoints"),
        (name = "coffee-beans", description = "Coffee bean management endpoints")
    )
)]
pub struct ApiDoc;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_openapi_includes_coffee_bean_paths() {
        let doc = ApiDoc::openapi();

        assert!(doc.paths.paths.contains_key("/api/coffee-beans"));
        assert!(doc.paths.paths.contains_key("/api/coffee-beans/{id}"));
    }
}
