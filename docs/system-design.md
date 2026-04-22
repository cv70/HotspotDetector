# 系统设计文档

## 1. 系统架构

### 1.1 整体架构图

```
┌─────────────────────────────────────────────────────────────────┐
│                           接入层                                   │
├─────────────────────────────────────────────────────────────────┤
│  API Gateway (Axum)  │  WebSocket Gateway  │  Static Server     │
└─────────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────────┐
│                           业务层                                   │
├─────────────────────────────────────────────────────────────────┤
│  Topic Domain  │  Trend Domain  │  Alert Domain  │  Source Domain │
└─────────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────────┐
│                           智能层                                   │
├─────────────────────────────────────────────────────────────────┤
│  NLP Engine   │  Clustering   │  Sentiment    │  Trend Prediction│
└─────────────────────────────────────────────────────────────────┘
                              ↓
┌─────────────────────────────────────────────────────────────────┐
│                           数据层                                   │
├─────────────────────────────────────────────────────────────────┤
│  PostgreSQL   │  ScyllaDB      │  Qdrant       │  Redis Cache     │
└─────────────────────────────────────────────────────────────────┘
```

### 1.2 技术选型

#### 后端技术栈
| 技术 | 用途 | 版本 |
|------|------|------|
| Rust | 后端语言 | 1.80+ |
| Axum | Web框架 | 0.7+ |
| Tokio | 异步运行时 | 1.35+ |
| Sqlx | 数据库ORM | 0.7+ |
| Serde | 序列化 | 1.0+ |

#### 数据库选择
| 数据库 | 用途 | 原因 |
|--------|------|------|
| PostgreSQL | 主数据库 | 关系型、成熟稳定、支持JSON |
| ScyllaDB | 事件流 | 高吞吐、低延迟、Cassandra兼容 |
| Qdrant | 向量存储 | 性能优秀、支持过滤 |
| Redis | 缓存 | 高性能、支持多种数据结构 |

#### AI/NLP技术
| 技术 | 用途 | 版本 |
|------|------|------|
| BERT | 语义理解 | base-chinese |
| Hugging Face | 模型库 | transformers |
| Jieba | 中文分词 | latest |

### 1.3 部署架构

#### 开发环境
- 单机部署
- Docker Compose
- 本地数据库

#### 生产环境
- 多节点部署
- Kubernetes (K8s)
- 云数据库 (RDS/托管服务)

## 2. 数据模型设计

### 2.1 数据库Schema

#### 话题表 (topics)
```sql
CREATE TABLE topics (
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
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_category (category_id),
    INDEX idx_status (status),
    INDEX idx_hotness (hotness)
);
```

#### 数据源表 (sources)
```sql
CREATE TABLE sources (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(100) NOT NULL,
    type VARCHAR(50) NOT NULL,
    enabled BOOLEAN DEFAULT true,
    config JSONB,
    status VARCHAR(20) DEFAULT 'idle',
    last_collected_at TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

#### 采集记录表 (collection_records)
```sql
CREATE TABLE collection_records (
    id BIGSERIAL PRIMARY KEY,
    source_id VARCHAR(36),
    status VARCHAR(20),
    data_count INT,
    error_message TEXT,
    started_at TIMESTAMP,
    completed_at TIMESTAMP,
    INDEX idx_source (source_id),
    INDEX idx_status (status),
    INDEX idx_started (started_at)
);
```

#### 预警规则表 (alert_rules)
```sql
CREATE TABLE alert_rules (
    id VARCHAR(36) PRIMARY KEY,
    name VARCHAR(200) NOT NULL,
    user_id VARCHAR(36),
    type VARCHAR(50),
    conditions JSONB,
    channels TEXT[],
    enabled BOOLEAN DEFAULT true,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    INDEX idx_user (user_id),
    INDEX idx_enabled (enabled)
);
```

#### 预警历史表 (alert_history)
```sql
CREATE TABLE alert_history (
    id VARCHAR(36) PRIMARY KEY,
    rule_id VARCHAR(36),
    user_id VARCHAR(36),
    topic_id VARCHAR(36),
    level VARCHAR(20),
    status VARCHAR(20) DEFAULT 'pending',
    triggered_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    responded_at TIMESTAMP,
    INDEX idx_rule (rule_id),
    INDEX idx_user (user_id),
    INDEX idx_status (status),
    INDEX idx_triggered (triggered_at)
);
```

### 2.2 ScyllaDB数据模型

#### 事件日志表
```sql
CREATE TABLE event_logs (
    topic_id UUID,
    event_id UUID,
    event_type TEXT,
    source_type TEXT,
    data JSONB,
    event_time TIMESTAMP,
    PRIMARY KEY ((topic_id, event_date), event_id, event_time)
) WITH CLUSTERING ORDER BY (event_time DESC);
```

#### 热度历史表
```sql
CREATE TABLE hotness_history (
    topic_id UUID,
    timestamp TIMESTAMP,
    hotness DECIMAL,
    mentions INT,
    PRIMARY KEY (topic_id, timestamp)
) WITH CLUSTERING ORDER BY (timestamp DESC);
```

### 2.3 Qdrant数据模型

#### 话题向量集合
```json
{
  "collection_name": "topic_vectors",
  "vector_size": 768,
  "distance": "Cosine",
  "payload_schema": {
    "topic_id": "keyword",
    "title": "text",
    "category_id": "keyword",
    "updated_at": "integer"
  }
}
```

## 3. 核心模块设计

### 3.1 数据采集模块 (Source Domain)

#### 功能
- 数据源注册与管理
- 采集任务调度
- 数据清洗与标准化
- 采集状态监控

#### 接口设计
```rust
pub struct SourceDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
}

impl SourceDomain {
    // 注册数据源
    pub async fn register_source(&self, req: RegisterSourceReq) -> Result<Source>;

    // 启动采集任务
    pub async fn start_collection(&self, source_id: &str) -> Result<()>;

    // 获取采集状态
    pub async fn get_collection_status(&self, source_id: &str) -> CollectionStatus;

    // 获取数据源列表
    pub async fn list_sources(&self) -> Vec<Source>;
}
```

### 3.2 话题识别模块 (Topic Domain)

#### 功能
- 话题创建与更新
- 话题聚类与合并
- 话题搜索与匹配
- 话题热度计算

#### 接口设计
```rust
pub struct TopicDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
    pub vector_dao: Arc<VectorDao>,
}

impl TopicDomain {
    // 创建话题
    pub async fn create_topic(&self, req: CreateTopicReq) -> Result<Topic>;

    // 获取话题详情
    pub async fn get_topic(&self, topic_id: &str) -> Option<Topic>;

    // 搜索话题
    pub async fn search_topics(&self, req: SearchTopicReq) -> (Vec<Topic>, i64);

    // 获取热点话题
    pub async fn get_hotspots(&self, req: GetHotspotsReq) -> Vec<Topic>;

    // 计算话题热度
    pub async fn calculate_hotness(&self, topic_id: &str) -> Hotness;

    // 更新话题热度
    pub async fn update_hotness(&self, topic_id: &str) -> Result<()>;
}
```

### 3.3 趋势分析模块 (Trend Domain)

#### 功能
- 趋势数据聚合
- 趋势分析与预测
- 多话题对比
- 时间序列查询

#### 接口设计
```rust
pub struct TrendDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
}

impl TrendDomain {
    // 获取话题趋势
    pub async fn get_trend(&self, topic_id: &str, req: GetTrendReq) -> Trend;

    // 多话题对比
    pub async fn compare_topics(&self, req: CompareTopicsReq) -> Vec<Trend>;

    // 预测热点
    pub async fn predict_hotspot(&self, topic_id: &str) -> Prediction;
}
```

### 3.4 预警模块 (Alert Domain)

#### 功能
- 预警规则管理
- 预警触发与推送
- 预警历史查询
- 预警反馈处理

#### 接口设计
```rust
pub struct AlertDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
}

impl AlertDomain {
    // 创建预警规则
    pub async fn create_rule(&self, req: CreateAlertRuleReq) -> Result<AlertRule>;

    // 获取预警规则
    pub async fn get_rule(&self, rule_id: &str) -> Option<AlertRule>;

    // 触发预警
    pub async fn trigger_alert(&self, topic_id: &str, level: AlertLevel) -> Result<Alert>;

    // 获取预警历史
    pub async fn get_alert_history(&self, req: GetAlertHistoryReq) -> (Vec<Alert>, i64);

    // 处理预警反馈
    pub async fn handle_feedback(&self, alert_id: &str, feedback: Feedback) -> Result<()>;
}
```

## 4. 关键流程设计

### 4.1 数据采集流程

```
Scheduler触发
    ↓
检查数据源状态
    ↓
并发执行采集任务
    ↓
数据去重与清洗
    ↓
存储到PostgreSQL (元数据)
    ↓
存储到ScyllaDB (事件流)
    ↓
触发话题识别
    ↓
更新采集状态
```

### 4.2 话题识别流程

```
新数据到达
    ↓
提取关键词
    ↓
计算语义向量
    ↓
向量检索相似话题
    ↓
相似度判断
    ↓
是 → 更新现有话题
否 → 创建新话题
    ↓
计算话题热度
    ↓
检查预警规则
    ↓
触发预警（如需要）
```

### 4.3 热度计算流程

```
定时任务触发
    ↓
获取话题相关数据
    ↓
按数据源分类统计
    ↓
应用数据源权重
    ↓
计算时间衰减
    ↓
计算情感加权
    ↓
生成最终热度值
    ↓
更新数据库
    ↓
检查预警规则
```

## 5. 性能优化设计

### 5.1 缓存策略

#### Redis缓存
- 热门话题详情（TTL: 5分钟）
- 热点话题列表（TTL: 1分钟）
- 用户会话信息（TTL: 24小时）
- API限流计数（TTL: 1小时）

#### 本地缓存
- 数据源配置（启动加载）
- 预警规则（每5分钟刷新）
- 分类信息（启动加载）

### 5.2 数据库优化

#### 索引策略
- 所有外键建立索引
- 常用查询字段建立复合索引
- 时间字段建立分区索引

#### 分区策略
- event_logs按日期分区
- hotness_history按月分区

#### 读写分离
- 主库：写操作
- 从库：读操作

### 5.3 异步处理

#### 消息队列
- 采集任务队列
- 数据处理队列
- 预警推送队列

#### 批量处理
- 批量插入（每1000条）
- 批量更新（每500条）
- 批量删除（每1000条）

## 6. 安全设计

### 6.1 认证授权

#### 认证方式
- JWT Token认证
- OAuth 2.0（第三方登录）
- API Key（API访问）

#### 权限控制
- RBAC权限模型
- 数据源级权限
- 租户数据隔离

### 6.2 数据安全

#### 加密存储
- 敏感数据加密存储
- 密码使用bcrypt
- API密钥加密

#### 传输安全
- HTTPS/TLS加密
- API签名验证
- 防重放攻击

### 6.3 审计日志

#### 日志记录
- 用户操作日志
- 系统变更日志
- 数据访问日志
- 预警触发日志

## 7. 监控与运维

### 7.1 监控指标

#### 系统指标
- CPU使用率
- 内存使用率
- 磁盘使用率
- 网络流量

#### 应用指标
- 请求响应时间
- 错误率
- QPS
- 队列长度

#### 业务指标
- 采集成功率
- 话题识别数
- 预警触发数
- 用户活跃数

### 7.2 告警策略

#### 告警级别
- INFO：信息通知
- WARNING：警告
- ERROR：错误
- CRITICAL：严重错误

#### 告警渠道
- 邮件
- 短信
- 钉钉/企业微信
- PagerDuty

### 7.3 日志管理

#### 日志级别
- DEBUG：调试信息
- INFO：一般信息
- WARN：警告
- ERROR：错误
- FATAL：严重错误

#### 日志存储
- 本地文件（7天）
- 日志服务（90天）
- 归档存储（1年）