use crate::api::req::edit::CommonEditStatusReq;
use crate::app::conf::WebAppState;
use crate::enums::paper::PaperStatus;
use crate::enums::question::QuestionStatus;
use crate::enums::report::ReportStatus;
use crate::middleware::user::TeacherUserInfo;
use crate::model::paper::{Paper, UpdatePaperReq};
use crate::model::question::{Question, UpdateQuestionReq};
use crate::model::report::{Report, UpdateReportReq};
use crate::service::stat;
use crate::util::error::AppError;
use chrono::Utc;
use tracing::error;
// 审核等逻辑是不管什么状态都属于审核, 所以记录了审核相关的信息

// 更新题目状态
pub async fn question_status(
    app_state: &WebAppState,
    req: CommonEditStatusReq,
    user_info: TeacherUserInfo,
) -> Result<bool, AppError> {
    if req.id <= 0 {
        return Err(AppError::param_error("题目标识不存在"));
    }

    let status = QuestionStatus::from_i16(req.status)
        .ok_or_else(|| AppError::business_error("不支持的状态变更"))?;

    let db = &app_state.db;

    let question = Question::find_by_id(db, req.id).await.map_err(|e| {
        error!("Select question id: {} err: {e}", req.id);
        AppError::db_error("查询题目失败")
    })?;
    if question.status != QuestionStatus::Pending as i16 {
        return Err(AppError::permission_denied("只有审核中的题目才需要审核"));
    }

    // 权限校验
    match status {
        QuestionStatus::Pending => {
            return Err(AppError::permission_denied("只有题目作者才能提交审核"));
        }
        QuestionStatus::Published | QuestionStatus::Rejected | QuestionStatus::Draft => {
            if status == QuestionStatus::Rejected
                && req.reject_reason.as_ref().is_none_or(String::is_empty)
            {
                return Err(AppError::business_error("拒绝审核必须说明原因"));
            }
        }
    }

    let update_req = UpdateQuestionReq {
        id: req.id,
        status: req.status,
        approve_id: user_info.0.user_id,
        reject_reason: req.reject_reason,
        approve_at: Some(Utc::now()),
    };

    let rows_affected = Question::update_status_by_id(db, update_req)
        .await
        .map_err(|e| {
            error!("Update status by id: {} err: {e}", req.id);
            AppError::db_error("更新题目失败")
        })?;

    // 审核通过后将题目追加到最新题目列表中
    if status == QuestionStatus::Published {
        let db = db.clone();
        let q_id = req.id;
        tokio::spawn(async move {
            let _ = stat::add_lastest_question_id(&db, q_id).await;
        });
    }

    Ok(rows_affected > 0)
}

// 更新试卷状态
pub async fn paper_status(
    app_state: &WebAppState,
    req: CommonEditStatusReq,
    user_info: TeacherUserInfo,
) -> Result<bool, AppError> {
    if req.id <= 0 {
        return Err(AppError::param_error("试卷标识不存在"));
    }

    let status = PaperStatus::from_i16(req.status)
        .ok_or_else(|| AppError::param_error("不支持的状态变更"))?;

    let db = &app_state.db;

    let paper = Paper::find_by_id(db, req.id)
        .await
        .map_err(|e| {
            error!("Edit select paper id: {} err: {e}", req.id);
            AppError::db_error("查询试卷失败")
        })?
        .ok_or_else(|| AppError::not_found("试卷不存在"))?;
    if paper.status != PaperStatus::Pending as i16 {
        return Err(AppError::permission_denied("只有审核中的试卷才需要审核"));
    }

    match status {
        PaperStatus::Pending => {
            return Err(AppError::permission_denied("只有试卷作者才能提交审核"));
        }
        PaperStatus::Published | PaperStatus::Rejected | PaperStatus::Draft => {
            if status == PaperStatus::Rejected
                && req.reject_reason.as_ref().is_none_or(String::is_empty)
            {
                return Err(AppError::business_error("拒绝审核必须说明原因"));
            }
        }
    }

    let update_req: UpdatePaperReq = UpdatePaperReq {
        id: req.id,
        status: req.status,
        approve_id: user_info.0.user_id,
        reject_reason: req.reject_reason,
        approve_at: Some(Utc::now()),
    };
    let rows_affected = Paper::update_status_by_id(db, update_req)
        .await
        .map_err(|e| {
            error!("Update paper status by id: {} err: {e}", req.id);
            AppError::db_error("更新试卷失败")
        })?;

    Ok(rows_affected > 0)
}

// 更新投诉状态
pub async fn report_status(
    app_state: &WebAppState,
    req: CommonEditStatusReq,
    user_info: TeacherUserInfo,
) -> Result<bool, AppError> {
    if req.id <= 0 {
        return Err(AppError::param_error("投诉标识不存在"));
    }

    ReportStatus::from_i16(req.status).ok_or_else(|| AppError::param_error("不支持的状态变更"))?;

    let db = &app_state.db;

    let raw = Report::find_by_id(db, req.id).await.map_err(|e| {
        error!("Edit select report id: {} err: {e}", req.id);
        AppError::db_error("查询投诉失败")
    })?;
    if raw.status != ReportStatus::Pending as i16 {
        return Err(AppError::permission_denied("只有待审核的投诉才需要审核"));
    }

    let update_req: UpdateReportReq = UpdateReportReq {
        id: req.id,
        status: req.status,
        approve_id: user_info.0.user_id,
        reject_reason: req.reject_reason,
        remark: req.remark,
        approve_at: Some(Utc::now()),
    };
    let rows_affected = Report::update_status_by_id(db, update_req)
        .await
        .map_err(|e| {
            error!("Update report status by id: {} err: {e}", req.id);
            AppError::db_error("更新投诉失败")
        })?;

    Ok(rows_affected > 0)
}
