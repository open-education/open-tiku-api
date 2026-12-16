use crate::api::req::question::{
    CreateQuestionReq, DeleteReq, PendingReq, QuestionListReq, QuestionSimilarListReq, UndoReq,
};
use crate::api::resp::question::{CountQuestionResp, QuestionInfoResp, QuestionListResp};
use crate::app::conf::WebAppState;
use crate::middleware::user::UserInfo;
use crate::service::question;
use crate::util::response::ApiResponse;
use actix_web::{get, post, web};

// 添加题目请求

// 添加题目
#[post("/add")]
pub async fn add(
    app_state: web::Data<WebAppState>,
    req: web::Json<CreateQuestionReq>,
    user_info: UserInfo,
) -> ApiResponse<i64> {
    ApiResponse::response(question::add(&app_state, req.into_inner(), user_info).await)
}

#[get("/info/{id}")]
pub async fn info(
    app_state: web::Data<WebAppState>,
    path: web::Path<(i64,)>,
) -> ApiResponse<QuestionInfoResp> {
    ApiResponse::response(question::info(&app_state, path.into_inner().0).await)
}

// 题目列表
#[post("/list")]
pub async fn list(
    app_state: web::Data<WebAppState>,
    req: web::Json<QuestionListReq>,
    user_info: Option<UserInfo>,
) -> ApiResponse<QuestionListResp> {
    ApiResponse::response(question::list(&app_state, req.into_inner(), user_info).await)
}

// 通过变式题获取母题
#[get("/base/{id}")]
pub async fn base(
    app_state: web::Data<WebAppState>,
    path: web::Path<(i64,)>,
) -> ApiResponse<QuestionInfoResp> {
    ApiResponse::response(question::base(&app_state, path.into_inner().0).await)
}

#[post("/similar")]
pub async fn similar(
    app_state: web::Data<WebAppState>,
    req: web::Json<QuestionSimilarListReq>,
    user_info: Option<UserInfo>,
) -> ApiResponse<QuestionListResp> {
    ApiResponse::response(question::similar(&app_state, req.into_inner(), user_info).await)
}

#[post("/delete")]
pub async fn delete(
    app_state: web::Data<WebAppState>,
    req: web::Json<DeleteReq>,
    user_info: UserInfo,
) -> ApiResponse<bool> {
    ApiResponse::response(question::delete(&app_state, req.into_inner(), user_info).await)
}

#[get("/count")]
pub async fn count(
    app_state: web::Data<WebAppState>,
    user_info: UserInfo,
) -> ApiResponse<Vec<CountQuestionResp>> {
    ApiResponse::response(question::count(&app_state, user_info).await)
}

#[post("/pending")]
pub async fn pending(
    app_state: web::Data<WebAppState>,
    req: web::Json<PendingReq>,
    user_info: UserInfo,
) -> ApiResponse<bool> {
    ApiResponse::response(question::pending(&app_state, req.into_inner(), user_info).await)
}

#[post("/undo")]
pub async fn undo(
    app_state: web::Data<WebAppState>,
    req: web::Json<UndoReq>,
    user_info: UserInfo,
) -> ApiResponse<bool> {
    ApiResponse::response(question::undo(&app_state, req.into_inner(), user_info).await)
}
