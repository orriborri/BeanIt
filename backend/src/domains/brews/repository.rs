// Repository layer for brew session database operations

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::models::{BrewSession, CreateBrewRequest};

/// Creates a new brew session in the database
/// Returns the created BrewSession with generated ID and timestamp
pub async fn create_brew(
    pool: &SqlitePool,
    request: CreateBrewRequest,
) -> Result<BrewSession, sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    let created_at = Utc::now();

    sqlx::query(
        "INSERT INTO brew_sessions 
         (id, brew_method, coffee_origin, grinder_used, grind_size, grind_range, 
          water_temperature, brew_time, coffee_amount, coffee_water_ratio, rating, feedback, suggestions, is_template, tasting_notes, created_at) 
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&request.brew_method)
    .bind(&request.coffee_origin)
    .bind(&request.grinder_used)
    .bind(&request.grind_size)
    .bind(&request.grind_range)
    .bind(request.water_temperature)
    .bind(request.brew_time)
    .bind(request.coffee_amount)
    .bind(&request.coffee_water_ratio)
    .bind(request.rating)
    .bind(&request.feedback)
    .bind(&request.suggestions)
    .bind(request.is_template.unwrap_or(false))
    .bind(&request.tasting_notes)
    .bind(created_at.to_rfc3339())
    .execute(pool)
    .await?;

    Ok(BrewSession {
        id,
        brew_method: request.brew_method,
        coffee_origin: request.coffee_origin,
        grinder_used: request.grinder_used,
        grind_size: request.grind_size,
        grind_range: request.grind_range,
        water_temperature: request.water_temperature,
        brew_time: request.brew_time,
        coffee_amount: request.coffee_amount,
        coffee_water_ratio: request.coffee_water_ratio,
        rating: request.rating,
        feedback: request.feedback,
        suggestions: request.suggestions,
        is_template: request.is_template.unwrap_or(false),
        tasting_notes: request.tasting_notes,
        created_at,
    })
}

/// Retrieves a paginated list of brew sessions, sorted by created_at descending
/// Returns a tuple of (brew sessions, total count)
pub async fn get_brews(
    pool: &SqlitePool,
    page: i32,
    limit: i32,
) -> Result<(Vec<BrewSession>, i64), sqlx::Error> {
    let offset = (page - 1) * limit;

    // Get total count
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM brew_sessions")
        .fetch_one(pool)
        .await?;

    // Get paginated brews
    let brews = sqlx::query_as::<_, BrewSession>(
        "SELECT id, brew_method, coffee_origin, grinder_used, grind_size, grind_range, 
                water_temperature, brew_time, coffee_amount, coffee_water_ratio, rating, feedback, suggestions, is_template, tasting_notes, created_at 
         FROM brew_sessions 
         ORDER BY created_at DESC 
         LIMIT ? OFFSET ?",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((brews, total.0))
}

/// Retrieves a specific brew session by ID
/// Returns None if the brew session is not found
pub async fn get_brew_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<Option<BrewSession>, sqlx::Error> {
    let brew = sqlx::query_as::<_, BrewSession>(
        "SELECT id, brew_method, coffee_origin, grinder_used, grind_size, grind_range, 
                water_temperature, brew_time, coffee_amount, coffee_water_ratio, rating, feedback, suggestions, is_template, tasting_notes, created_at 
         FROM brew_sessions 
         WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(brew)
}

/// Retrieves all brew sessions marked as templates
/// Returns templates sorted by created_at descending
pub async fn get_brew_templates(
    pool: &SqlitePool,
) -> Result<Vec<BrewSession>, sqlx::Error> {
    let templates = sqlx::query_as::<_, BrewSession>(
        "SELECT id, brew_method, coffee_origin, grinder_used, grind_size, grind_range, 
                water_temperature, brew_time, coffee_amount, coffee_water_ratio, rating, feedback, suggestions, is_template, tasting_notes, created_at 
         FROM brew_sessions 
         WHERE is_template = TRUE
         ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;

    Ok(templates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::{init_db, init_test_db};

    async fn setup_test_db() -> SqlitePool {
        let pool = init_test_db().await;
        pool
    }

    fn create_test_request() -> CreateBrewRequest {
        CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(20.0),
            coffee_water_ratio: Some("1:15".to_string()),
            rating: Some(4),
            feedback: Some("Great brew with excellent flavor balance".to_string()),
            suggestions: Some("Try grinding slightly finer next time for more extraction".to_string()),
            is_template: Some(false),
            tasting_notes: "Floral notes with citrus finish".to_string(),
        }
    }

    #[tokio::test]
    async fn test_create_brew_success() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let result = create_brew(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew session");

        let brew = result.unwrap();
        assert!(!brew.id.is_empty(), "ID should be generated");
        assert_eq!(brew.brew_method, request.brew_method);
        assert_eq!(brew.coffee_origin, request.coffee_origin);
        assert_eq!(brew.grinder_used, request.grinder_used);
        assert_eq!(brew.grind_size, request.grind_size);
        assert_eq!(brew.grind_range, request.grind_range);
        assert_eq!(brew.water_temperature, request.water_temperature);
        assert_eq!(brew.brew_time, request.brew_time);
        assert_eq!(brew.coffee_amount, request.coffee_amount);
        assert_eq!(brew.coffee_water_ratio, request.coffee_water_ratio);
        assert_eq!(brew.rating, request.rating);
        assert_eq!(brew.feedback, request.feedback);
        assert_eq!(brew.suggestions, request.suggestions);
        assert_eq!(brew.is_template, request.is_template.unwrap_or(false));
        assert_eq!(brew.tasting_notes, request.tasting_notes);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_without_coffee_amount() {
        let pool = setup_test_db().await;
        let mut request = create_test_request();
        request.coffee_amount = None;
        request.coffee_water_ratio = None;

        let result = create_brew(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew session without coffee amount");

        let brew = result.unwrap();
        assert_eq!(brew.coffee_amount, None);
        assert_eq!(brew.coffee_water_ratio, None);
        assert_eq!(brew.brew_method, request.brew_method);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_generates_unique_ids() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let brew1 = create_brew(&pool, request.clone()).await.unwrap();
        let brew2 = create_brew(&pool, request.clone()).await.unwrap();

        assert_ne!(brew1.id, brew2.id, "IDs should be unique");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_by_id_found() {
        let pool = setup_test_db().await;
        let request = create_test_request();

        let created = create_brew(&pool, request).await.unwrap();
        let result = get_brew_by_id(&pool, &created.id).await;

        assert!(result.is_ok(), "Failed to retrieve brew session");
        let brew = result.unwrap();
        assert!(brew.is_some(), "Brew session should be found");

        let brew = brew.unwrap();
        assert_eq!(brew.id, created.id);
        assert_eq!(brew.brew_method, created.brew_method);
        assert_eq!(brew.coffee_origin, created.coffee_origin);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_by_id_not_found() {
        let pool = setup_test_db().await;

        let result = get_brew_by_id(&pool, "non-existent-id").await;
        assert!(result.is_ok(), "Query should succeed");
        assert!(result.unwrap().is_none(), "Should return None for non-existent ID");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brews_empty_database() {
        let pool = setup_test_db().await;

        let result = get_brews(&pool, 1, 20).await;
        assert!(result.is_ok(), "Failed to retrieve brews");

        let (brews, total) = result.unwrap();
        assert_eq!(brews.len(), 0, "Should return empty list");
        assert_eq!(total, 0, "Total count should be 0");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brews_pagination() {
        let pool = setup_test_db().await;

        // Create 25 brew sessions
        for i in 0..25 {
            let mut request = create_test_request();
            request.brew_method = format!("Method {}", i);
            create_brew(&pool, request).await.unwrap();
        }

        // Get first page (20 items)
        let result = get_brews(&pool, 1, 20).await;
        assert!(result.is_ok(), "Failed to retrieve first page");
        let (brews, total) = result.unwrap();
        assert_eq!(brews.len(), 20, "First page should have 20 items");
        assert_eq!(total, 25, "Total count should be 25");

        // Get second page (5 items)
        let result = get_brews(&pool, 2, 20).await;
        assert!(result.is_ok(), "Failed to retrieve second page");
        let (brews, total) = result.unwrap();
        assert_eq!(brews.len(), 5, "Second page should have 5 items");
        assert_eq!(total, 25, "Total count should still be 25");

        // Get third page (0 items)
        let result = get_brews(&pool, 3, 20).await;
        assert!(result.is_ok(), "Failed to retrieve third page");
        let (brews, total) = result.unwrap();
        assert_eq!(brews.len(), 0, "Third page should be empty");
        assert_eq!(total, 25, "Total count should still be 25");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brews_sorted_by_created_at_desc() {
        let pool = setup_test_db().await;

        // Create brew sessions with slight delays to ensure different timestamps
        let mut request1 = create_test_request();
        request1.brew_method = "First".to_string();
        let brew1 = create_brew(&pool, request1).await.unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        let mut request2 = create_test_request();
        request2.brew_method = "Second".to_string();
        let brew2 = create_brew(&pool, request2).await.unwrap();

        tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;

        let mut request3 = create_test_request();
        request3.brew_method = "Third".to_string();
        let brew3 = create_brew(&pool, request3).await.unwrap();

        // Retrieve brews
        let result = get_brews(&pool, 1, 20).await;
        assert!(result.is_ok(), "Failed to retrieve brews");
        let (brews, _) = result.unwrap();

        assert_eq!(brews.len(), 3, "Should have 3 brews");
        // Most recent first
        assert_eq!(brews[0].id, brew3.id, "Third brew should be first");
        assert_eq!(brews[1].id, brew2.id, "Second brew should be second");
        assert_eq!(brews[2].id, brew1.id, "First brew should be last");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brews_custom_page_size() {
        let pool = setup_test_db().await;

        // Create 10 brew sessions
        for i in 0..10 {
            let mut request = create_test_request();
            request.brew_method = format!("Method {}", i);
            create_brew(&pool, request).await.unwrap();
        }

        // Get with page size of 3
        let result = get_brews(&pool, 1, 3).await;
        assert!(result.is_ok(), "Failed to retrieve brews");
        let (brews, total) = result.unwrap();
        assert_eq!(brews.len(), 3, "Should have 3 items");
        assert_eq!(total, 10, "Total should be 10");

        // Get page 2
        let result = get_brews(&pool, 2, 3).await;
        assert!(result.is_ok(), "Failed to retrieve brews");
        let (brews, _) = result.unwrap();
        assert_eq!(brews.len(), 3, "Should have 3 items");

        // Get page 4 (last page with 1 item)
        let result = get_brews(&pool, 4, 3).await;
        assert!(result.is_ok(), "Failed to retrieve brews");
        let (brews, _) = result.unwrap();
        assert_eq!(brews.len(), 1, "Should have 1 item");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_brew_session_crud_cycle() {
        let pool = setup_test_db().await;

        // CREATE
        let request = create_test_request();
        let created = create_brew(&pool, request.clone()).await.unwrap();
        assert_eq!(created.brew_method, request.brew_method);

        // READ by ID
        let retrieved = get_brew_by_id(&pool, &created.id).await.unwrap();
        assert!(retrieved.is_some());
        let retrieved = retrieved.unwrap();
        assert_eq!(retrieved.id, created.id);
        assert_eq!(retrieved.brew_method, created.brew_method);

        // READ in list
        let (brews, total) = get_brews(&pool, 1, 20).await.unwrap();
        assert_eq!(total, 1);
        assert_eq!(brews.len(), 1);
        assert_eq!(brews[0].id, created.id);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_with_boundary_values() {
        let pool = setup_test_db().await;

        // Test with minimum temperature
        let mut request = create_test_request();
        request.water_temperature = 0.0;
        let result = create_brew(&pool, request).await;
        assert!(result.is_ok(), "Should accept 0°C temperature");

        // Test with maximum temperature
        let mut request = create_test_request();
        request.water_temperature = 100.0;
        let result = create_brew(&pool, request).await;
        assert!(result.is_ok(), "Should accept 100°C temperature");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_with_all_field_types() {
        let pool = setup_test_db().await;

        let request = CreateBrewRequest {
            brew_method: "Aeropress".to_string(),
            coffee_origin: "Colombia".to_string(),
            grinder_used: "Baratza Encore".to_string(),
            grind_size: "Medium".to_string(),
            grind_range: "20".to_string(),
            water_temperature: 85.5,
            brew_time: 120,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,
            tasting_notes: "Smooth with chocolate notes and low acidity".to_string(),
        };

        let result = create_brew(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew with all field types");

        let brew = result.unwrap();
        assert_eq!(brew.water_temperature, 85.5, "Float should be preserved");
        assert_eq!(brew.brew_time, 120, "Integer should be preserved");
        assert!(
            brew.tasting_notes.len() > 20,
            "Long text should be preserved"
        );

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_as_template() {
        let pool = setup_test_db().await;
        let mut request = create_test_request();
        request.is_template = Some(true);

        let result = create_brew(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew session as template");

        let brew = result.unwrap();
        assert_eq!(brew.is_template, true);
        assert_eq!(brew.brew_method, request.brew_method);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_create_brew_default_not_template() {
        let pool = setup_test_db().await;
        let mut request = create_test_request();
        request.is_template = None; // Default should be false

        let result = create_brew(&pool, request.clone()).await;
        assert!(result.is_ok(), "Failed to create brew session");

        let brew = result.unwrap();
        assert_eq!(brew.is_template, false);

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_templates_empty() {
        let pool = setup_test_db().await;

        let result = get_brew_templates(&pool).await;
        assert!(result.is_ok(), "Failed to retrieve templates");

        let templates = result.unwrap();
        assert_eq!(templates.len(), 0, "Should return empty list when no templates");

        pool.close().await;
    }

    #[tokio::test]
    async fn test_get_brew_templates_with_data() {
        let pool = setup_test_db().await;

        // Create regular brew sessions
        let mut regular_request = create_test_request();
        regular_request.brew_method = "Regular 1".to_string();
        regular_request.is_template = Some(false);
        create_brew(&pool, regular_request).await.unwrap();

        let mut regular_request2 = create_test_request();
        regular_request2.brew_method = "Regular 2".to_string();
        regular_request2.is_template = None; // Default false
        create_brew(&pool, regular_request2).await.unwrap();

        // Create template brew sessions
        let mut template_request1 = create_test_request();
        template_request1.brew_method = "Template 1".to_string();
        template_request1.is_template = Some(true);
        create_brew(&pool, template_request1).await.unwrap();

        let mut template_request2 = create_test_request();
        template_request2.brew_method = "Template 2".to_string();
        template_request2.is_template = Some(true);
        create_brew(&pool, template_request2).await.unwrap();

        // Get templates
        let result = get_brew_templates(&pool).await;
        assert!(result.is_ok(), "Failed to retrieve templates");

        let templates = result.unwrap();
        assert_eq!(templates.len(), 2, "Should return only template brew sessions");

        // Verify all returned sessions are templates
        for template in &templates {
            assert_eq!(template.is_template, true);
            assert!(template.brew_method.starts_with("Template"));
        }

        // Verify they're sorted by created_at DESC (most recent first)
        if templates.len() > 1 {
            assert!(templates[0].created_at >= templates[1].created_at);
        }

        pool.close().await;
    }
}
