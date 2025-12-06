use actix_web::web;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;

use crate::errors::rError;

#[derive(Serialize, Debug, Clone, sqlx::FromRow)]
pub struct Course {
    pub teacher_id: i32,
    pub id: i32,
    pub name: String,
    pub time: Option<NaiveDateTime>,

    pub description: Option<String>,
    pub format: Option<String>,
    pub structure: Option<String>,
    pub duration: Option<String>,
    pub price: Option<i32>,
    pub language: Option<String>,
    pub level: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct CreateCourse {
    pub teacher_id: i32,
    pub name: String,
    pub description: Option<String>,
    pub format: Option<String>,
    pub structure: Option<String>,
    pub duration: Option<String>,
    pub price: Option<i32>,
    pub language: Option<String>,
    pub level: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct UpdateCourse {
    pub name: Option<String>,
    pub description: Option<String>,
    pub format: Option<String>,
    pub structure: Option<String>,
    pub duration: Option<String>,
    pub price: Option<i32>,
    pub language: Option<String>,
    pub level: Option<String>,
}

// impl From<web::Json<CreateCourse>> for CreateCourse {
//     fn from(new_course: web::Json<CreateCourse>) -> Self {
//         CreateCourse {
//             teacher_id: new_course.teacher_id,
//             name: new_course.name.clone(),
//             description: new_course.description.clone(),
//             format: new_course.format.clone(),
//             structure: new_course.structure.clone(),
//             level: new_course.level.clone(),
//             duration: new_course.duration.clone(),
//             language: new_course.language.clone(),
//             price: new_course.price,
//         }
//     }
// }

impl TryFrom<web::Json<CreateCourse>> for CreateCourse {
    type Error = rError;

    fn try_from(new_course: web::Json<CreateCourse>) -> Result<Self, Self::Error> {
        return Ok(CreateCourse {
            teacher_id: new_course.teacher_id,
            name: new_course.name.clone(),
            description: new_course.description.clone(),
            format: new_course.format.clone(),
            structure: new_course.structure.clone(),
            duration: new_course.duration.clone(),
            price: new_course.price,
            language: new_course.language.clone(),
            level: new_course.level.clone(),
        });
    }
}

impl From<web::Json<UpdateCourse>> for UpdateCourse {
    fn from(update_course: web::Json<UpdateCourse>) -> Self {
        UpdateCourse {
            name: update_course.name.clone(),
            description: update_course.description.clone(),
            format: update_course.format.clone(),
            structure: update_course.structure.clone(),
            duration: update_course.duration.clone(),
            price: update_course.price,
            language: update_course.language.clone(),
            level: update_course.level.clone(),
        }
    }
}

// impl From<web::Json<Course>> for Course {
//     fn from(course: web::Json<Course>) -> Self {
//         Course {
//             teacher_id: course.teacher_id,
//             id: course.id,
//             name: course.name.clone(),
//             time: course.time,
//             description: course.description.clone(),
//             format: course.format.clone(),
//             structure: course.structure.clone(),
//             duration: course.duration.clone(),
//             price: course.price,
//             language: course.language.clone(),
//             level: course.level.clone(),
//         }
//     }
// }