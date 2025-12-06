use actix_web::{error, http::StatusCode, HttpResponse, Result};
use serde::Serialize;
use sqlx::error::Error as SQLxError;
use std::fmt;

#[derive(Debug, Serialize)]
pub enum rError {
    DBError(String),
    ActixError(String),
    NotFound(String),
    InvalidInput(String),
}
#[derive(Debug, Serialize)]
pub struct rErrorResponse {
    error_message: String,
}

impl rError {
    fn error_response(&self) -> String {
        match self {
            rError::DBError(msg) => {
                println!("Database error occurred: {:?}", msg);
                "Database error".into()
            }
            rError::ActixError(msg) => {
                println!("Server error occurred: {:?}", msg);
                "Internal server error".into()
            }
            rError::NotFound(msg) => {
                println!("Not found error occurred: {:?}", msg);
                msg.into()
            }
            rError::InvalidInput(msg) => {
                println!("Invalid input error occurred: {:?}", msg);
                msg.into()
            }
        }
    }
}

impl error::ResponseError for rError {
    fn status_code(&self) -> StatusCode {
        match self {
            rError::DBError(_msg) | rError::ActixError(_msg) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
            rError::NotFound(_msg) => StatusCode::NOT_FOUND,
            rError::InvalidInput(_msg) => StatusCode::BAD_REQUEST,
        }
    }
    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code()).json(rErrorResponse {
            error_message: self.error_response(),
        })
    }
}

impl fmt::Display for rError {
    fn fmt(&self, f: &mut fmt::Formatter) -> Result<(), fmt::Error> {
        write!(f, "{}", self)
    }
}

impl From<actix_web::error::Error> for rError {
    fn from(err: actix_web::error::Error) -> Self {
        rError::ActixError(err.to_string())
    }
}

impl From<SQLxError> for rError {
    fn from(err: SQLxError) -> Self {
        rError::DBError(err.to_string())
    }
}