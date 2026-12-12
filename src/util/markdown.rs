use crate::constant::meta::{MARKDOWN_BASE_TITLE_TAG, MARKDOWN_PREFIX_TITLE_LIST};
use crate::util::error::AppError;
use pulldown_cmark::utils::TextMergeStream;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use regex::Regex;
use tracing::{debug, error, warn};

// 从 markdown 文档中解析出题目结构和内容
// 1. 目前表格处理只能处理固定的表格, 存在其余表格时无法正确解析, 需后续完善
// 2. 图片不支持, 因为文档本身无法提供图片

// 原始题目内容
// 诊断表
#[derive(Debug)]
pub struct RawDiagnosis {
    pub check: String, // 错步自查
    pub step: String,  // 解析步骤
    pub code: String,  // 认知卡点
    pub name: String,  // 认知卡点名称
    pub hint: String,  // 卡点提示
}

#[derive(Debug)]
pub struct RawQuestion {
    pub level: String,                    // 分层体系
    pub id: String,                       // 题目标识
    pub code: String,                     // 题目码
    pub role: String,                     // 题目角色
    pub edition: String,                  // 版本
    pub question_type: String,            // 题目类型
    pub difficulty_level: String,         // 难度
    pub duration: String,                 // 预估用时
    pub knowledge: Vec<String>,           // 知识点
    pub dimensions: Vec<String>,          // 核心素养
    pub scenes: Vec<String>,              // 适用场景
    pub mistake_tips: Vec<String>,        // 常见错误
    pub main_checkpoint: String,          // 主卡点
    pub diagnosis_set: Vec<String>,       // 诊断卡点集
    pub title: String,                    // 标题
    pub choices: Vec<(char, String)>,     // 选项内容
    pub answer: String,                   // 参考答案
    pub diagnosis_tab: Vec<RawDiagnosis>, // 诊断表
    pub analysis: String,                 // 解题分析
    pub detail: String,                   // 详解对应解题过程
}

#[derive(Debug)]
pub struct Question {
    pub parent: RawQuestion,        // 母题
    pub children: Vec<RawQuestion>, // 变式题列表
}

// 一级：分母题
// 按母题分块, 区块内的变式题均为母题的变式题
fn get_parents(text: &str) -> Vec<String> {
    let mut parents = Vec::new();
    let mut buf = String::new();
    let mut started = false;
    for line in text.lines() {
        if line.trim_start().starts_with(MARKDOWN_BASE_TITLE_TAG) {
            // 遇到第二个母题将上一个母题记录并清空 buf 继续保存其它题目
            if started && !buf.trim().is_empty() {
                parents.push(buf.trim().to_string());
                buf.clear();
            }
            started = true;
        }
        if started {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    if !buf.trim().is_empty() {
        parents.push(buf.trim().to_string());
    }
    parents
}

// 二级：分所有H4 H5标题（母题+变式）
// 返回 标题->原始整体内容 的列表, 仅仅是根据标题分组, 原始内容全部保留
fn get_parent_and_children(block: &str) -> Vec<(String, String)> {
    let mut res: Vec<(String, String)> = Vec::new();
    let mut buf = String::new();
    let mut level = String::new();

    for line in block.lines() {
        let is_match = MARKDOWN_PREFIX_TITLE_LIST
            .iter()
            .any(|p| line.trim_start().starts_with(p));
        if is_match {
            // 第二次遇见标题行说明一个题目已完整记录到 buf, 保存后清空继续处理下一个题
            if !buf.is_empty() {
                res.push((level.clone(), buf.trim().to_owned()));
                buf.clear();
            }

            let trimmed_line = line.trim_start();
            if let Some(matched_prefix) = MARKDOWN_PREFIX_TITLE_LIST
                .iter()
                .find(|&&p| trimmed_line.starts_with(p))
            {
                level = trimmed_line[matched_prefix.len()..].trim().to_owned();
            }
        }
        // 将当前行也追加到原始内容中
        if !line.trim().is_empty() || is_match {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    if !buf.trim().is_empty() {
        res.push((level.clone(), buf.trim().to_owned()));
    }

    res
}

// 按照 --- 分隔符将变式题拆分
fn get_children(children: &str) -> Vec<String> {
    let mut res: Vec<String> = Vec::new();
    let mut current_block = String::new();

    for line in children.lines() {
        let trimmed = line.trim();

        // 基础语法 如果遇到标准的分割线
        if trimmed == "---" {
            // 如果当前题目缓冲区有内容 说明一题结束
            if !current_block.trim().is_empty() {
                res.push(current_block.trim().to_owned());
                current_block.clear();
            }
        } else {
            // 否则 继续把当前行和换行符追加到这一题的内容里
            // 过滤掉完全没用的纯空白行 保持内容紧凑
            if !line.is_empty() || !current_block.is_empty() {
                current_block.push_str(line);
                current_block.push('\n');
            }
        }
    }

    // 收尾工作 最后一道题后面通常没有 ---
    if !current_block.trim().is_empty() {
        res.push(current_block.trim().to_owned());
    }

    res
}

// 记录每个标签节点
#[derive(PartialEq, Debug)]
enum Section {
    None,
    Id,                // 题目标识
    Code,              // 题型码
    Role,              // 角色
    Edition,           // 教材版本
    QuestionType,      // 题目类型
    DifficultyLevel,   // 难度
    Duration,          // 预估用时
    Knowledge,         // 知识点
    QuestionDimension, // 核心素养
    Scenes,            // 适用场景
    MistakeTips,       // 常见错误
    MainCheckpoint,    // 主卡点
    DiagnosisSet,      // 诊断卡点集
    Title,             // 题干
    Choices,           // 选项
    DiagnosisTab,      // 诊断表
    Answer,            // 参考答案
    Analysis,          // 解题分析
    Detail,            // 解题过程
}

// 主Markdown->结构化题的解析
// 原始 Markdown（以及 CommonMark、GFM 等主流实现）的核心规则
// 行末两个空格 + 换行符 → 产生 <br> 换行（软换行）
// 单纯的换行符 → 被当作普通空格处理，不会产生新行（即相邻两行会合并成一行）
fn parse_question(level: String, markdown: &str) -> Result<RawQuestion, AppError> {
    let mut options = Options::empty();
    // 仅开启表格，保持公式作为普通 Text 输出
    options.insert(Options::ENABLE_TABLES);
    let parser = Parser::new_ext(markdown, options);
    let events = TextMergeStream::new(parser);

    // 记录标签事件
    let mut state = Section::None;

    // 保存关注的内容
    let mut id: String = String::new();
    let mut code: String = String::new();
    let mut role: String = String::new();
    let mut edition: String = String::new();
    let mut question_type: String = String::new();
    let mut difficulty_level: String = String::new();
    let mut duration: String = String::new();
    let mut knowledge: Vec<String> = Vec::new();
    let mut dimensions: Vec<String> = Vec::new();
    let mut scenes: Vec<String> = Vec::new();
    let mut mistake_tips: Vec<String> = Vec::new();
    let mut main_checkpoint: String = String::new();
    let mut diagnosis_set: Vec<String> = Vec::new();
    let mut title: String = String::new();
    let mut choice: String = String::new();
    let mut answer: String = String::new();
    let mut detail: String = String::new();
    let mut analysis: String = String::new();

    // 是否是加粗的文本
    let mut in_strong = false;

    let mut in_table_head = false;
    let mut in_table_cell = false;
    let mut current_row: Vec<String> = Vec::new();
    let mut current_cell = String::new();
    let mut diagnosis_tab: Vec<RawDiagnosis> = Vec::new();

    for event in events {
        match event {
            Event::Start(Tag::Strong) => {
                in_strong = true;
            }
            Event::End(TagEnd::Strong) => {
                in_strong = false;
            }
            Event::Start(Tag::TableHead) => {
                in_table_head = true;
            }
            Event::End(TagEnd::TableHead) => {
                in_table_head = false;
            }
            Event::Start(Tag::TableRow) => {
                current_row.clear();
            }
            Event::End(TagEnd::TableRow) => {
                // 目前只关注诊断表
                if current_row.len() >= 5 && state == Section::DiagnosisTab {
                    diagnosis_tab.push(RawDiagnosis {
                        check: current_row[0].clone(),
                        step: current_row[1].clone(),
                        code: current_row[2].clone(),
                        name: current_row[3].clone(),
                        hint: current_row[4].clone(),
                    });
                }
            }
            Event::Start(Tag::TableCell) if !in_table_head => {
                in_table_cell = true;
                current_cell.clear();
            }
            Event::End(TagEnd::TableCell) if !in_table_head => {
                in_table_cell = false;
                current_row.push(current_cell.trim().to_string());
            }
            Event::Text(t) => {
                let s = t.trim();
                if s.is_empty() {
                    continue;
                }

                // 去掉前后的中英文冒号和空格
                let clean_s = s
                    .trim_start_matches(['【', ':', '：'])
                    .trim_end_matches(['】', ':', '：'])
                    .trim();
                if clean_s.is_empty() {
                    continue;
                }

                if in_table_cell {
                    current_cell.push_str(clean_s);
                    continue;
                }

                // 精准匹配 Markdown 文本加粗关键字
                if in_strong {
                    match clean_s {
                        "题目 ID" => {
                            state = Section::Id;
                            continue;
                        }
                        "题型码" => {
                            state = Section::Code;
                            continue;
                        }
                        "题角色" => {
                            state = Section::Role;
                            continue;
                        }
                        "教材版本" => {
                            state = Section::Edition;
                            continue;
                        }
                        "题目类型" => {
                            state = Section::QuestionType;
                            continue;
                        }
                        "难度" => {
                            state = Section::DifficultyLevel;
                            continue;
                        }
                        "预估用时" => {
                            state = Section::Duration;
                            continue;
                        }
                        "知识点" => {
                            state = Section::Knowledge;
                            continue;
                        }
                        "核心素养" => {
                            state = Section::QuestionDimension;
                            continue;
                        }
                        "适用场景" => {
                            state = Section::Scenes;
                            continue;
                        }
                        "常见错误" => {
                            state = Section::MistakeTips;
                            continue;
                        }
                        "主卡点" => {
                            state = Section::MainCheckpoint;
                            continue;
                        }
                        "诊断卡点集" => {
                            state = Section::DiagnosisSet;
                            continue;
                        }
                        "题目" => {
                            state = Section::Title;
                            continue;
                        }
                        "选项" => {
                            state = Section::Choices;
                            continue;
                        }
                        "五步诊断表" => {
                            state = Section::DiagnosisTab;
                            continue;
                        }
                        "答案" => {
                            state = Section::Answer;
                            continue;
                        }
                        "解题分析" => {
                            state = Section::Analysis;
                            continue;
                        }
                        "作答参考" => {
                            state = Section::Detail;
                            continue;
                        }
                        _ => {
                            warn!("Unknown event encountered clean_s: {}", clean_s);
                            state = Section::None;
                        }
                    }
                }

                match state {
                    Section::Id => id.push_str(clean_s),
                    Section::Code => code.push_str(clean_s),
                    Section::Role => role.push_str(clean_s),
                    Section::Edition => edition.push_str(clean_s),
                    Section::QuestionType => question_type.push_str(clean_s),
                    Section::DifficultyLevel => difficulty_level.push_str(clean_s),
                    Section::Duration => duration.push_str(clean_s),
                    Section::QuestionDimension
                    | Section::Knowledge
                    | Section::Scenes
                    | Section::MistakeTips
                    | Section::DiagnosisSet => {
                        let target_vec = match state {
                            Section::QuestionDimension => &mut dimensions,
                            Section::Knowledge => &mut knowledge,
                            Section::Scenes => &mut scenes,
                            Section::DiagnosisSet => &mut diagnosis_set,
                            _ => &mut mistake_tips,
                        };
                        for item in clean_s.split(['、', '，', ',']) {
                            if !item.trim().is_empty() {
                                target_vec.push(item.trim().to_owned());
                            }
                        }
                    }
                    Section::MainCheckpoint => main_checkpoint.push_str(clean_s),
                    Section::Title => title.push_str(clean_s),
                    Section::Choices => choice.push_str(clean_s),
                    Section::Answer => {
                        answer.push_str(clean_s);
                        answer.push_str("  \n");
                    }
                    Section::Analysis => {
                        analysis.push_str(clean_s);
                        analysis.push_str("  \n");
                    }
                    Section::Detail => {
                        detail.push_str(clean_s);
                        detail.push_str("  \n");
                    }
                    // 比如表格已被单独解析, 但是也属于加粗的部分
                    _ => {
                        warn!("Unknown section state: {:?}, clean_s: {}", state, clean_s);
                    }
                }
            }
            _ => {}
        }
    }

    // 解析选项, 没有选项的题目为空
    let choices = if choice.is_empty() {
        Vec::new()
    } else {
        get_choices(&choice)?
    };

    let raw = RawQuestion {
        level,
        id,
        code,
        role,
        title,
        choices,
        question_type,
        dimensions,
        knowledge,
        difficulty_level,
        scenes,
        mistake_tips,
        main_checkpoint,
        answer,
        analysis,
        diagnosis_tab,
        detail,
        edition,
        duration,
        diagnosis_set,
    };

    Ok(raw)
}

// 解析出选项列表
pub fn get_choices(text: &str) -> Result<Vec<(char, String)>, AppError> {
    if text.is_empty() {
        return Err(AppError::param_error("选项内容为空"));
    }

    // 这个正则极其简单，只负责精准寻找选项的开头（如 "A." 或 "B．"）
    let re =
        Regex::new(r"([A-D])[.．]").map_err(|_| AppError::param_error("选项匹配正则生成失败"))?;

    // 找出所有匹配项的起点和终点
    let matches: Vec<_> = re.find_iter(text).collect();
    if matches.is_empty() {
        error!("parse md choice text: {}", text);
        return Err(AppError::param_error("没有解析出有效的选项"));
    }

    let mut result: Vec<(char, String)> = Vec::new();

    for i in 0..matches.len() {
        let current_match = &matches[i];

        // 提取当前的选项字母 (A, B, C, D)
        // 因为匹配到的是 "A." 或 "A．"，第一个字符必然是字母
        let letter = current_match.as_str().chars().next().unwrap_or('A');

        // 核心逻辑：当前选项内容的起点是当前匹配的结束位置
        let start_pos = current_match.end();

        // 终点是下一个选项的起点；如果是最后一个选项，则一直到文本末尾
        let end_pos = if i + 1 < matches.len() {
            matches[i + 1].start()
        } else {
            text.len()
        };

        // 安全地进行字符串切片，并清洗两端多余的空格（包含全角空格 '　'）
        if let Some(raw_content) = text.get(start_pos..end_pos) {
            let content = raw_content
                .trim_matches(|c: char| c.is_whitespace() || c == '　')
                .to_owned();
            if !content.is_empty() {
                result.push((letter, content));
            }
        }
    }

    if result.is_empty() {
        error!("parse choices text to result: {}", text);
        return Err(AppError::param_error("拆分选项标识和内容后选项内容为空"));
    }

    // 按字母顺序排序（A, B, C, D）
    result.sort_by_key(|(letter, _)| *letter);

    Ok(result)
}

// 得到所有的问题列表
pub fn get_questions(content: &str) -> Result<Vec<Question>, AppError> {
    let blocks = get_parents(content);
    let mut all_questions = Vec::new();

    for block in blocks {
        let subs = get_parent_and_children(&block);
        // 没有母题变式题
        if subs.is_empty() {
            warn!("split parents and children subs is empty");
            continue;
        }
        // 第一项为母题
        let (parent_level, parent_md) = &subs[0];
        debug!("parent level: {}", parent_level);
        let parent_struct = parse_question(parent_level.clone(), parent_md)?;

        // 变式列表拆分
        let mut similar = Vec::new();
        for (child_level, child_md) in subs.iter().skip(1) {
            debug!("child level: {}", child_level);
            let children = get_children(child_md);
            if children.is_empty() {
                warn!("split children subs is empty");
                continue;
            }
            for child in children {
                let var = parse_question(child_level.clone(), &child)?;
                similar.push(var);
            }
        }

        all_questions.push(Question {
            parent: parent_struct,
            children: similar,
        });
    }

    Ok(all_questions)
}

// 将一段 markdown 片段尝试解析出一个题目
pub fn get_question(content: &str) -> Result<RawQuestion, AppError> {
    parse_question(String::new(), content)
}

#[cfg(test)]
mod tests {
    use crate::util::markdown::get_questions;

    #[test]
    fn test_parse() {
        let content = r#"
## 母题（选择题·S-1.1.1-B-03）

**【题目 ID】** S-1.1.1-B-03
**【题型码】** S-1.1.1.1
**【题角色】** 暴露
**【教材版本】** XJ7A
**【题目类型】** 选择题
**【难度】** 1
**【预估用时】** 2分钟
**【知识点】** 正负数的意义、相反意义的量
**【核心素养】** 抽象能力
**【适用场景】** 随堂练习、课后作业
**【常见错误】** 符号书写错误、理解偏差
**【主卡点】** KP-002 符号方向反
**【诊断卡点集】** KP-002、KP-006

**【题目】**
某食堂把节约 $10\mathrm{m}^3$ 水记作 $+10\mathrm{m}^3$ ，那么浪费 $10\mathrm{m}^3$ 水应记作（）
**【选项】**
A. -9m³ B. -11m C. $10\mathrm{m}^3$ D. -10m³

**【答案】** D

**【五步诊断表】**
| 错步自查 | 解析步骤 | 认知卡点 | 认知卡点名称 | 卡点提示 |
| :--- | :--- | :--- | :--- | :--- |
| 定方向符号 | 题目规定“节约”为正，“浪费”与“节约”意义相反，因此必须取负号“-”。 | KP-002 | 符号方向反 | 你可能把“浪费”当成和“节约”一样只写正数了。题目规定节约为正，相反的浪费必须先写负号“-”，再填数字。 |
| 核对数值写结果 | 水量数值 $10\mathrm{m}^3$ 保持不变，合起来记作 $-10\mathrm{m}^3$ ，故选D。 | KP-006 | 抄写失真 | 你可能把题干里的数字10看成了9或11。先用笔圈出题干中的数字10，核对数字一致后再选负号选项。 |
        "#;
        let all_questions = get_questions(content);

        // 输出结构
        for parent in all_questions.unwrap() {
            println!("\n=== 分层体系：{} ===", parent.parent.level);
            println!("题目 ID: {}", parent.parent.id);
            println!("题型码: {}", parent.parent.code);
            println!("题角色: {}", parent.parent.role);
            println!("教材版本: {}", parent.parent.edition);
            println!("题目类型: {:?}", parent.parent.question_type);
            println!("难度: {:?}", parent.parent.difficulty_level);
            println!("预估用时: {:?}", parent.parent.duration);
            println!("知识点: {:?}", parent.parent.knowledge);
            println!("核心素养: {:?}", parent.parent.dimensions);
            println!("适用场景: {:?}", parent.parent.scenes);
            println!("常见错误: {:?}", parent.parent.mistake_tips);
            println!("主卡点: {:?}", parent.parent.main_checkpoint);
            println!("诊断卡点集: {:?}", parent.parent.diagnosis_set);
            println!("题目: {}", parent.parent.title);
            println!("选项: {:?}", parent.parent.choices);
            println!("参考答案: {}", parent.parent.answer);
            println!("五步诊断表: {:?}", parent.parent.diagnosis_tab);
            println!("解题分析: {}", parent.parent.analysis);
            println!("详细解析: {}", parent.parent.detail);
        }
    }
}
