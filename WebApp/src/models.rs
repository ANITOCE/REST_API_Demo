use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct TeacherRegisterForm {
    pub teacher_name: String,
    pub teacher_pic_url: String,
    pub teacher_profile: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TeacherResponse {
    pub teacher_id: i32,
    pub teacher_name: String,
    pub teacher_pic_url: String,
    pub teacher_profile: String,
}