// Coffee bean HTTP handlers

use crate::models::{CreateCoffeeBeanRequest, ErrorResponse};
use super::service as coffee_bean_service;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use sqlx::SqlitePool;

pub async fn create_coffee_bean(
    State(pool): State<SqlitePool>,
    Json(request): Json<CreateCoffeeBeanRequest>,
) -> impl IntoResponse {
    match coffee_bean_service::create_coffee_bean(&pool, request).await {
        Ok(bean) => (StatusCode::CREATED, Json(bean)).into_response(),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse::new(e)),
        )
            .into_response(),
    }
}

pub async fn get_coffee_beans(State(pool): State<SqlitePool>) -> impl IntoResponse {
    match coffee_bean_service::get_coffee_beans(&pool).await {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse::new(e)),
        )
            .into_response(),
    }
}

pub async fn get_coffee_bean_by_id(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match coffee_bean_service::get_coffee_bean_by_id(&pool, &id).await {
        Ok(bean) => (StatusCode::OK, Json(bean)).into_response(),
        Err(e) => (StatusCode::NOT_FOUND, Json(ErrorResponse::new(e))).into_response(),
    }
}

pub async fn delete_coffee_bean(
    State(pool): State<SqlitePool>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    match coffee_bean_service::delete_coffee_bean(&pool, &id).await {
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => (StatusCode::NOT_FOUND, Json(ErrorResponse::new(e))).into_response(),
    }
}
