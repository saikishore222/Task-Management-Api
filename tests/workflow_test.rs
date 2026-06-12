use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

fn test_config(db_url: &str) -> task_management::config::Config {
    task_management::config::Config {
        database_url: db_url.into(),
        host: "127.0.0.1".into(),
        port: 0,
        jwt_secret: "test-secret-key".into(),
        jwt_expiration_hours: 24,
        admin_password: "admin123".into(),
        staff_password: "bond007".into(),
    }
}

async fn body_json(response: axum::response::Response) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(json!({}))
}

#[tokio::test]
async fn full_assignment_workflow() {
    let db_url = "sqlite::memory:?cache=shared";
    let config = test_config(db_url);
    let app = task_management::build_app(config).await.unwrap();

    // Seed users
    let seed = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/seed/users")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(seed.status(), StatusCode::CREATED);

    // Admin login
    let login = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"email":"admin@example.com","password":"admin123"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(login.status(), StatusCode::OK);
    let login_body = body_json(login).await;
    assert!(login_body.get("login_challenge_id").is_some());
    assert!(login_body.get("token").is_none());

    let email_log = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/dev/email-logs/latest")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let code = body_json(email_log).await["verification_code"]
        .as_str()
        .unwrap()
        .to_string();

    let verify = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/auth/verify-2fa")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "login_challenge_id": login_body["login_challenge_id"],
                        "code": code,
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(verify.status(), StatusCode::OK);
    let admin_token = body_json(verify).await["token"].as_str().unwrap().to_string();

    // Create 5 tasks with priorities
    let priorities = ["high", "medium", "low", "medium", "high"];
    let mut task_ids = Vec::new();
    for (i, priority) in priorities.iter().enumerate() {
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/tasks")
                    .header("authorization", format!("Bearer {admin_token}"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "title": format!("Task {}", i + 1),
                            "description": format!("Description {}", i + 1),
                            "priority": priority,
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
        task_ids.push(body_json(res).await["id"].as_str().unwrap().to_string());
    }

    // Assign 3 tasks to James Bond
    let assign = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/tasks/assign")
                .header("authorization", format!("Bearer {admin_token}"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "task_ids": [&task_ids[0], &task_ids[1], &task_ids[2]],
                        "assignee_email": "jamesbond@example.com",
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(assign.status(), StatusCode::OK);

    // James login + 2FA
    let james_login = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"email":"jamesbond@example.com","password":"bond007"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let james_challenge = body_json(james_login).await["login_challenge_id"].clone();

    let james_email_log = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/dev/email-logs/latest")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let james_code = body_json(james_email_log).await["verification_code"]
        .as_str()
        .unwrap()
        .to_string();

    let james_verify = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/auth/verify-2fa")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"login_challenge_id": james_challenge, "code": james_code}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let james_token = body_json(james_verify).await["token"]
        .as_str()
        .unwrap()
        .to_string();

    // James cannot create tasks
    let forbidden = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/tasks")
                .header("authorization", format!("Bearer {james_token}"))
                .header("content-type", "application/json")
                .body(Body::from(json!({"title":"Nope"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);

    // view-my-tasks cache miss then hit
    let first = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/tasks/view-my-tasks")
                .header("authorization", format!("Bearer {james_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let first_body = body_json(first).await;
    assert_eq!(first_body["user"]["email"], "jamesbond@example.com");
    assert_eq!(first_body["user"]["role"], "staff");
    assert_eq!(first_body["tasks"].as_array().unwrap().len(), 3);
    assert_eq!(first_body["summary"]["total_assigned_tasks"], 3);
    assert_eq!(first_body["cache"]["hit"], false);

    let second = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/tasks/view-my-tasks")
                .header("authorization", format!("Bearer {james_token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let second_body = body_json(second).await;
    assert_eq!(second_body["cache"]["hit"], true);
    assert_eq!(second_body["tasks"].as_array().unwrap().len(), 3);

    // Reused 2FA code rejected
    let reused = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/auth/verify-2fa")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"login_challenge_id": login_body["login_challenge_id"], "code": code}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reused.status(), StatusCode::UNAUTHORIZED);
}
