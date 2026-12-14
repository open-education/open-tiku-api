use crate::model::question::{Content, Diagnosis, QuestionOption, Step};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::types::Json;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateQuestionReq {
    pub id: Option<i64>,
    pub qid: Option<String>,                      // 题目标识
    pub code: Option<String>,                     // 题目码
    pub role_desc: Option<String>,                // 题目角色
    pub duration: Option<i16>,                    // 耗时
    pub edition: Option<String>,                  // 版本
    pub check_method: Option<String>,             // 判题方法
    pub chapter_id: Option<i32>,                  // 末级章节标识
    pub chapter_path: Option<String>,             // 末级章节完整父路径
    pub knowledge_id: Option<i32>,                // 末级知识点标识
    pub knowledge_path: Option<String>,           // 末级知识点完整父路径
    pub question_cate_id: i32,                    // 题型主键
    pub source_id: Option<i64>,                   // 变式题父主键
    pub relation_type: i16,                       // 题目归属类型
    pub question_type_id: i32,                    // 题型类型主键
    pub question_tag_ids: Option<Vec<i32>>,       // 题型标签主键
    pub question_dimension_ids: Option<Vec<i32>>, // 核心素养
    pub level_id: i32,                            // 分层体系
    pub scene_ids: Option<Vec<i32>>,              // 适用场景
    pub mistake_tip_ids: Option<Vec<i32>>,        // 常见错误
    pub main_checkpoint: Option<String>,          // 主卡点
    pub diagnosis_set: Option<Json<Vec<String>>>, // 诊断卡点集
    pub author_id: Option<i64>,                   // 作者, 内部逻辑生成
    pub source: String,                           // 来源
    pub original_name: String,                    // 原创者昵称
    pub status: i16,

    pub title: String,                 // 标题
    pub content_plain: Option<String>, // 去除公式等特殊字符的标题, 为了搜索用, 内部逻辑生成
    pub comment: Option<String>,       // 标题补充说明

    // 使用 rust_decimal 处理 0.5 精度问题
    pub difficulty_level: Decimal, // 题目难易程度

    pub images: Option<Json<Vec<String>>>, // 题目图片列表

    pub options: Option<Json<Vec<QuestionOption>>>, // 选项内容
    pub options_layout: Option<i16>,                // 使用 i16 对应数据库 SMALLINT

    // 答案与解析
    pub answer: Option<String>,                      // 参考答案
    pub knowledge: Option<String>,                   // 知识点文本描述
    pub diagnosis_tab: Option<Json<Vec<Diagnosis>>>, // 诊断表
    pub analysis: Option<Json<Content>>,             // 解题分析
    pub process: Option<Json<Content>>,              // 解题过程
    pub steps: Option<Json<Vec<Step>>>,              // 解题步骤
    pub remark: Option<String>,                      // 易错备注
    pub remark_ext: Option<String>,                  // 其它备注
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionListReq {
    pub source: String,
    pub chapter_path: Option<String>,
    pub knowledge_path: Option<String>,
    pub question_cate_ids: Option<Vec<i32>>,
    pub question_type_id: Option<i32>,
    pub dimension_ids: Option<Vec<i32>>, // 核心素养
    pub status: Option<i16>,
    pub ids: Option<Vec<i64>>,
    pub title_val: Option<String>,
    pub tag_ids: Option<Vec<i32>>,
    pub level_ids: Option<Vec<i32>>,
    pub scene_ids: Option<Vec<i32>>,
    pub mistake_tip_ids: Option<Vec<i32>>,
    pub page_no: i32,
    pub page_size: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionSimilarListReq {
    pub source: String,
    pub question_id: i64,
    pub question_cate_id: i32,
    pub question_type_id: Option<i32>,
    pub question_dimension_ids: Option<Vec<i32>>, // 核心素养
    pub status: Option<i16>,
    pub tag_ids: Option<Vec<i32>>,
    pub page_no: i32,
    pub page_size: i32,
}

// 删除请求
#[derive(Deserialize)]
pub struct DeleteReq {
    pub id: i64,
}

// 提交审核
#[derive(Deserialize)]
pub struct PendingReq {
    pub id: i64,
}

// 撤回草稿
#[derive(Deserialize)]
pub struct UndoReq {
    pub id: i64,
}
