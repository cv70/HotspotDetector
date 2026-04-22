# HotspotDetector Backend

后端服务，使用 Rust + Axum 构建。

## 技术栈

- Rust 1.80+
- Axum (Web框架)
- Tokio (异步运行时)
- SQLx (数据库ORM)
- PostgreSQL (主数据库)
- ScyllaDB (事件存储)
- Qdrant (向量存储)

## 开发

### 环境要求

- Rust 1.80+
- PostgreSQL 14+
- ScyllaDB 5.4+
- Qdrant 1.7+

### 运行

\`\`\`bash
# 安装依赖
cargo build

# 运行服务
cargo run -- --config config.yaml
\`\`\`

### 测试

\`\`\`bash
cargo test
\`\`\`

## 数据库迁移

\`\`\`bash
# 执行迁移
psql -U hotspot -d hotspot_detector -f migrations/001_init.sql
\`\`\`

## API文档

API文档见 `../docs/api-contract.md` 和 `../openapi/openapi.yaml`

## 项目结构

\`\`\`
src/
├── main.rs          # 主入口
├── config/          # 配置模块
├── datasource/      # 数据访问层
├── domain/          # 业务域
│   ├── topic/        # 话题模块
│   ├── trend/        # 趋势模块
│   ├── alert/        # 预警模块
│   └── source/       # 数据源模块
├── infra/           # 基础设施
├── state/           # 应用状态
└── utils/           # 工具函数
\`\`\`
