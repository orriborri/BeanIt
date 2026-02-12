// Coffee bean repository - database operations

use crate::models::{CoffeeBean, CreateCoffeeBeanRequest};
use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

pub async fn create_coffee_bean(
    pool: &SqlitePool,
    request: &CreateCoffeeBeanRequest,
) -> Result<CoffeeBean, sqlx::Error> {
    let id = Uuid::new_v4().to_string();
    let created_at = Utc::now();

    sqlx::query_as::<_, CoffeeBean>(
        "INSERT INTO coffee_beans (id, name, origin, roast_level, notes, created_at)
         VALUES (?, ?, ?, ?, ?, ?)
         RETURNING id, name, origin, roast_level, notes, created_at"
    )
    .bind(&id)
    .bind(&request.name)
    .bind(&request.origin)
    .bind(&request.roast_level)
    .bind(&request.notes)
    .bind(created_at)
    .fetch_one(pool)
    .await
}

pub async fn get_coffee_beans(pool: &SqlitePool) -> Result<Vec<CoffeeBean>, sqlx::Error> {
    sqlx::query_as::<_, CoffeeBean>(
        "SELECT id, name, origin, roast_level, notes, created_at
         FROM coffee_beans
         ORDER BY created_at DESC"
    )
    .fetch_all(pool)
    .await
}

pub async fn get_coffee_bean_by_id(
    pool: &SqlitePool,
    id: &str,
) -> Result<CoffeeBean, sqlx::Error> {
    sqlx::query_as::<_, CoffeeBean>(
        "SELECT id, name, origin, roast_level, notes, created_at
         FROM coffee_beans
         WHERE id = ?"
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn delete_coffee_bean(pool: &SqlitePool, id: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM coffee_beans WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
