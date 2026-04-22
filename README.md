# HotspotDetector 热点话题检测系统

HotspotDetector 是一个智能化的热点话题检测与分析平台，通过多数据源实时采集、AI语义分析和趋势预测，帮助用户及时捕捉网络热点、舆情变化和话题传播态势。

它不是一个简单的舆情监测工具，而是一个完整的"发现-分析-预警-追踪"闭环系统：
- **发现**：多源实时采集，自动识别潜在热点
- **分析**：语义理解、传播路径、情感倾向深度分析
- **预警**：多维度阈值告警，支持自定义规则
- **追踪**：话题生命周期追踪，历史回溯与对比

## 文档导航

- 产品操作系统：`docs/product-os.md`
- 未来架构蓝图：`docs/architecture-future.md`
- 路线图（12-18 个月）：`docs/roadmap.md`
- 指标与实验系统：`docs/kpi-and-experiments.md`
- 当前架构入口：`ARCH.md`
- API 契约治理：`docs/api-contract.md`
- 业务设计文档：`docs/business-design.md`
- 系统设计文档：`docs/system-design.md`
- OpenAPI 单一真相源：`openapi/openapi.yaml`

## 快速开始

### 使用 Docker Compose（推荐）

```bash
# 启动所有服务（数据库 + 后端 + 前端）
make dev

# 或者直接使用 docker-compose
docker-compose up -d
```

服务启动后：
- 前端：http://localhost:3000
- 后端：http://localhost:8888
- PostgreSQL：localhost:5432
- Qdrant：http://localhost:6334
- ScyllaDB：localhost:9042

### 手动启动

#### 启动数据库

```bash
# 仅启动数据库服务
make db-up

# 运行数据库迁移
make db-migrate
```

#### 启动后端

```bash
cd backend
cargo run -- --config config.yaml
```

#### 启动前端

```bash
cd frontend
npm install
npm run dev
```

## 核心能力

### 多源采集
- 社交媒体：微博、知乎、抖音、小红书
- 新闻资讯：主流新闻网站、行业媒体
- 论坛社区：豆瓣、贴吧、天涯
- 视频平台：B站、抖音、快手

### 智能识别
- 基于关键词和语义的话题聚类
- 突发事件检测（突变识别）
- 情感分析与舆论倾向判断
- 虚假信息识别（后续）

### 传播分析
- 话题传播路径追踪
- 影响力节点识别
- 传播速度与衰减分析
- 地域分布与受众画像

### 预警机制
- 多维度告警阈值（热度、情感、地域）
- 实时推送（邮件、钉钉、微信）
- 预警分级与升级机制
- 自定义规则配置

## 谁应该先读什么

- 产品/运营：先读 `docs/product-os.md`，再读 `docs/roadmap.md`
- 研发团队：先读 `ARCH.md`，再读 `docs/architecture-future.md`
- 数据分析师：先读 `docs/kpi-and-experiments.md`

## 当前实现状态

当前代码已具备基础的 Topic/Trend/Alert/Source 能力，后端采用 Rust + Axum，支持多数据源接入与热点话题识别。

## 技术栈

- **后端**：Rust (Edition 2024) + Axum + Tokio
- **数据库**：PostgreSQL（元数据）、ScyllaDB（事件流）、Qdrant（向量检索）
- **AI引擎**：NLP语义分析、话题聚类、情感分析
- **前端**：React + TypeScript + Vite + Ant Design

## 开发命令

```bash
# 启动所有服务
make dev

# 停止所有服务
make down

# 仅启动数据库
make db-up

# 运行数据库迁移
make db-migrate

# 构建后端
make build-backend

# 构建前端
make build-frontend

# 运行后端
make run-backend

# 运行前端
make run-frontend

# 清理构建产物
make clean
```

## 项目结构

```
HotspotDetector/
├── backend/              # Rust后端
│   ├── src/
│   │   ├── domain/     # 业务域（Topic/Trend/Alert/Source）
│   │   ├── datasource/ # 数据访问层
│   │   ├── infra/      # 基础设施
│   │   ├── state/      # 应用状态
│   │   └── utils/      # 工具函数
│   └── migrations/    # 数据库迁移
├── frontend/             # React前端
│   ├── src/
│   │   ├── api/        # API客户端
│   │   ├── pages/      # 页面组件
│   │   ├── hooks/      # 自定义Hooks
│   │   ├── components/ # 公共组件
│   │   └── utils/      # 工具函数
├── docs/                # 文档
├── openapi/             # OpenAPI规范
└── docker-compose.yml     # Docker编排
```