.PHONY: dev db-up db-down db-migrate build run clean install-deps

# 启动所有服务
dev:
	docker-compose up -d

# 停止所有服务
down:
	docker-compose down

# 启动数据库
db-up:
	docker-compose up -d postgres qdrant scylla

# 停止数据库
db-down:
	docker-compose stop postgres qdrant scylla

# 运行数据库迁移
db-migrate:
	psql -h localhost -U hotspot -d hotspot_detector -f backend/migrations/001_init.sql

# 构建后端
build-backend:
	cd backend && cargo build --release

# 构建前端
build-frontend:
	cd frontend && npm install && npm run build

# 运行后端
run-backend:
	cd backend && cargo run -- --config config.yaml

# 运行前端
run-frontend:
	cd frontend && npm run dev

# 清理构建产物
clean:
	rm -rf backend/target
	rm -rf frontend/dist
	rm -rf frontend/node_modules

# 安装前端依赖
install-deps:
	cd frontend && npm install
