use crate::state::AppState;
use actix_web::{HttpResponse, web};

pub async fn health_check_handler(data: web::Data<AppState>) -> HttpResponse {
    let health_check_response = &data.health_check_response;
    let mut visit_count = data.visit_count.lock().unwrap();
    let response = format!("{} {} times", health_check_response, *visit_count);
    *visit_count += 1;
    
    return HttpResponse::Ok().json(response);
}