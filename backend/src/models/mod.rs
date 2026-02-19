// Data models for the application

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use ts_rs::TS;

/// Represents a brew session stored in the database
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct BrewSession {
    pub id: String,
    pub brew_method: String,
    pub coffee_origin: String,
    pub grinder_used: String,
    pub grind_size: String,
    pub grind_range: String,
    pub water_temperature: f32,
    pub brew_time: i32,
    pub coffee_amount: Option<f32>,
    pub coffee_water_ratio: Option<String>,
    pub rating: Option<i32>,
    pub feedback: Option<String>,
    pub suggestions: Option<String>,
    pub is_template: bool,
    pub tasting_notes: String,
    pub created_at: DateTime<Utc>,
}

/// Request payload for creating a new brew session
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct CreateBrewRequest {
    pub brew_method: String,
    pub coffee_origin: String,
    pub grinder_used: String,
    pub grind_size: String,
    pub grind_range: String,
    pub water_temperature: f32,
    pub brew_time: i32,
    pub coffee_amount: Option<f32>,
    pub coffee_water_ratio: Option<String>,
    pub rating: Option<i32>,
    pub feedback: Option<String>,
    pub suggestions: Option<String>,
    pub is_template: Option<bool>,
    pub tasting_notes: String,
}

impl CreateBrewRequest {
    /// Validates the brew request data
    /// Returns Ok(()) if valid, Err with validation messages if invalid
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Validate required fields are not empty
        if self.brew_method.trim().is_empty() {
            errors.push("brew_method is required".to_string());
        }
        if self.coffee_origin.trim().is_empty() {
            errors.push("coffee_origin is required".to_string());
        }
        if self.grinder_used.trim().is_empty() {
            errors.push("grinder_used is required".to_string());
        }
        if self.grind_size.trim().is_empty() {
            errors.push("grind_size is required".to_string());
        }
        if self.grind_range.trim().is_empty() {
            errors.push("grind_range is required".to_string());
        }

        // Validate water temperature (0-100°C)
        if self.water_temperature < 0.0 || self.water_temperature > 100.0 {
            errors.push(format!(
                "water_temperature must be between 0-100°C, got {}°C",
                self.water_temperature
            ));
        }

        // Validate brew time is positive
        if self.brew_time <= 0 {
            errors.push(format!(
                "brew_time must be positive, got {} seconds",
                self.brew_time
            ));
        }

        // Validate coffee amount if provided
        if let Some(amount) = self.coffee_amount {
            if amount <= 0.0 {
                errors.push(format!(
                    "coffee_amount must be positive, got {} grams",
                    amount
                ));
            }
            if amount > 1000.0 {
                errors.push(format!(
                    "coffee_amount must be 1000 grams or less, got {} grams",
                    amount
                ));
            }
        }

        // Validate coffee/water ratio if provided
        if let Some(ratio) = &self.coffee_water_ratio {
            if ratio.trim().is_empty() {
                errors.push("coffee_water_ratio cannot be empty if provided".to_string());
            } else if ratio.len() > 20 {
                errors.push("coffee_water_ratio must be 20 characters or less".to_string());
            } else {
                // Validate ratio format (e.g., "1:15", "1:16.5", "15g:250ml")
                let ratio_patterns = [
                    regex::Regex::new(r"^1:\d+(\.\d+)?$").unwrap(), // 1:15, 1:16.5
                    regex::Regex::new(r"^\d+(\.\d+)?:\d+(\.\d+)?$").unwrap(), // 15:250, 20.5:300
                    regex::Regex::new(r"^\d+(\.\d+)?g:\d+(\.\d+)?ml$").unwrap(), // 20g:300ml
                ];
                
                if !ratio_patterns.iter().any(|pattern| pattern.is_match(ratio)) {
                    errors.push(format!(
                        "coffee_water_ratio must be in format '1:15', '20:300', or '20g:300ml', got '{}'",
                        ratio
                    ));
                }
            }
        }

        // Validate rating if provided (1-5 scale)
        if let Some(rating) = self.rating {
            if !(1..=5).contains(&rating) {
                errors.push(format!(
                    "rating must be between 1-5, got {}",
                    rating
                ));
            }
        }

        // Validate feedback if provided
        if let Some(feedback) = &self.feedback {
            if feedback.trim().is_empty() {
                errors.push("feedback cannot be empty if provided".to_string());
            } else if feedback.len() > 1000 {
                errors.push("feedback must be 1000 characters or less".to_string());
            }
        }

        // Validate suggestions if provided
        if let Some(suggestions) = &self.suggestions {
            if suggestions.trim().is_empty() {
                errors.push("suggestions cannot be empty if provided".to_string());
            } else if suggestions.len() > 1000 {
                errors.push("suggestions must be 1000 characters or less".to_string());
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// Response containing a paginated list of brew sessions
#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct BrewListResponse {
    pub brews: Vec<BrewSession>,
    pub total: i64,
    pub page: i32,
    pub limit: i32,
}

/// Represents a brew method stored in the database
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct BrewMethod {
    pub id: String,
    pub name: String,
    #[schema(nullable = true)]
    pub description: Option<String>,
    #[schema(nullable = true)]
    pub brewer_id: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Request payload for creating a new brew method
#[derive(Debug, Clone, Deserialize, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct CreateBrewMethodRequest {
    #[schema(example = "V60")]
    pub name: String,
    #[schema(nullable = true, example = "Pour-over method using Hario V60 dripper")]
    pub description: Option<String>,
    #[schema(nullable = true)]
    pub brewer_id: Option<String>,
}

impl CreateBrewMethodRequest {
    /// Validates the brew method request data
    /// Returns Ok(()) if valid, Err with validation messages if invalid
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Validate required fields are not empty
        if self.name.trim().is_empty() {
            errors.push("name is required".to_string());
        }

        // Validate name length (reasonable limits)
        if self.name.len() > 100 {
            errors.push("name must be 100 characters or less".to_string());
        }

        // Validate description length if provided
        if let Some(desc) = &self.description {
            if desc.len() > 500 {
                errors.push("description must be 500 characters or less".to_string());
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// Response containing a list of brew methods
#[derive(Debug, Clone, Serialize, Deserialize, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct BrewMethodListResponse {
    pub brew_methods: Vec<BrewMethod>,
}

/// Represents a grinder stored in the database
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct Grinder {
    pub id: String,
    pub name: String,
    pub brand: String,
    pub grinder_type: String,
    #[schema(nullable = true)]
    pub scale_type: Option<String>,
    #[schema(nullable = true)]
    pub scale_min: Option<String>,
    #[schema(nullable = true)]
    pub scale_max: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Request payload for creating a new grinder
#[derive(Debug, Clone, Deserialize, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct CreateGrinderRequest {
    #[schema(example = "C40 MK4")]
    pub name: String,
    #[schema(example = "Comandante")]
    pub brand: String,
    #[schema(example = "Manual")]
    pub grinder_type: String,
    #[schema(nullable = true, example = "step")]
    pub scale_type: Option<String>,
    #[schema(nullable = true, example = "0")]
    pub scale_min: Option<String>,
    #[schema(nullable = true, example = "40")]
    pub scale_max: Option<String>,
}

impl CreateGrinderRequest {
    /// Validates the grinder request data
    /// Returns Ok(()) if valid, Err with validation messages if invalid
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        // Validate required fields are not empty
        if self.name.trim().is_empty() {
            errors.push("name is required".to_string());
        }
        if self.brand.trim().is_empty() {
            errors.push("brand is required".to_string());
        }
        if self.grinder_type.trim().is_empty() {
            errors.push("grinder_type is required".to_string());
        }

        // Validate grinder_type is either "Manual" or "Electric"
        let valid_types = ["Manual", "Electric"];
        if !valid_types.contains(&self.grinder_type.as_str()) {
            errors.push(format!(
                "grinder_type must be 'Manual' or 'Electric', got '{}'",
                self.grinder_type
            ));
        }

        // Validate scale fields if provided
        if let Some(scale_type) = &self.scale_type {
            let valid_scale_types = ["step", "sliding"];
            if !valid_scale_types.contains(&scale_type.as_str()) {
                errors.push(format!(
                    "scale_type must be 'step' or 'sliding', got '{}'",
                    scale_type
                ));
            }
        }

        // If scale_type is provided, scale_min and scale_max must also be provided
        if self.scale_type.is_some() {
            if self.scale_min.is_none() {
                errors.push("scale_min is required when scale_type is provided".to_string());
            }
            if self.scale_max.is_none() {
                errors.push("scale_max is required when scale_type is provided".to_string());
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// Response containing a list of grinders
#[derive(Debug, Clone, Serialize, Deserialize, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct GrinderListResponse {
    pub grinders: Vec<Grinder>,
}

/// Standard error response structure
#[derive(Debug, Serialize, Deserialize, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct ErrorResponse {
    pub error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<String>>,
}

impl ErrorResponse {
    /// Creates a new error response with a single error message
    pub fn new(error: impl Into<String>) -> Self {
        Self {
            error: error.into(),
            details: None,
        }
    }

    /// Creates a new error response with error message and details
    pub fn with_details(error: impl Into<String>, details: Vec<String>) -> Self {
        Self {
            error: error.into(),
            details: Some(details),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_brew_method_request_validation_success() {
        let request = CreateBrewMethodRequest {
            name: "V60".to_string(),
            description: Some("Pour-over method using Hario V60 dripper".to_string()),
            brewer_id: None,
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_brew_method_request_validation_no_description() {
        let request = CreateBrewMethodRequest {
            name: "Aeropress".to_string(),
            description: None,
            brewer_id: None,
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_brew_method_request_validation_empty_name() {
        let request = CreateBrewMethodRequest {
            name: "".to_string(),
            description: Some("Test description".to_string()),
            brewer_id: None,
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("name is required"));
    }

    #[test]
    fn test_create_brew_method_request_validation_name_too_long() {
        let request = CreateBrewMethodRequest {
            name: "a".repeat(101), // 101 characters
            description: None,
            brewer_id: None,
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("name must be 100 characters or less"));
    }

    #[test]
    fn test_create_brew_method_request_validation_description_too_long() {
        let request = CreateBrewMethodRequest {
            name: "V60".to_string(),
            description: Some("a".repeat(501)), // 501 characters
            brewer_id: None,
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("description must be 500 characters or less"));
    }

    #[test]
    fn test_create_brew_method_request_validation_multiple_errors() {
        let request = CreateBrewMethodRequest {
            name: "".to_string(),
            description: Some("a".repeat(501)),
            brewer_id: None,
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().any(|e| e.contains("name is required")));
        assert!(errors.iter().any(|e| e.contains("description must be 500 characters or less")));
    }

    #[test]
    fn test_create_grinder_request_validation_success() {
        let request = CreateGrinderRequest {
            name: "C40 MK4".to_string(),
            brand: "Comandante".to_string(),
            grinder_type: "Manual".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_grinder_request_validation_electric_type() {
        let request = CreateGrinderRequest {
            name: "Encore".to_string(),
            brand: "Baratza".to_string(),
            grinder_type: "Electric".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_grinder_request_validation_invalid_type() {
        let request = CreateGrinderRequest {
            name: "Test Grinder".to_string(),
            brand: "Test Brand".to_string(),
            grinder_type: "Automatic".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("grinder_type must be 'Manual' or 'Electric'"));
        assert!(errors[0].contains("Automatic"));
    }

    #[test]
    fn test_create_grinder_request_validation_empty_fields() {
        let request = CreateGrinderRequest {
            name: "".to_string(),
            brand: "   ".to_string(),
            grinder_type: "Manual".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 2);
        assert!(errors.iter().any(|e| e.contains("name")));
        assert!(errors.iter().any(|e| e.contains("brand")));
    }

    #[test]
    fn test_create_grinder_request_validation_multiple_errors() {
        let request = CreateGrinderRequest {
            name: "".to_string(),
            brand: "".to_string(),
            grinder_type: "Invalid".to_string(),
            scale_type: None,
            scale_min: None,
            scale_max: None,
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 3);
        assert!(errors.iter().any(|e| e.contains("name")));
        assert!(errors.iter().any(|e| e.contains("brand")));
        assert!(errors.iter().any(|e| e.contains("grinder_type")));
    }

    #[test]
    fn test_create_brew_request_validation_success() {
        let request = CreateBrewRequest {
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
            suggestions: None,
            is_template: None,
            tasting_notes: "Floral notes with citrus finish".to_string(),
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_brew_request_validation_success_without_coffee_amount() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,
            tasting_notes: "Floral notes with citrus finish".to_string(),
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_brew_request_validation_coffee_water_ratio_formats() {
        // Test valid ratio formats
        let valid_ratios = vec![
            "1:15",
            "1:16.5", 
            "20:300",
            "22.5:375",
            "20g:300ml",
            "18.5g:250ml"
        ];

        for ratio in valid_ratios {
            let request = CreateBrewRequest {
                brew_method: "Pour Over".to_string(),
                coffee_origin: "Ethiopia".to_string(),
                grinder_used: "Comandante".to_string(),
                grind_size: "Medium-Fine".to_string(),
                grind_range: "15".to_string(),
                water_temperature: 93.0,
                brew_time: 180,
                coffee_amount: Some(20.0),
                coffee_water_ratio: Some(ratio.to_string()),
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

                tasting_notes: "Test".to_string(),
            };
            assert!(request.validate().is_ok(), "Ratio '{}' should be valid", ratio);
        }
    }

    #[test]
    fn test_create_brew_request_validation_coffee_water_ratio_invalid_formats() {
        let invalid_ratios = vec![
            "15", // Missing colon
            "1:", // Missing second part
            ":15", // Missing first part
            "1:15:20", // Too many parts
            "abc:15", // Non-numeric
            "1:abc", // Non-numeric
            "1 : 15", // Spaces
            "20g:300g", // Both with units
            "20ml:300ml", // Wrong units
        ];

        for ratio in invalid_ratios {
            let request = CreateBrewRequest {
                brew_method: "Pour Over".to_string(),
                coffee_origin: "Ethiopia".to_string(),
                grinder_used: "Comandante".to_string(),
                grind_size: "Medium-Fine".to_string(),
                grind_range: "15".to_string(),
                water_temperature: 93.0,
                brew_time: 180,
                coffee_amount: Some(20.0),
                coffee_water_ratio: Some(ratio.to_string()),
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

                tasting_notes: "Test".to_string(),
            };
            let result = request.validate();
            assert!(result.is_err(), "Ratio '{}' should be invalid", ratio);
            let errors = result.unwrap_err();
            assert!(errors.iter().any(|e| e.contains("coffee_water_ratio")));
        }
    }

    #[test]
    fn test_create_brew_request_validation_coffee_water_ratio_empty() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(20.0),
            coffee_water_ratio: Some("".to_string()),
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.iter().any(|e| e.contains("coffee_water_ratio cannot be empty")));
    }

    #[test]
    fn test_create_brew_request_validation_coffee_water_ratio_too_long() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(20.0),
            coffee_water_ratio: Some("1:15_very_long_ratio_string".to_string()), // > 20 chars
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert!(errors.iter().any(|e| e.contains("coffee_water_ratio must be 20 characters or less")));
    }

    #[test]
    fn test_create_brew_request_validation_coffee_amount_negative() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(-5.0),
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("coffee_amount must be positive"));
        assert!(errors[0].contains("-5"));
    }

    #[test]
    fn test_create_brew_request_validation_coffee_amount_too_large() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(1500.0),
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("coffee_amount must be 1000 grams or less"));
        assert!(errors[0].contains("1500"));
    }

    #[test]
    fn test_create_brew_request_validation_coffee_amount_boundary_values() {
        // Test minimum valid value (just above 0)
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(0.1),
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };
        assert!(request.validate().is_ok());

        // Test maximum valid value
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: Some(1000.0),
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };
        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_brew_request_validation_temperature_too_low() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: -5.0,
            brew_time: 180,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("water_temperature must be between 0-100°C"));
        assert!(errors[0].contains("-5"));
    }

    #[test]
    fn test_create_brew_request_validation_temperature_too_high() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 150.0,
            brew_time: 180,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("water_temperature must be between 0-100°C"));
        assert!(errors[0].contains("150"));
    }

    #[test]
    fn test_create_brew_request_validation_temperature_boundary_min() {
        let request = CreateBrewRequest {
            brew_method: "Cold Brew".to_string(),
            coffee_origin: "Colombia".to_string(),
            grinder_used: "Baratza".to_string(),
            grind_size: "Coarse".to_string(),
            grind_range: "30".to_string(),
            water_temperature: 0.0,
            brew_time: 43200,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Cold brew test".to_string(),
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_brew_request_validation_temperature_boundary_max() {
        let request = CreateBrewRequest {
            brew_method: "Turkish".to_string(),
            coffee_origin: "Turkey".to_string(),
            grinder_used: "Manual".to_string(),
            grind_size: "Extra Fine".to_string(),
            grind_range: "5".to_string(),
            water_temperature: 100.0,
            brew_time: 240,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Boiling water test".to_string(),
        };

        assert!(request.validate().is_ok());
    }

    #[test]
    fn test_create_brew_request_validation_empty_required_fields() {
        let request = CreateBrewRequest {
            brew_method: "".to_string(),
            coffee_origin: "   ".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 180,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 3);
        assert!(errors.iter().any(|e| e.contains("brew_method")));
        assert!(errors.iter().any(|e| e.contains("coffee_origin")));
        assert!(errors.iter().any(|e| e.contains("grind_size")));
    }

    #[test]
    fn test_create_brew_request_validation_negative_brew_time() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: -10,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("brew_time must be positive"));
        assert!(errors[0].contains("-10"));
    }

    #[test]
    fn test_create_brew_request_validation_zero_brew_time() {
        let request = CreateBrewRequest {
            brew_method: "Pour Over".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "Comandante".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "15".to_string(),
            water_temperature: 93.0,
            brew_time: 0,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("brew_time must be positive"));
    }

    #[test]
    fn test_create_brew_request_validation_multiple_errors() {
        let request = CreateBrewRequest {
            brew_method: "".to_string(),
            coffee_origin: "Ethiopia".to_string(),
            grinder_used: "".to_string(),
            grind_size: "Medium-Fine".to_string(),
            grind_range: "".to_string(),
            water_temperature: 150.0,
            brew_time: -5,
            coffee_amount: None,
            coffee_water_ratio: None,
            rating: None,
            feedback: None,
            suggestions: None,
            is_template: None,

            tasting_notes: "Test".to_string(),
        };

        let result = request.validate();
        assert!(result.is_err());
        let errors = result.unwrap_err();
        assert_eq!(errors.len(), 5);
        assert!(errors.iter().any(|e| e.contains("brew_method")));
        assert!(errors.iter().any(|e| e.contains("grinder_used")));
        assert!(errors.iter().any(|e| e.contains("grind_range")));
        assert!(errors.iter().any(|e| e.contains("water_temperature")));
        assert!(errors.iter().any(|e| e.contains("brew_time")));
    }

    #[test]
    fn test_error_response_new() {
        let error = ErrorResponse::new("Something went wrong");
        assert_eq!(error.error, "Something went wrong");
        assert!(error.details.is_none());
    }

    #[test]
    fn test_error_response_with_details() {
        let details = vec![
            "brew_method is required".to_string(),
            "water_temperature must be between 0-100°C".to_string(),
        ];
        let error = ErrorResponse::with_details("Validation failed", details.clone());
        assert_eq!(error.error, "Validation failed");
        assert_eq!(error.details, Some(details));
    }

    #[test]
    fn test_brew_list_response_structure() {
        let brews = vec![];
        let response = BrewListResponse {
            brews,
            total: 0,
            page: 1,
            limit: 20,
        };
        assert_eq!(response.total, 0);
        assert_eq!(response.page, 1);
        assert_eq!(response.limit, 20);
        assert_eq!(response.brews.len(), 0);
    }
}

/// Represents a coffee bean stored in the database
#[derive(Debug, Clone, Serialize, Deserialize, FromRow, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct CoffeeBean {
    pub id: String,
    pub name: String,
    pub origin: String,
    pub roast_level: String,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Request payload for creating a new coffee bean
#[derive(Debug, Clone, Deserialize, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct CreateCoffeeBeanRequest {
    pub name: String,
    pub origin: String,
    pub roast_level: String,
    pub notes: Option<String>,
}

impl CreateCoffeeBeanRequest {
    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();

        if self.name.trim().is_empty() {
            errors.push("name is required".to_string());
        } else if self.name.len() > 100 {
            errors.push("name must be 100 characters or less".to_string());
        }

        if self.origin.trim().is_empty() {
            errors.push("origin is required".to_string());
        } else if self.origin.len() > 100 {
            errors.push("origin must be 100 characters or less".to_string());
        }

        if self.roast_level.trim().is_empty() {
            errors.push("roast_level is required".to_string());
        } else if self.roast_level.len() > 50 {
            errors.push("roast_level must be 50 characters or less".to_string());
        }

        if let Some(notes) = &self.notes {
            if notes.len() > 500 {
                errors.push("notes must be 500 characters or less".to_string());
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

/// Response containing a list of coffee beans
#[derive(Debug, Serialize, Deserialize, TS, utoipa::ToSchema)]
#[ts(export, export_to = "../types/")]
#[serde(rename_all = "camelCase")]
pub struct CoffeeBeanListResponse {
    pub coffee_beans: Vec<CoffeeBean>,
}
