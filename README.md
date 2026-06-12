# Task Management API

Rust backend API for task management with JWT auth, email-based 2FA, role-based permissions, task assignment, and per-user caching.

**Repository:** https://github.com/saikishore222/task-management-api

## Stack

- Rust (edition 2021), Axum, Tokio
- SQLx + SQLite (local dev)
- JWT (`jsonwebtoken`), bcrypt password hashing
- In-memory task-view cache (documented limitation; use Redis in production)
- OpenAPI / Swagger UI (`utoipa`)

## Setup

```bash
git clone https://github.com/saikishore222/task-management-api.git
cd task-management-api
cp .env.example .env
cargo run
```

- API: http://127.0.0.1:3000
- Swagger UI: http://127.0.0.1:3000/swagger-ui

Migrations run automatically on startup (`migrations/001_init.sql`).

## Seed users

**POST `/seed/users`** (no body) creates:

| User       | Email                   | Password  | Role  |
|------------|-------------------------|-----------|-------|
| Admin      | `admin@example.com`     | `admin123` | admin |
| James Bond | `jamesbond@example.com` | `bond007`  | staff |

Passwords are configurable via `ADMIN_PASSWORD` and `STAFF_PASSWORD` in `.env`.

## Validation workflow (Swagger or curl)

1. **POST `/seed/users`** — create Admin and James Bond
2. **POST `/auth/login`** — admin credentials → `login_challenge_id` (no JWT)
3. **GET `/dev/email-logs/latest`** — read 6-digit verification code
4. **POST `/auth/verify-2fa`** — code + challenge → Admin JWT
5. **POST `/tasks`** × 5 — create tasks (Admin only); use Authorize: `Bearer <token>`
6. **POST `/tasks/assign`** — assign 3 task IDs to `jamesbond@example.com`
7. **POST `/auth/login`** — James Bond credentials
8. **GET `/dev/email-logs/latest`** + **POST `/auth/verify-2fa`** — James JWT
9. **POST `/tasks`** as James → expect **403 Forbidden**
10. **GET `/tasks/view-my-tasks`** — 3 tasks, `cache.hit: false`
11. **GET `/tasks/view-my-tasks`** again — `cache.hit: true`

## Tests

```bash
cargo test
```

Integration test: `tests/workflow_test.rs` covers the full assignment flow.

## Example final response (James Bond)

**GET `/tasks/view-my-tasks`** with James Bond JWT:

```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "tasks": [
    {
      "id": "8765508a-f2d4-4074-a6fc-02f734671c14",
      "title": "Task 1",
      "status": "todo",
      "priority": "high",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "a7780e41-ecf3-4db8-bafa-4c100b6874b2",
      "title": "Task 2",
      "status": "todo",
      "priority": "medium",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "387319f0-865e-447e-b1cb-d7d30ea75a2d",
      "title": "Task 3",
      "status": "todo",
      "priority": "low",
      "assigned_to": "jamesbond@example.com"
    }
  ],
  "summary": {
    "total_assigned_tasks": 3
  },
  "cache": {
    "hit": false
  }
```

Second identical request returns `"cache": { "hit": true }`.

## API endpoints

| Method | Path | Auth | Purpose |
|--------|------|------|---------|
| POST | `/seed/users` | — | Seed Admin + James Bond |
| POST | `/auth/login` | — | Start 2FA login |
| GET | `/dev/email-logs/latest` | — | Latest dev verification code |
| POST | `/auth/verify-2fa` | — | Complete 2FA, get JWT |
| POST | `/tasks` | JWT | Create task (admin only) |
| POST | `/tasks/assign` | Admin JWT | Assign tasks to user |
| GET | `/tasks/view-my-tasks` | JWT | Assigned tasks + cache metadata |

## Caching note

`GET /tasks/view-my-tasks` uses an **in-memory** per-user cache. First request loads from SQLite (`cache.hit = false`); second returns cached data (`cache.hit = true`). Cache is invalidated when tasks are assigned to that user. Not shared across processes — use Redis for production.
