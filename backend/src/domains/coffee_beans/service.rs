// Coffee bean service - business logic and validation

use crate::models::{CoffeeBean, CoffeeBeanListResponse, CreateCoffeeBeanRequest};
use super::repository as coffee_bean_repository;
use sqlx::SqlitePool;

pub async fn create_coffee_bean(
    pool: &SqlitePool,
    request: CreateCoffeeBeanRequest,
) -> Result<CoffeeBean, String> {
    request.validate().map_err(|errors| errors.join(", "))?;
    coffee_bean_repository::create_coffee_bean(pool, &request)
        .await
        .map_err(|e| format!("Failed to create coffee bean: {}", e))
}

pub async fn get_coffee_beans(pool: &SqlitePool) -> Result<CoffeeBeanListResponse, String> {
    let coffee_beans = coffee_bean_repository::get_coffee_beans(pool)
        .await
        .map_err(|e| format!("Failed to fetch coffee beans: {}", e))?;
    
    Ok(CoffeeBeanListResponse { coffee_beans })
}

pub async fn get_coffee_bean_by_id(pool: &SqlitePool, id: &str) -> Result<CoffeeBean, String> {
    if id.trim().is_empty() {
        return Err("ID cannot be empty".to_string());
    }
    
    coffee_bean_repository::get_coffee_bean_by_id(pool, id)
        .await
        .map_err(|_| "Coffee bean not found".to_string())
}

pub async fn delete_coffee_bean(pool: &SqlitePool, id: &str) -> Result<(), String> {
    if id.trim().is_empty() {
        return Err("ID cannot be empty".to_string());
    }
    
    coffee_bean_repository::delete_coffee_bean(pool, id)
        .await
        .map_err(|_| "Coffee bean not found".to_string())
}
