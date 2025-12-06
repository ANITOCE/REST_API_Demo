use actix_web::web;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Debug, Clone)]
pub struct Teacher {
    pub teacher_id: i32,
    pub teacher_name: String,
    pub teacher_pic_url: String,
    pub teacher_profile: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct CreateTeacher {
    pub teacher_name: String,
    pub teacher_pic_url: String,
    pub teacher_profile: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct UpdateTeacher {
    pub teacher_name: Option<String>,
    pub teacher_pic_url: Option<String>,
    pub teacher_profile: Option<String>,
}

impl From<web::Json<CreateTeacher>> for CreateTeacher {
    fn from(new_teacher: web::Json<CreateTeacher>) -> Self {
        CreateTeacher {
            teacher_name: new_teacher.teacher_name.clone(),
            teacher_pic_url: new_teacher.teacher_pic_url.clone(),
            teacher_profile: new_teacher.teacher_profile.clone(),
        }
    }
}

impl From<web::Json<UpdateTeacher>> for UpdateTeacher {
    fn from(update_teacher: web::Json<UpdateTeacher>) -> Self {
        UpdateTeacher {
            teacher_name: update_teacher.teacher_name.clone(),
            teacher_pic_url: update_teacher.teacher_pic_url.clone(),
            teacher_profile: update_teacher.teacher_profile.clone(),
        }
    }
}