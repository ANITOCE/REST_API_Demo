use actix_web::{error, HttpResponse, Result, http::StatusCode};
use serde::Serialize;
use std::fmt;

#[allow(dead_code)]
#[derive(Debug, Serialize)]
pub enum rError {
    ActixError(String),
    TeraError(String),
    NotFound(String),
}

#[derive(Debug, Serialize)]
pub struct rErrorResponse {
    pub error_message: String,
}

impl std::error::Error for rError {}

impl rError {
    fn error_response(&self) -> String {
        match self {
            rError::ActixError(msg) => {
                println!("Server Error occurred: {:?}", msg);
                return "Internal Server Error".into();
            },
            rError::TeraError(msg) => {
                println!("Template Error occurred: {:?}", msg);
                return msg.into();
            },
            rError::NotFound(msg) => {
                println!("Not Found Error occurred: {:?}", msg);
                return msg.into();
            },
        }
    }
}

impl error::ResponseError for rError {
    fn status_code(&self) -> StatusCode {
        return match self {
            rError::ActixError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            rError::TeraError(_) => StatusCode::INTERNAL_SERVER_ERROR,
            rError::NotFound(_) => StatusCode::NOT_FOUND,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let error_message = self.error_response();
        let error_response = rErrorResponse { error_message };

        return HttpResponse::build(self.status_code()).json(error_response);
    }
}

impl fmt::Display for rError {
    fn fmt(&self, f: &mut fmt::Formatter) -> Result<(), fmt::Error> {
        return write!(f, "{}", self);
    }
}

impl From<actix_web::error::Error> for rError {
    fn from(err: actix_web::error::Error) -> Self {
        return rError::ActixError(err.to_string());
    }
}