use crate::dbaccess::teacher::*;
use crate::errors::rError;
use crate::models::teacher::*;
use crate::state::AppState;

use actix_web::{web, HttpResponse};

pub async fn get_all_teachers(app_state: web::Data<AppState>) -> Result<HttpResponse, rError> {
    get_all_teachers_db(&app_state.db)
        .await
        .map(|teachers| HttpResponse::Ok().json(teachers))
}

pub async fn get_teacher_details(
    app_state: web::Data<AppState>,
    path: web::Path<i32>,
) -> Result<HttpResponse, rError> {
    let teacher_id = path.into_inner();
    get_teacher_details_db(&app_state.db, teacher_id)
        .await
        .map(|teacher| HttpResponse::Ok().json(teacher))
}

/*
* test: 
    curl -X POST localhost:3000/teachers/ 
    -H "Content-Type: application/json"  
    -d '{ "teacher_name":"Jessica", "teacher_pic_url":"http://teacher1.com/teacher1.pic", "teacher_profile":"Experienced professional"}'
*/
pub async fn post_new_teacher(
    new_teacher: web::Json<CreateTeacher>,
    app_state: web::Data<AppState>,
) -> Result<HttpResponse, rError> {
    post_new_teacher_db(&app_state.db, CreateTeacher::from(new_teacher))
        .await
        .map(|teacher| HttpResponse::Ok().json(teacher))
}

// Update teacher details
/*
* test:
    curl -X PUT localhost:3000/teachers/4 
    -H "Content-Type: application/json"  
    -d '{"teacher_name":"James", "teacher_pic_url":"http://james.com/pic","teacher_profile":"Expert in thermodynamics"}'
*/
pub async fn update_teacher_details(
    app_state: web::Data<AppState>,
    /*web::Path(teacher_id)*/ path: web::Path<i32>,
    update_teacher: web::Json<UpdateTeacher>,
) -> Result<HttpResponse, rError> {
    let teacher_id = path.into_inner();
    update_teacher_details_db(&app_state.db, teacher_id, UpdateTeacher::from(update_teacher))
        .await
        .map(|teacher| HttpResponse::Ok().json(teacher))
}

/*
* test:
    curl -X DELETE http://localhost:3000/teachers/4
*/
pub async fn delete_teacher(
    app_state: web::Data<AppState>,
    /*web::Path(teacher_id)*/ path: web::Path<i32>,
) -> Result<HttpResponse, rError> {
    let teacher_id = path.into_inner();
    println!("{:#?}",teacher_id);
    delete_teacher_db(&app_state.db, teacher_id)
        .await
        .map(|teacher| HttpResponse::Ok().json(teacher))
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::http::StatusCode;
    use dotenv::dotenv;
    use sqlx::postgres::PgPoolOptions;
    use std::env;
    use std::sync::Mutex;

    #[actix_rt::test]
    async fn get_all_teachers_success_test() {
        dotenv().ok();
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");
        let pool = PgPoolOptions::new().connect(&database_url).await.unwrap();
        let app_state: web::Data<AppState> = web::Data::new(AppState {
            health_check_response: "".to_string(),
            visit_count: Mutex::new(0),
            db: pool,
        });
        let resp = get_all_teachers(app_state).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[actix_rt::test]
    async fn get_teacher_detail_success_test() {
        dotenv().ok();
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");
        let pool = PgPoolOptions::new().connect(&database_url).await.unwrap();
        let app_state: web::Data<AppState> = web::Data::new(AppState {
            health_check_response: "".to_string(),
            visit_count: Mutex::new(0),
            db: pool,
        });
        let parameters: web::Path<i32> = web::Path::from(3);
        let resp = get_teacher_details(app_state, parameters).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[ignore]
    #[actix_rt::test]
    async fn post_teacher_success_test() {
        dotenv().ok();
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");
        let pool = PgPoolOptions::new().connect(&database_url).await.unwrap();
        let app_state: web::Data<AppState> = web::Data::new(AppState {
            health_check_response: "".to_string(),
            visit_count: Mutex::new(0),
            db: pool,
        });
        let new_teacher_msg = CreateTeacher {
            teacher_name: "Post teacher Test".into(),
            teacher_pic_url: "http://teacher.s3.com/ssdfds".into(),
            teacher_profile: "This Teacher is a test".into(),
        };
        let teacher_param = web::Json(new_teacher_msg);
        let resp = post_new_teacher(teacher_param, app_state).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }
    // Delete teacher
    #[ignore]
    #[actix_rt::test]
    async fn delete_teacher_success_test() {
        dotenv().ok();
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is not set in .env file");
        let pool = PgPoolOptions::new().connect(&database_url).await.unwrap();
        let app_state: web::Data<AppState> = web::Data::new(AppState {
            health_check_response: "".to_string(),
            visit_count: Mutex::new(0),
            db: pool,
        });
        let parameters: web::Path<i32> = web::Path::from(2);
        let resp = delete_teacher(app_state, parameters).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }
}