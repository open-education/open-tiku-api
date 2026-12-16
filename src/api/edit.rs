use crate::api::req::edit::CommonEditStatusReq;
use crate::app::conf::WebAppState;
use crate::middleware::user::TeacherUserInfo;
use crate::service::edit;
use crate::util::response::ApiResponse;
use actix_web::{post, web};

// 编辑状态等

// 更新题目状态
#[post("/question/status")]
pub async fn question_status(
    app_state: web::Data<WebAppState>,
    req: web::Json<CommonEditStatusReq>,
    user_info: TeacherUserInfo,
) -> ApiResponse<bool> {
    ApiResponse::response(edit::question_status(&app_state, req.into_inner(), user_info).await)
}

// 更新试卷状态
#[post("/paper/status")]
pub async fn paper_status(
    app_state: web::Data<WebAppState>,
    req: web::Json<CommonEditStatusReq>,
    user_info: TeacherUserInfo,
) -> ApiResponse<bool> {
    ApiResponse::response(edit::paper_status(&app_state, req.into_inner(), user_info).await)
}

// 更新投诉状态
#[post("/report/status")]
pub async fn report_status(
    app_state: web::Data<WebAppState>,
    req: web::Json<CommonEditStatusReq>,
    user_info: TeacherUserInfo,
) -> ApiResponse<bool> {
    ApiResponse::response(edit::report_status(&app_state, req.into_inner(), user_info).await)
}
