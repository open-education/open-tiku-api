use crate::model::question::{Content, CountQuestion, Diagnosis, Question, QuestionOption, Step};
use crate::util::local::to_local_datetime;
use rust_decimal::Decimal;
use serde::Serialize;
use sqlx::types::Json;

// 题库基本信息返回
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionBaseResp {
    pub id: i64,
    pub qid: Option<String>,                            // 题目标识
    pub code: Option<String>,                           // 题目码
    pub duration: Option<i16>,                          // 耗时
    pub edition: Option<String>,                        // 版本
    pub question_cate_id: i32,                          // 题型主键
    pub chapter_id: i32,                                // 末级章节标识
    pub chapter_path: String,                           // 末级章节完整父路径
    pub knowledge_id: i32,                              // 末级知识点标识
    pub knowledge_path: String,                         // 末级知识点完整父路径
    pub question_type_id: i32,                          // 题型类型主键
    pub question_tag_ids: Option<Json<Vec<i32>>>,       // 题型标签主键
    pub question_dimension_ids: Option<Json<Vec<i32>>>, // 核心素养
    pub relation_type: i16,                             // 题目类型
    pub level_id: i32,                                  // 分层体系
    pub scene_ids: Option<Json<Vec<i32>>>,              // 适用场景
    pub mistake_tip_ids: Option<Json<Vec<i32>>>,        // 常见错误
    pub author_id: i64,                                 // 作者, 内部逻辑生成
    pub author_name: String,                            // 作者昵称
    pub source: String,
    pub original_name: String,

    pub title: String,                 // 标题
    pub content_plain: Option<String>, // 去除公式等特殊字符的标题, 为了搜索用, 内部逻辑生成
    pub comment: Option<String>,       // 标题补充说明

    // 使用 rust_decimal 处理 0.5 精度问题
    pub difficulty_level: Decimal, // 题目难易程度

    pub images: Option<Json<Vec<String>>>, // 题目图片列表

    pub options: Option<Json<Vec<QuestionOption>>>, // 选项内容
    pub options_layout: Option<i16>,                // 使用 i16 对应数据库 SMALLINT

    // 题目详情信息列表不返回, 需要再返回

    // 审核相关
    pub status: i16,     // 审核状态
    pub approve_id: i64, // 审核人
    pub approve_name: String,
    pub reject_reason: Option<String>, // 拒绝原因
    pub approve_at: String,            // 审核时间

    pub steps: Option<Json<Vec<Step>>>, // 解题步骤需要返回

    // 创建更新时间
    pub created_at: String,
    pub updated_at: String,
}

// 其它额外信息, 后续非列表字段再这里补充
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionExtraInfoResp {
    pub role_desc: Option<String>,                   // 题目角色
    pub check_method: Option<String>,                // 判题方法
    pub main_checkpoint: Option<String>,             // 主卡点
    pub diagnosis_set: Option<Json<Vec<String>>>,    // 诊断卡点集
    pub diagnosis_tab: Option<Json<Vec<Diagnosis>>>, // 诊断表
    pub answer: Option<String>,
    pub knowledge: Option<String>,
    pub analysis: Option<Json<Content>>,
    pub process: Option<Json<Content>>,
    pub remark: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionInfoResp {
    pub base_info: QuestionBaseResp,
    pub extra_info: QuestionExtraInfoResp,
}

// 列表查询不要查询所有字段, 赋值了一次 None, 后续如果需要可以把 extra_info 调整为 Option 类型
// (row: Question, author_name: String, approve_name: String)
impl From<(Question, String, String)> for QuestionInfoResp {
    fn from(raw: (Question, String, String)) -> Self {
        Self {
            base_info: QuestionBaseResp {
                id: raw.0.id,
                qid: raw.0.qid,
                code: raw.0.code,
                duration: raw.0.duration,
                edition: raw.0.edition,
                question_cate_id: raw.0.question_cate_id,
                chapter_id: raw.0.chapter_id,
                chapter_path: raw.0.chapter_path,
                knowledge_id: raw.0.knowledge_id,
                knowledge_path: raw.0.knowledge_path,
                question_type_id: raw.0.question_type_id,
                question_tag_ids: raw.0.question_tag_ids,
                question_dimension_ids: raw.0.question_dimension_ids,
                relation_type: raw.0.relation_type,
                level_id: raw.0.level_id,
                scene_ids: raw.0.scene_ids,
                mistake_tip_ids: raw.0.mistake_tip_ids,
                author_id: raw.0.author_id,
                author_name: raw.1,
                source: raw.0.source,
                original_name: raw.0.original_name,
                title: raw.0.title,
                content_plain: Some(raw.0.content_plain),
                comment: raw.0.comment,
                difficulty_level: raw.0.difficulty_level,
                images: raw.0.images,
                options: raw.0.options,
                options_layout: raw.0.options_layout,
                status: raw.0.status,
                approve_id: raw.0.approve_id,
                approve_name: raw.2,
                reject_reason: raw.0.reject_reason,
                approve_at: to_local_datetime(raw.0.approve_at),
                steps: raw.0.steps,
                created_at: to_local_datetime(Some(raw.0.created_at)),
                updated_at: to_local_datetime(Some(raw.0.updated_at)),
            },
            extra_info: QuestionExtraInfoResp {
                role_desc: raw.0.role_desc,
                check_method: raw.0.check_method,
                main_checkpoint: raw.0.main_checkpoint,
                diagnosis_set: raw.0.diagnosis_set,
                diagnosis_tab: raw.0.diagnosis_tab,
                answer: raw.0.answer,
                knowledge: raw.0.knowledge,
                analysis: raw.0.analysis,
                process: raw.0.process,
                remark: raw.0.remark,
            },
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionListResp {
    pub list: Vec<QuestionBaseResp>,
    pub page_no: i32,
    pub page_size: i32,
    pub total: i64,
}

#[derive(Serialize)]
pub struct CountQuestionResp {
    pub status: i16,
    pub count: i64,
}

impl From<CountQuestion> for CountQuestionResp {
    fn from(raw: CountQuestion) -> Self {
        Self {
            status: raw.status,
            count: raw.count,
        }
    }
}
