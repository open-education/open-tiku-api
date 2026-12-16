// 投诉类型
pub enum ReportType {
    Question = 1, // 题目
    Paper = 2,    // 试卷
}

impl ReportType {
    pub fn from_i16(code: i16) -> Option<Self> {
        match code {
            1 => Some(Self::Question),
            2 => Some(Self::Paper),
            _ => None,
        }
    }
}

// 审核状态枚举
#[derive(PartialEq, Eq)]
pub enum ReportStatus {
    Pending = 1,   // 1: 待审核
    Published = 2, // 2: 已发布
    Rejected = 3,  // 3: 被拒绝
}

impl ReportStatus {
    pub fn from_i16(code: i16) -> Option<Self> {
        match code {
            1 => Some(ReportStatus::Pending),
            2 => Some(ReportStatus::Published),
            3 => Some(ReportStatus::Rejected),
            _ => None,
        }
    }
}
