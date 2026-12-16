use crate::model::question::Diagnosis;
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

impl From<RawDiagnosis> for Diagnosis {
    fn from(raw: RawDiagnosis) -> Self {
        Self {
            check: raw.check,
            step: raw.step,
            code: raw.code,
            name: raw.name,
            hint: raw.hint,
        }
    }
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
        if line.trim_start().starts_with("## 母题") {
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

// 母题+变式
// 返回 标题->原始整体内容 的列表, 仅仅是根据标题分组, 原始内容全部保留
fn get_parent_and_children(block: &str) -> Vec<(String, String)> {
    let mut res = Vec::new();
    let mut buf = String::new();
    let mut current_title = String::new();
    let mut started = false;

    for line in block.lines() {
        let trimmed = line.trim_start();

        // 遇到三级标题 "### "（注意带空格，不会误匹配四级标题 "#### "）
        if let Some(title) = trimmed.strip_prefix("### ") {
            // 如果之前已经开始收集了上一个三级标题块，先保存
            if started && !current_title.is_empty() {
                res.push((current_title, buf.trim().to_string()));
                buf.clear();
            }
            current_title = title.trim().to_string();
            started = true;
            continue; // 不把 "### 标题" 重复放进内容 buf 中（如需保留可删去此行）
        }

        // 只有遇到第一个 "### " 之后才开始收集内容，天然跳过开头的 "## 母题一..."
        if started {
            buf.push_str(line);
            buf.push('\n');
        }
    }

    // 收尾最后一个分组
    if started && !current_title.is_empty() {
        res.push((current_title, buf.trim().to_string()));
    }

    res
}

// 按照 四级标题 将变式题拆分
fn get_children(children: &str) -> Vec<String> {
    let mut res: Vec<String> = Vec::new();
    let mut current_block = String::new();
    let mut started = false;

    for line in children.lines() {
        let trimmed = line.trim_start();

        // 遇到四级标题 "#### "（包含空格，防止误匹配五级标题 "##### "）
        if trimmed.starts_with("#### ") {
            // 如果之前已经开始收集了上一道题，先存入结果并清空缓冲区
            if started && !current_block.trim().is_empty() {
                res.push(current_block.trim().to_owned());
                current_block.clear();
            }
            started = true;
        }

        // 只有遇到第一个 "#### " 后才开始收集，自动过滤前面可能存在的杂项或空行
        if started {
            // 保留题目内部的空行结构（如段落、表格前的空行），避免 Markdown 渲染失效
            current_block.push_str(line);
            current_block.push('\n');
        }
    }

    // 收尾最后一道题
    if started && !current_block.trim().is_empty() {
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
                        "题目ID" => {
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
                        "认知卡点诊断" => {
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
                    // 诊断表不再该处处理
                    Section::DiagnosisTab => {}
                    // 未被处理的部分需要警告提示检查是否需要处理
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
    use crate::app::log::init_test_logger;
    use crate::util::markdown::{RawQuestion, get_questions};
    use std::fs;

    fn print_question_detail(q: &RawQuestion, tag: &str) {
        println!("\n=== [{}] 分层体系：{} ===", tag, q.level);
        println!("题目ID: {}", q.id);
        println!("题型码: {}", q.code);
        println!("题角色: {}", q.role);
        println!("教材版本: {}", q.edition);
        println!("题目类型: {:?}", q.question_type);
        println!("难度: {:?}", q.difficulty_level);
        println!("预估用时: {:?}", q.duration);
        println!("知识点: {:?}", q.knowledge);
        println!("核心素养: {:?}", q.dimensions);
        println!("适用场景: {:?}", q.scenes);
        println!("常见错误: {:?}", q.mistake_tips);
        println!("主卡点: {:?}", q.main_checkpoint);
        println!("诊断卡点集: {:?}", q.diagnosis_set);
        println!("题目: {}", q.title);
        println!("选项: {:?}", q.choices);
        println!("参考答案: {}", q.answer);
        println!("认知卡点诊断: {:?}", q.diagnosis_tab);
        println!("解题分析: {}", q.analysis);
        println!("作答参考: {}", q.detail);
    }

    #[test]
    fn test_parse() {
        init_test_logger();

        // 从文件读取md内容, 本地文件可从该处下载 md 模板文件 http://tiku.test/ops/my/question/upload
        let content = fs::read_to_string("/home/zhangguangxun/Desktop/有理数母子题集.md").unwrap();
        let all_questions = get_questions(&content);

        for (p_idx, parent) in all_questions.unwrap().iter().enumerate() {
            println!("\n==========================================");
            println!(
                "【第 {} 组母题】共包含 {} 道变式子题",
                p_idx + 1,
                parent.children.len()
            );

            // 1. 打印母题
            print_question_detail(&parent.parent, "母题");

            // 2. 循环打印所有变式子题
            for (c_idx, child) in parent.children.iter().enumerate() {
                print_question_detail(child, &format!("变式子题 #{}", c_idx + 1));
            }
        }
    }
}
