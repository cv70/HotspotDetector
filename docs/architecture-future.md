# Future Architecture Blueprint

## 1. 架构愿景

从"单体可用系统"演进到"实时流处理 + 智能预测 + 多租户治理"的 Hotspot Infra。

目标能力：
- 支持多租户、多策略并行运行
- 毫秒级热点检测与预警
- AI驱动的热点预测（而非仅检测）
- 可扩展的数据源生态

## 2. 分层架构（目标态）

### L1 接入层
- API Gateway（鉴权、限流、租户路由、审计）
- WebSocket Gateway（实时推送）
- BFF（运营端 / 企业端 / API端）

### L2 业务域层
- Topic Domain（话题识别、聚类、管理）
- Trend Domain（趋势计算、预测、对比）
- Alert Domain（规则引擎、预警推送）
- Source Domain（数据源接入、采集调度）
- Analytics Domain（报表、导出、可视化）

### L3 智能层
- Feature Store（在线/离线特征）
- Topic Clustering Service（语义聚类、话题演化）
- Trend Prediction Service（时间序列预测、热度预测）
- Sentiment Analysis Service（情感分析、虚假识别）
- Event Detection Service（突发事件检测、异常识别）

### L4 数据层
- OLTP：PostgreSQL（元数据、规则配置）
- Vector：Qdrant（语义检索、相似度计算）
- Event Store：Scylla / Kafka（事件流、采集日志）
- Time Series：InfluxDB / TimescaleDB（指标存储）
- Search：Elasticsearch（全文检索）
- Lakehouse（后续）：用于离线训练与归因分析

## 3. 事件驱动数据流

### 关键事件
- `source_data_collected`：数据采集完成
- `data_processed`：数据清洗与标准化完成
- `topic_detected`：检测到新话题
- `topic_merged`：话题合并/拆分
- `hotspot_identified`：识别为热点话题
- `alert_triggered`：预警触发
- `alert_responded`：用户响应预警
- `feedback_submitted`：用户反馈提交

### 流程
1. 数据源产生原始事件
2. 进入消息队列（Kafka/Pulsar）
3. 流处理引擎实时消费与处理
4. 特征计算与模型推理
5. 触发预警与推送
6. 结果存储到数据湖
7. 离线分析优化模型

## 4. 实时流处理架构

### 4.1 流处理引擎
- 当前：基于内存的简单队列处理
- 目标：Flink / Kafka Streams

### 4.2 处理阶段
- 采集阶段：多源并发采集
- 清洗阶段：去重、标准化、过滤
- 分析阶段：NLP、情感、聚类
- 聚合阶段：窗口计算、热度统计
- 预警阶段：规则匹配、触发推送

### 4.3 处理指标
- 数据新鲜度：从采集到可查询 < 5分钟
- 预警响应时间：触发到推送 < 10秒
- 吞吐量：支持百万级/小时数据处理

## 5. AI能力栈

### 5.1 当前能力
- 基于关键词的话题匹配
- 简单情感分类
- 基础热度计算

### 5.2 目标能力
- 语义理解：BERT/RoBERTa模型
- 话题聚类：无监督聚类 + 监督微调
- 传播预测：图神经网络（GNN）
- 虚假检测：多模态验证
- 热点预测：时间序列预测（Prophet/LSTM）

### 5.3 模型管理
- 模型版本控制
- A/B测试框架
- 自动回滚机制
- 离线训练/在线推理分离

## 6. 多租户与隔离

- 逻辑隔离：租户级数据权限、配额、规则空间
- 计算隔离：关键任务按租户配权
- 观测隔离：租户级SLA、预警数量、响应时间
- 安全隔离：敏感数据加密存储

## 7. 可观测性与监控

### 监控指标
- 数据采集成功率
- 处理延迟分布（p50/p95/p99）
- 预警触发频率
- 预警准确率/误报率
- 系统资源使用率

### 告警策略
- 采集失败告警
- 处理延迟告警
- 系统异常告警
- 业务指标异常告警

## 8. 安全与合规架构

- 全链路 `trace_id` + 审计日志
- 敏感字段分级访问（默认最小权限）
- 数据来源可追溯（爬虫合规性）
- 明确边界：提供监测与分析服务，不直接干预内容

## 9. 演进策略

### Stage A（0-3 个月）
- 夯实当前单体，补齐基础预警与反馈
- 建立监控与告警体系

### Stage B（3-9 个月）
- 引入消息队列，构建实时流处理能力
- 升级AI模型，提升识别准确率
- 拆分核心域（Topic/Trend/Alert）

### Stage C（9-18 个月）
- 引入流处理引擎（Flink）
- 构建热点预测能力
- 多租户平台化
- 完善数据湖与离线分析