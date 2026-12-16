-- 说明： IDE 格式化如果混乱, 可以关闭格式化, 用其它工具格式化
--
-- 1. 创建教材层级表
create table if not exists textbook
(
    id         SERIAL primary key,
    path_type  VARCHAR(30)  not null default 'common',             -- 路径类型 common 公共节点 knowledge 考点选题 chapter 章节选题
    parent_id  INTEGER references textbook (id) on delete cascade, -- 父级标识, 查询时需要指定 path_depth 控制深度
    label      VARCHAR(255) not null,                              -- 名称对应学段科目等
    key        VARCHAR(120) not null,                              -- 名称标识
    path_depth INTEGER,                                            -- 层级深度
    path       VARCHAR(500) not null default '',                   -- 菜单路径, 记录从根节点到当前节点的父路径, 用 / 分割
    sort_order INTEGER               default 0,                    -- 排序
    created_at TIMESTAMPTZ           default current_timestamp
);

-- 唯一索引：父级目录下的名称是唯一的, 跨层级不限制
create unique index if not exists uni_idx_parent_label on textbook (parent_id, label);
-- 普通索引：深度查询优化
create index if not exists idx_textbook_depth on textbook (path_depth);

-- 1.1. 章节小节和知识点关联-只能是一对一绑定
create table if not exists chapter_knowledge
(
    id           SERIAL primary key,                                   -- 自增主键
    chapter_id   INTEGER not null,                                     -- 教材章节id
    knowledge_id INTEGER not null,                                     -- 知识点分类id
    created_at   TIMESTAMPTZ default current_timestamp,                -- 自动写入创建时间
    constraint uq_chapter_knowledge unique (chapter_id, knowledge_id), -- 约束：chapter_id + knowledge_id 必须唯一
    constraint uq_knowledge_chapter unique (knowledge_id, chapter_id)  -- 约束：knowledge_id + chapter_id  必须唯一
);

-- 1.2. 题型列表存储
create table if not exists question_cate
(
    id         SERIAL primary key,
    related_id INTEGER      not null, -- 关联标识
    label      VARCHAR(255) not null, -- 题型名称
    key        VARCHAR(120) not null, -- 题型标识
    sort_order INTEGER     default 0, -- 排序
    created_at TIMESTAMPTZ default current_timestamp
);

-- 关联标识创建普通索引
create index if not exists idx_related_id on question_cate (related_id);

-- 1.3. 题型相关的字典
create table if not exists textbook_dict
(
    id          SERIAL primary key,
    textbook_id INTEGER references textbook (id) on delete cascade, -- 菜单标识
    type_code   VARCHAR(50)  not null,                              -- 如: 'question_type', 'question_tag'
    item_value  VARCHAR(100) not null,                              -- 如: '选择题'
    sort_order  INT         default 0,                              -- 排序
    is_select   BOOLEAN     default false,                          -- 新增字段：是否选中，默认设为 false
    created_at  TIMESTAMPTZ default current_timestamp,
    unique (textbook_id, type_code, item_value)                     -- 确保同一类型下 value 唯一
);

-- 2. 题目表
create table if not exists question
(
    id                     BIGSERIAL primary key,

    -- 题目元数据
    qid                    VARCHAR(200) not null default '',                                            -- 题目标识
    code                   VARCHAR(200) not null default '',                                            -- 题目码
    role_desc              VARCHAR(500) not null default '',                                            -- 题目角色
    duration               SMALLINT     not null default 0,                                             -- 耗时
    edition                VARCHAR(200) not null default '',                                            -- 版本
    check_method           VARCHAR(500) not null default '',                                            -- 判题方法

    -- 基础关联
    chapter_id             INTEGER      not null default 0,                                             -- 直连章节叶子节点 ID 精确匹配某一节的题目
    chapter_path           VARCHAR(500) not null default '',                                            -- 章节完整路径（如 1/5/23/108/）
    knowledge_id           INTEGER      not null default 0,                                             -- 直连知识点叶子节点 ID                                               -- 知识点分类id
    knowledge_path         VARCHAR(500) not null default '',                                            -- 知识点完整路径（如 1/9/44/302/）
    question_cate_id       INTEGER      not null,                                                       -- 题型标识
    question_type_id       INTEGER      not null,                                                       -- 题目类型ID (1:单选, 2:多选, 3:填空, 4:解答等)
    question_tag_ids       JSONB,                                                                       -- 题目标签IDs
    question_dimension_ids JSONB                 default '[]'::jsonb,                                   -- 核心素养IDs
    level_id               INTEGER      not null default 0,                                             -- 分层体系
    scene_ids              JSONB        not null default '[]'::jsonb,                                   -- 适用场景
    mistake_tip_ids        JSONB        not null default '[]'::jsonb,                                   -- 常见错误
    main_checkpoint        VARCHAR(200) not null default '',                                            -- 主卡点
    diagnosis_set          JSONB        not null default '[]'::jsonb,                                   -- 诊断卡点集
    relation_type          SMALLINT     not null default 3,                                             -- 题目类型 1 变式题 2 课本原题 3 母题
    author_id              BIGINT       not null,                                                       -- 创作者标识
    source                 VARCHAR(500) not null default '',                                            -- 题目来源
    original_name          VARCHAR(500) not null default '',                                            -- 原创者昵称

    -- 核心内容
    title                  TEXT         not null,                                                       -- 标题 (支持 LaTeX 字符串)
    content_plain          TEXT,                                                                        -- 增加纯文本搜索字段
    comment                TEXT,                                                                        -- 补充说明

    difficulty_level       DECIMAL(2, 1) check ( difficulty_level >= 1.0 and difficulty_level <= 5.0 ), -- 难易度

    -- 资源与附件
    images                 JSONB                 default '[]'::jsonb,                                   -- 图片地址列表 ["url1", "url2"]

    -- 选项：仅选择题使用，存储为 [{ "label": "A", "content": "..." }]
    options                JSONB                 default '[]'::jsonb,
    options_layout         SMALLINT              default 3,                                             -- 布局方案: 1: 1列 2: 2列 3: 4列

    -- 答案与解析
    answer                 TEXT,                                                                        -- 参考答案
    knowledge              TEXT,                                                                        -- 知识点标签
    analysis               JSONB                 default '{}'::jsonb,                                   -- 解题分析
    process                JSONB                 default '{}'::jsonb,                                   -- 解题过程 (详细步骤)
    steps                  JSONB                 default '[]'::jsonb,                                   -- 解题步骤
    diagnosis_tab          JSONB                 default '[]'::jsonb,                                   -- 诊断表
    remark                 TEXT,                                                                        -- 其它备注, 不展示记录一些信息
    remark_ext             TEXT,                                                                        -- 备注

    status                 SMALLINT     not null default 0,                                             -- 0 草稿 1 审核中 2 审核通过 3 拒绝
    approve_id             BIGINT                default 0,                                             -- 审核人
    reject_reason          TEXT,                                                                        -- 审核拒绝后的反馈意见
    approve_at             TIMESTAMPTZ,                                                                 -- 审核时间

    -- 审计字段
    created_at             TIMESTAMPTZ           default current_timestamp,
    updated_at             TIMESTAMPTZ           default current_timestamp
);
create index if not exists idx_question_chapter_cate_type on question (chapter_path, question_cate_id, question_type_id);
create index if not exists idx_question_knowledge_cate_type on question (knowledge_path, question_cate_id, question_type_id);
create index if not exists idx_question_chapter_cate_status on question (chapter_path, question_cate_id, status);
create index if not exists idx_question_knowledge_cate_status on question (knowledge_path, question_cate_id, status);
create index if not exists idx_author_chapter_status on question (author_id, chapter_path, status);
create index if not exists idx_author_knowledge_status on question (author_id, knowledge_path, status);

-- 2.1. 题目关联关系
create table if not exists question_relation
(
    id            BIGSERIAL primary key,
    question_type SMALLINT not null default 1, -- 题目类型 1 变式题, 2 课本原题
    question_id   BIGINT   not null,           -- 父题主键
    child_id      BIGINT   not null,           -- 变式题主键
    created_at    TIMESTAMPTZ       default current_timestamp,
    unique (question_id, child_id)
);

-- 3. 任务管理
create table if not exists task
(
    id               BIGSERIAL primary key,
    question_cate_id BIGINT       not null,            -- 题型标识
    chapter_id       INTEGER      not null default 0,  -- 直连章节叶子节点 ID 精确匹配某一节的题目
    chapter_path     VARCHAR(500) not null default '', -- 章节完整路径（如 1/5/23/108/）
    knowledge_id     INTEGER      not null default 0,  -- 直连知识点叶子节点 ID                                               -- 知识点分类id
    knowledge_path   VARCHAR(500) not null default '', -- 知识点完整路径（如 1/9/44/302/）
    task_type        SMALLINT     not null,            -- 任务类型 1 题目上传
    name             VARCHAR(128) not null,            -- 文件名称
    author_id        BIGINT       not null,            -- 创作者标识
    url              VARCHAR(128) not null,            -- 文件路径
    email            VARCHAR(128) not null,            -- 接收任务结果的邮箱
    status           SMALLINT     not null,            -- 任务处理状态 1 待处理 2 处理中 3 处理成功 10 处理失败
    result           TEXT         null,                -- 处理结果, 成功时记录处理数量, 失败时记录错误信息, 可能不全
    created_at       TIMESTAMPTZ           default current_timestamp,
    updated_at       TIMESTAMPTZ           default current_timestamp
);
create index if not exists idx_cate_chapter_task on task (author_id, chapter_path, question_cate_id, task_type);
create index if not exists idx_cate_knowledge_task on task (author_id, knowledge_path, question_cate_id, task_type);

-- 4. 试卷主表
create table paper
(
    id              BIGSERIAL primary key,
    textbook_path   VARCHAR(500) not null default '',          -- 完整父路径
    paper_type      SMALLINT     not null default 1,           -- 试卷类型 1 精选试卷 2 手动组卷
    file_type       SMALLINT     not null default 0,           -- 文件类型 0 无意义 1 PDF 文件 2 Word 文件 3 图片 4 Markdown 文档
    file_list       JSONB        not null default '[]'::jsonb, -- 文件地址信息
    province_id     INTEGER      not null default 0,           -- 省标识
    city_id         INTEGER      not null default 0,           -- 城市标识
    school_name     VARCHAR(500) not null default '',          -- 学校名称
    exam_type       SMALLINT     not null default 0,           -- 考试类型 1 单元测试 2 期中考试 3 期末考试 4 中考模拟 5 月考 6 专题卷
    year            VARCHAR(10)  not null default '',          -- 年份
    title           VARCHAR(500) not null default '',          -- 试卷标题
    score           INTEGER      not null default 0,           -- 总分
    duration        SMALLINT     not null default 0,           -- 时长, 秒
    level_type      SMALLINT     not null default 1,           -- 试卷类型 1 普通 2 精品
    difficulty_type SMALLINT     not null default 1,           -- 难度类型 1 容易 2 适中 3 困难
    source          VARCHAR(500) not null default '',          -- 来源, 需要记录试卷来源
    remark          TEXT,                                      -- 试卷备注
    author_id       BIGINT       not null default 0,           -- 上传者
    count           INTEGER      not null default 0,           -- 小题数量
    status          SMALLINT     not null default 0,           -- 0 草稿 1 审核中 2 审核通过 3 拒绝
    approve_id      BIGINT       not null default 0,           -- 审核人
    reject_reason   TEXT,                                      -- 审核拒绝后的反馈意见
    approve_at      TIMESTAMPTZ           default null,        -- 审核时间

    -- 审计字段
    created_at      TIMESTAMPTZ           default current_timestamp,
    updated_at      TIMESTAMPTZ           default current_timestamp
);
create index idx_paper_path_related on paper (textbook_path);
create index idx_author_paper_path_related on paper (author_id, textbook_path);

-- 5. 第三方身份认证表（存储所有OAuth登录源）
create table user_identity
(
    id                BIGSERIAL primary key,
    user_id           BIGINT       not null,

    -- 三方平台标识
    provider          SMALLINT     not null,            -- 1 github, 2 qq
    provider_user_id  VARCHAR(100) not null,            -- 第三方平台返回的 OpenID / UserID

    -- 第三方返回的公开信息
    provider_username VARCHAR(100),                     -- 三方平台昵称
    provider_email    VARCHAR(255),                     -- 三方平台邮箱

    -- 登录
    last_login_time   TIMESTAMPTZ,                      -- 最后一次登录时间
    login_count       BIGINT                default 0,

    role              SMALLINT     not null,            -- 用户角色 1 普通 2 学生 3 教师
    status            SMALLINT     not null,            -- 用户状态 1 正常 2 暂停 20 封禁

    remark            TEXT         not null default '', -- 备注

    created_at        TIMESTAMPTZ           default current_timestamp,
    updated_at        TIMESTAMPTZ           default current_timestamp,

    -- 唯一约束：同一平台下的同一个用户ID只能绑定一次
    constraint unique_provider_user unique (provider, provider_user_id)
);
create index idx_user_id on user_identity (user_id);

-- 5.1 用户登录状态, 目前用户比较少, 登录 session 直接记录在数据库中
create table user_session
(
    id         BIGSERIAL primary key,
    user_id    BIGINT       not null,
    source     SMALLINT     not null default 1,  -- 用户来源 1 普通三方用户 2 学生账户
    token      VARCHAR(100) not null,            -- 登录 token
    expired_at TIMESTAMPTZ,                      -- 过期时间止, 过期后定时任务直接删除该条数据
    renew_cnt  SMALLINT              default 0,  -- 续期次数
    client_ip  VARCHAR(100) not null default '', -- 客户端ip
    user_agent VARCHAR(500) not null default '', -- 用户请求头信息
    created_at TIMESTAMPTZ           default current_timestamp,
    updated_at TIMESTAMPTZ           default current_timestamp
);
create index idx_token on user_session (token);

-- 6. 班级
create table class
(
    id         BIGSERIAL primary key,
    year       VARCHAR(10)  not null,            -- 年份
    grade      VARCHAR(50)  not null default '', -- 年级
    semester   VARCHAR(20)  not null default '', -- 学期
    label      VARCHAR(500) not null,            -- 班级名称
    sort_order SMALLINT     not null default 0,  -- 排序
    email      VARCHAR(128) not null default '', -- 接收结果的邮箱
    author_id  BIGINT       not null,            -- 作者
    remark     TEXT                  default '', -- 备注
    created_at TIMESTAMPTZ           default current_timestamp,
    updated_at TIMESTAMPTZ           default current_timestamp
);
create index idx_author_year on class (author_id, year);

-- 6.1 班级学生账户
create table class_student
(
    id              BIGSERIAL primary key,
    class_id        BIGINT       not null,            -- 班级标识
    user_id         BIGINT       not null,            -- 学生账户标识
    account         VARCHAR(128) not null,            -- 账户名称
    password        VARCHAR(128) not null,            -- 密码
    status          SMALLINT     not null default 1,  -- 账户状态, 1 正常 2 暂停 3 停用
    remark          VARCHAR(250) not null default '', -- 备注说明
    -- 登录
    last_login_time TIMESTAMPTZ,                      -- 最后一次登录时间
    login_count     BIGINT                default 0,

    created_at      TIMESTAMPTZ           default current_timestamp,
    updated_at      TIMESTAMPTZ           default current_timestamp,

    -- 账户名称唯一
    constraint unique_account unique (account)
);
create index idx_class_id on class_student (class_id);
create index idx_user_id on class_student (user_id);
create index idx_account on class_student (account);

-- 7 班级作业
create table homework
(
    id          BIGSERIAL primary key,
    batch_no    INTEGER        not null,                           -- 批次号
    homework_id BIGINT         not null,                           -- 作业标识, 一次多个班级
    paper_id    BIGINT         not null,                           -- 试卷标识
    class_id    BIGINT         not null,                           -- 班级标识
    author_id   BIGINT         not null,                           -- 作者标识
    title       CHARACTER(500) not null default '',                -- 作业名称
    deadline    TIMESTAMPTZ    not null default current_timestamp, -- 作业截止时间
    remark      TEXT           not null default '',                -- 备注

    -- 审计字段
    created_at  TIMESTAMPTZ             default current_timestamp,
    updated_at  TIMESTAMPTZ             default current_timestamp
);
create index idx_paper_batch_no on homework (paper_id, batch_no);
create index idx_paper_author_id on homework (paper_id, author_id);

-- 7.1 班级作业学生列表
create table homework_student
(
    id          BIGSERIAL primary key,
    homework_id BIGINT not null, -- 班级作业主表标识
    student_id  BIGINT not null, -- 学生账户标识

    -- 审计字段
    created_at  TIMESTAMPTZ default current_timestamp,
    updated_at  TIMESTAMPTZ default current_timestamp
);
create index idx_homework_id on homework_student (homework_id);
create index idx_homework_student_created on homework_student (student_id, created_at);

-- 7.2 学生做题记录表
create table test_attempt
(
    id             BIGSERIAL primary key,
    student_id     BIGINT   not null,                           -- 学生 ID
    homework_id    BIGINT   not null,                           -- 作业标识
    class_id       BIGINT   not null,                           -- 班级标识
    paper_id       BIGINT   not null,                           -- 试卷 ID
    attempt_number SMALLINT not null default 1,                 -- 刷题轮次/批次 第1次刷 第2次刷...
    method         SMALLINT not null default 1,                 -- 训练方法 1 练习模式 2 考试模式
    status         SMALLINT not null default 1,                 -- 状态：1 进行中 2 已交卷
    score          NUMERIC(5, 1)     default 0.0,               -- 最终总得分 交卷前为0
    created_at     TIMESTAMPTZ       default current_timestamp, -- 开始时间
    updated_at     TIMESTAMPTZ       default current_timestamp, -- 进度更新时间, 减去开始时间为耗时
    completed_at   TIMESTAMPTZ,                                 -- 交卷时间

    constraint unique_homework_student_attempt unique (homework_id, student_id, attempt_number)
);
create index idx_homework_student_statue on test_attempt (homework_id, student_id, status);

-- 7.3 学生做题明细记录表
create table test_answer
(
    id          BIGSERIAL primary key,
    attempt_id  BIGINT   not null,            -- 做题记录标识
    question_id BIGINT   not null,            -- 原始题目 ID
    answer      TEXT     not null default '', -- 用户的最终选择/填写内容
    result      SMALLINT not null default 0,  -- 是否正确 0 未作答 1 正确 2 错误
    note        TEXT     not null default '', -- 笔记
    remark      TEXT     not null default '', -- 备注
    created_at  TIMESTAMPTZ       default current_timestamp,
    updated_at  TIMESTAMPTZ       default current_timestamp,

    -- 保证在同一次刷题/考试中 一道题有且仅有一行记录
    constraint unique_attempt_question unique (attempt_id, question_id)
);

-- 8 统计面板, 均为统计上一天
create table stat
(
    date                DATE primary key,                   -- 统计该日期的数据, 部分是昨日概念, 部分是最近概念
    latest_question_ids JSONB not null default '[]'::jsonb, -- 最新题目标识, 最近概念
    top_question_ids    JSONB not null default '[]'::jsonb, -- 热门题目标识
    top_textbook_info   JSONB not null default '[]'::jsonb, -- 热门教材
    top_teacher_info    JSONB not null default '[]'::jsonb, -- 热门教师, 包括普通用户
    top_student_info    JSONB not null default '[]'::jsonb, -- 热门学生
    count_info          JSONB not null default '{}'::jsonb  -- 汇总统计
);

--9 个性化
create table custom
(
    id          BIGSERIAL primary key,
    author_id   BIGINT   not null default 0,           -- 作者标识
    custom_type SMALLINT not null,                     -- 个性化类型 1 教材菜单
    textbook    JSONB    not null default '{}'::jsonb, -- 教材层级菜单默认值
    created_at  TIMESTAMPTZ       default current_timestamp,
    updated_at  TIMESTAMPTZ       default current_timestamp
);
create index idx_author on custom (author_id);

-- 10 城市表
create table city
(
    id             INTEGER primary key,  -- 行政区划代码，如 '11' 或 '1101'
    parent_id      INTEGER default null, -- 父级ID（省级为 NULL，市级指向所属省 ID）
    name           VARCHAR(64) not null, -- 省/市名称
    pinyin_initial CHAR(1)     not null, -- 汉语拼音首字母（小写）
    level          SMALLINT    not null  -- 层级：1-省/直辖市/自治区/特别行政区，2-城市
);
create index idx_city_parent_id on city (parent_id);
create index idx_city_level_initial on city (level, pinyin_initial);

-- 11. 投诉
create table report
(
    id            BIGSERIAL primary key,
    report_type   SMALLINT     not null,                     -- 投诉类型 1 题目 2 试卷
    report_id     BIGINT       not null,                     -- 原始对象 ID
    code          VARCHAR(200) not null default '',          -- 投诉内容标志
    label         VARCHAR(500) not null default '',          -- 投诉内容标签
    description   VARCHAR(500) not null default '',          -- 投诉内容解释
    content       TEXT         not null default '',          -- 投诉内容描述
    source_url    VARCHAR(500) not null default '',          -- 投诉内容原始链接
    file_list     JSONB        not null default '[]'::jsonb, -- 文件地址信息
    status        SMALLINT     not null default 0,           -- 0 草稿 1 审核中 2 审核通过 3 拒绝
    approve_id    BIGINT       not null default 0,           -- 审核人
    reject_reason TEXT         not null default '',          -- 审核拒绝后的反馈意见
    approve_at    TIMESTAMPTZ           default null,        -- 审核时间
    remark        TEXT         not null default '',          -- 备注

    -- 审计字段
    created_at    TIMESTAMPTZ           default current_timestamp,
    updated_at    TIMESTAMPTZ           default current_timestamp
);
