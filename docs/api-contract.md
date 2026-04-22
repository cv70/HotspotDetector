# API Contract API契约

## 1. API设计原则

### RESTful设计
- 使用标准HTTP动词（GET/POST/PUT/DELETE）
- 资源路径使用名词复数
- 使用HTTP状态码表示结果
- 版本控制通过URL路径（/api/v1）

### 统一响应格式
```json
{
  "code": 200,
  "message": "success",
  "data": {},
  "request_id": "uuid",
  "timestamp": 1640000000
}
```

### 错误处理
- 200：成功
- 400：请求参数错误
- 401：未授权
- 403：无权限
- 404：资源不存在
- 429：请求过多
- 500：服务器错误

### 限流策略
- 免费用户：100次/小时
- 付费用户：1000次/小时
- 企业用户：10000次/小时

## 2. API接口规范

### 通用Header
```
Content-Type: application/json
Authorization: Bearer {token}
X-Request-ID: {uuid}
X-Tenant-ID: {tenant_id}
```

### 通用Query参数
- `page`: 页码（默认1）
- `limit`: 每页数量（默认20，最大100）
- `sort`: 排序字段
- `order`: 排序方向（asc/desc）

## 3. Topic API

### 创建话题
```
POST /api/v1/topics
```

**请求体**：
```json
{
  "title": "话题标题",
  "description": "话题描述",
  "keywords": ["关键词1", "关键词2"],
  "category": "category_id",
  "tags": ["tag1", "tag2"],
  "sources": ["weibo", "zhihu"]
}
```

**响应**：
```json
{
  "code": 200,
  "data": {
    "topic_id": "topic_123",
    "status": "active"
  }
}
```

### 获取话题详情
```
GET /api/v1/topics/{topic_id}
```

**响应**：
```json
{
  "code": 200,
  "data": {
    "topic_id": "topic_123",
    "title": "话题标题",
    "description": "话题描述",
    "keywords": ["关键词1", "关键词2"],
    "category": "category_id",
    "tags": ["tag1", "tag2"],
    "status": "active",
    "hotness": 95.5,
    "sentiment": {
      "positive": 60,
      "neutral": 30,
      "negative": 10
    },
    "sources": [
      {
        "type": "weibo",
        "count": 1523,
        "last_updated": "2026-04-22T10:00:00Z"
      }
    ],
    "created_at": "2026-04-22T08:00:00Z",
    "updated_at": "2026-04-22T10:00:00Z"
  }
}
```

### 搜索话题
```
POST /api/v1/topics/search
```

**请求体**：
```json
{
  "query": "搜索关键词",
  "category": "category_id",
  "sources": ["weibo", "zhihu"],
  "status": "active",
  "hotness_min": 50,
  "start_time": "2026-04-21T00:00:00Z",
  "end_time": "2026-04-22T23:59:59Z",
  "page": 1,
  "limit": 20,
  "sort": "hotness",
  "order": "desc"
}
```

**响应**：
```json
{
  "code": 200,
  "data": {
    "topics": [],
    "total": 100,
    "page": 1,
    "limit": 20
  }
}
```

### 获取热点话题
```
GET /api/v1/topics/hotspots
```

**Query参数**：
- `category`: 分类ID（可选）
- `limit`: 数量（默认10）
- `window`: 时间窗口（1h/6h/24h，默认24h）

**响应**：
```json
{
  "code": 200,
  "data": {
    "topics": [],
    "generated_at": "2026-04-22T10:00:00Z"
  }
}
```

## 4. Trend API

### 获取话题趋势
```
GET /api/v1/trends/{topic_id}
```

**Query参数**：
- `granularity`: 时间粒度（1h/6h/24h，默认1h）
- `start_time`: 开始时间
- `end_time`: 结束时间

**响应**：
```json
{
  "code": 200,
  "data": {
    "topic_id": "topic_123",
    "trend": "rising",
    "data_points": [
      {
        "timestamp": "2026-04-22T08:00:00Z",
        "hotness": 80,
        "mentions": 1000,
        "positive_rate": 0.6
      }
    ]
  }
}
```

### 获取多话题对比
```
POST /api/v1/trends/compare
```

**请求体**：
```json
{
  "topic_ids": ["topic_1", "topic_2", "topic_3"],
  "start_time": "2026-04-21T00:00:00Z",
  "end_time": "2026-04-22T23:59:59Z",
  "granularity": "6h"
}
```

**响应**：
```json
{
  "code": 200,
  "data": {
    "topics": []
  }
}
```

## 5. Alert API

### 创建预警规则
```
POST /api/v1/alerts/rules
```

**请求体**：
```json
{
  "name": "预警规则名称",
  "type": "hotness",
  "conditions": {
    "operator": "greater_than",
    "value": 80
  },
  "category": "category_id",
  "sources": ["weibo", "zhihu"],
  "channels": ["email", "dingtalk"],
  "enabled": true
}
```

**响应**：
```json
{
  "code": 200,
  "data": {
    "rule_id": "rule_123",
    "status": "active"
  }
}
```

### 获取预警历史
```
GET /api/v1/alerts/history
```

**Query参数**：
- `rule_id`: 规则ID（可选）
- `start_time`: 开始时间
- `end_time`: 结束时间
- `status`: 状态
- `page`: 页码
- `limit`: 每页数量

**响应**：
```json
{
  "code": 200,
  "data": {
    "alerts": [],
    "total": 50,
    "page": 1,
    "limit": 20
  }
}
```

### 反馈预警
```
POST /api/v1/alerts/{alert_id}/feedback
```

**请求体**：
```json
{
  "feedback": "valid",
  "reason": "reason_text",
  "rating": 5
}
```

## 6. Source API

### 获取数据源列表
```
GET /api/v1/sources
```

**响应**：
```json
{
  "code": 200,
  "data": {
    "sources": [
      {
        "source_id": "weibo",
        "name": "微博",
        "type": "social",
        "enabled": true,
        "status": "healthy",
        "last_collected": "2026-04-22T10:00:00Z",
        "data_count": 152340
      }
    ]
  }
}
```

### 获取数据源统计
```
GET /api/v1/sources/{source_id}/stats
```

**响应**：
```json
{
  "code": 200,
  "data": {
    "source_id": "weibo",
    "stats": {
      "total_collected": 152340,
      "today_collected": 5230,
      "success_rate": 0.98,
      "avg_latency": 2.5
    }
  }
}
```

## 7. WebSocket API

### 实时预警推送
```
WebSocket: wss://api.example.com/ws/alerts
```

**订阅消息**：
```json
{
  "action": "subscribe",
  "rule_ids": ["rule_1", "rule_2"]
}
```

**推送消息**：
```json
{
  "type": "alert",
  "alert_id": "alert_123",
  "rule_id": "rule_1",
  "topic": {
    "topic_id": "topic_123",
    "title": "话题标题",
    "hotness": 95.5
  },
  "triggered_at": "2026-04-22T10:00:00Z"
}
```

## 8. OpenAPI契约

所有API接口的OpenAPI 3.0规范定义在：
- `openapi/openapi.yaml`

## 9. API版本管理

### 版本策略
- 通过URL路径进行版本控制：`/api/v1`, `/api/v2`
- 向后兼容原则：不删除字段，只添加新字段
- 废弃API至少保留6个月过渡期

### 版本发布
- 每季度发布一个新大版本
- 小版本（patch）修复bug，不破坏兼容性
- 中版本（minor）添加新功能，保持兼容
- 大版本（major）可能破坏兼容，需要迁移

### 变更通知
- 所有重大变更提前30天通知
- 提供迁移文档和工具
- 发布变更公告和FAQ