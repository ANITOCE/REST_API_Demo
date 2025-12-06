use crate::errors::rError;
use crate::models::{TeacherRegisterForm, TeacherResponse};

use actix_web::{web, HttpResponse, Error, Result};
use serde_json::json;

pub async fn get_all_teachers(tmpl: web::Data<tera::Tera>) -> Result<HttpResponse, Error> {
    let awc_client = awc::Client::default();

    let res = awc_client
        .get("http://localhost:3000/teachers/")
        .send()
        .await
        .unwrap()
        .json::<Vec<TeacherResponse>>()
        .await
        // .unwrap();
        .map_err(|err| rError::ActixError(format!("无法获取教师列表: {}", err)))?;

    let mut ctx = tera::Context::new();
    ctx.insert("error", "");
    ctx.insert("teachers", &res);

    let s = tmpl.render("teachers.html", &ctx)
        .map_err(|_| rError::TeraError("Template error".to_string()))?;

    return Ok(HttpResponse::Ok().content_type("text/html").body(s));
}

pub async fn show_register_form(tmpl: web::Data<tera::Tera>) -> Result<HttpResponse, Error> {
    let mut ctx = tera::Context::new();
    ctx.insert("error", "");
    ctx.insert("current_name", "");
    ctx.insert("current_pic_url", "");
    ctx.insert("current_profile", "");

    let s = tmpl.render("register.html", &ctx)
        .map_err(|_| rError::TeraError("Template error".to_string()))?;

    return Ok(HttpResponse::Ok().content_type("text/html").body(s));
}

pub async fn handler_register(
    tmpl: web::Data<tera::Tera>,
    params: web::Form<TeacherRegisterForm>,
) -> Result<HttpResponse, Error> {
    let mut ctx = tera::Context::new();
    let s;
    if params.teacher_name == "Dave" {
        ctx.insert("error", "The name 'Dave' is not allowed.");
        ctx.insert("current_name", &params.teacher_name);
        ctx.insert("current_pic_url", &params.teacher_pic_url);
        ctx.insert("current_profile", &params.teacher_profile);

        s = tmpl.render("register.html", &ctx)
            .map_err(|_| rError::TeraError("Template error".to_string()))?;
    } else {

        let new_teacher = json!({
            "teacher_name": &params.teacher_name,
            "teacher_pic_url": &params.teacher_pic_url,
            "teacher_profile": &params.teacher_profile,
        });
        let awc_client = awc::Client::default();

        let _res = awc_client
            .post("http://localhost:3000/teachers/")
            .send_json(&new_teacher)
            .await
            .unwrap()
            .body()
            .await?;
        let teacher_response: TeacherResponse = serde_json::from_str(&std::str::from_utf8(&_res)?)?;
        s = format!(
            "Successfully registered teacher: {} with ID: {}",
            teacher_response.teacher_name, teacher_response.teacher_id
        );
    }

    return Ok(HttpResponse::Ok().content_type("text/html").body(s));
}