# Rust Backend

A minimal, production-ready backend service built with Rust, Axum, and PostgreSQL. This project provides RESTful authentication endpoints, WebSocket communication, and interactive API documentation via Swagger UI.
Build for ease.

## Features

- **Web Framework**: Axum (with WebSocket support)
- **Database**: PostgreSQL via SQLx (with connection pooling and migrations)
- **API Documentation**: OpenAPI 3.0 specification served via Swagger UI
- **Authentication**: Placeholder login endpoint (`POST /auth/login`)
- **Real-time Communication**: WebSocket echo server at `/ws`
- **Observability**: Structured logging with `tracing`
- **Dockerized**: Multi-stage Docker build for small production images
- **Environment Configuration**: Configurable via environment variables

## Project Structure
```bash
src/
├── main.rs # Application entry point
├── app/mod.rs # Top-level router assembly
├── app/routes/
│ ├── mod.rs # Main route registry and Swagger UI
│ ├── auth.rs # Authentication endpoints
│ ├── health.rs # Health check endpoint
│ └── ws.rs # WebSocket handler
├── db.rs # Database connection logic
└── config.rs # (Planned) Centralized configuration
```

## Requirements

- Rust 1.93 
- Docker and Docker Compose 
- PostgreSQL 

## Local installation guide

1. Copy the .env.sample to .env

```bash
cp .env.sample .env
```

2. Run docker

```bash
docker compose up --build
```

3. Access the application:
API base: http://localhost:3000
Health check: http://localhost:3000/health
API documentation: http://localhost:3000/docs