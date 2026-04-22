-- 创建话题表
CREATE TABLE IF NOT EXISTS topics (
    id VARCHAR(36) PRIMARY KEY,
    title VARCHAR(500) NOT NULL,
    description TEXT,
    category_id VARCHAR(36),
    tags TEXT[],
    keywords TEXT[],
    status VARCHAR(20) DEFAULT 'active',
    hotness DECIMAL(10,2) DEFAULT 0,
    sentiment_score DECIMAL(3,2) DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 创建数据源表
CREATE TABLE IF NOT EXISTS sources (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    type VARCHAR(50) NOT NULL,
    enabled BOOLEAN DEFAULT true,
    config JSONB,
    status VARCHAR(20) DEFAULT 'idle',
    last_collected_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 创建预警规则表
CREATE TABLE IF NOT EXISTS alert_rules (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(200) NOT NULL,
    user_id VARCHAR(36),
    type VARCHAR(50),
    conditions JSONB,
    channels TEXT[],
    enabled BOOLEAN DEFAULT true,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 创建预警历史表
CREATE TABLE IF NOT EXISTS alert_history (
    id VARCHAR(36) PRIMARY KEY,
    rule_id VARCHAR(36),
    user_id VARCHAR(36),
    topic_id VARCHAR(36),
    level VARCHAR(20),
    status VARCHAR(20) DEFAULT 'pending',
    triggered_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    responded_at TIMESTAMP
);

-- 创建采集记录表
CREATE TABLE IF NOT EXISTS collection_records (
    id BIGSERIAL PRIMARY KEY,
    source_id VARCHAR(36),
    status VARCHAR(20),
    data_count INT,
    error_message TEXT,
    started_at TIMESTAMP,
    completed_at TIMESTAMP
);

-- 创建分类表
CREATE TABLE IF NOT EXISTS categories (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    parent_id VARCHAR(36),
    level INT DEFAULT 1,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 创建索引
CREATE INDEX IF NOT EXISTS idx_topics_category ON topics(category_id);
CREATE INDEX IF NOT EXISTS idx_topics_status ON topics(status);
CREATE INDEX IF NOT EXISTS idx_topics_hotness ON topics(hotness DESC);
CREATE INDEX IF NOT EXISTS idx_alert_rules_user ON alert_rules(user_id);
CREATE INDEX IF NOT EXISTS idx_alert_history_user ON alert_history(user_id);
CREATE INDEX IF NOT EXISTS idx_collection_records_source ON collection_records(source_id);

-- 插入默认分类
INSERT INTO categories (id, name, level) VALUES
    ('cat_001', '科技', 1),
    ('cat_002', '财经', 1),
    ('cat_003', '娱乐', 1),
    ('cat_004', '体育', 1),
    ('cat_005', '社会', 1),
    ('cat_006', '国际', 1),
    ('cat_007', '汽车', 1),
    ('cat_008', '房产', 1),
    ('cat_009', '教育', 1),
    ('cat_010', '健康', 1);

-- 插入默认数据源
INSERT INTO sources (id, name, type, enabled, status) VALUES
    ('src_001', '微博', 'social', true, 'idle'),
    ('src_002', '知乎', 'qa', true, 'idle'),
    ('src_003', '抖音', 'video', true, 'idle'),
    ('src_004', 'B站', 'video', true, 'idle'),
    ('src_005', '今日头条', 'news', true, 'idle');