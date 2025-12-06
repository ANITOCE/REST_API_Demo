# REST_API_Demo

一个使用 Rust 构建的简单 REST API 与 Web 前端示例项目，包含两个子crate：

- `webservice/`：后端 REST API 服务（Axum/Actix/Tokio 等，具体以代码为准）
- `WebApp/`：简单的网页应用（静态页面 + 后端路由）

> 适用于快速学习在 Rust 中构建 Web 服务与路由的基础流程。

## 目录结构概览

```code
REST_API_Demo/
├─ Cargo.toml                 # 工作区配置（如果为 workspace）
├─ teachers.sql               # 示例数据脚本
├─ course.sql                 # 示例数据脚本
├─ sql_test.sql               # 示例数据脚本
├─ WebApp/                    # 前端与路由示例
│  ├─ Cargo.toml
│  └─ src/
│     ├─ bin/svr.rs           # 可执行入口
│     ├─ handlers.rs
│     ├─ models.rs
│     ├─ routers.rs
│     └─ errors.rs
│  └─ static/                 # 静态资源
│     ├─ teachers.html
│     ├─ register.html
│     └─ css/
└─ webservice/                # 后端 REST API
   ├─ Cargo.toml
   └─ src/
      ├─ main.rs              # 可执行入口
      ├─ routes.rs
      ├─ state.rs
      ├─ errors.rs
      ├─ models/
      ├─ handlers/
      └─ dbaccess/
```

## 环境要求

- Rust（推荐使用 `rustup` 安装最新 stable）
- Windows 上默认 shell：PowerShell 5.1（本文示例命令基于此）

## 快速开始

1. 安装依赖与构建（首次会下载 crates）：

```powershell
# 在项目根目录执行
cargo build
```

2. 运行后端 REST 服务（`webservice`）：

```powershell
# 进入后端目录并运行
cd webservice
cargo run
```

服务启动后，按终端输出的地址访问（通常为 `http://127.0.0.1:8080` 或 `3000`，以实际代码为准）。

3. 运行 Web 应用（`WebApp`）：

```powershell
# 新建一个终端或返回根目录后进入 WebApp
cd ..\WebApp
cargo run --bin svr
```

启动后，浏览器访问输出中的地址即可查看示例页面。

## 数据脚本

根目录下提供了若干 `.sql` 文件（如 `teachers.sql`、`course.sql`、`sql_test.sql`），用于演示或初始化示例数据。请根据你的数据库环境手动导入或在代码中集成执行流程。

## 开发提示

- 修改路由与接口：查看 `webservice/src/routes.rs` 与 `WebApp/src/routers.rs`
- 业务逻辑：查看 `handlers/` 与 `dbaccess/` 目录
- 数据模型：查看 `models.rs` 或 `models/` 目录
- 错误处理：查看 `errors.rs`
