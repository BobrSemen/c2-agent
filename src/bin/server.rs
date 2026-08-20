use std::{collections::VecDeque, sync::{Arc, Mutex}};
use tokio::net::TcpListener;
use axum::{Json, Router, extract::State, http::StatusCode, routing::{get, post}};
use c2_agent::protocol::{Command, Response};

type SharedState = Arc<Mutex<VecDeque<Command>>>;

#[tokio::main]
async fn main() {
    let queue_command = VecDeque::from(vec![
        Command::Ping,
        Command::GetSystemInfo,
        Command::ExecuteTask {
            id: 1,
            cmd: "whoami".to_string(),
            args: vec![],
        },
    ]
    );

    let state: SharedState = Arc::new(Mutex::new(queue_command));

    let app: Router = Router::new()
        .route("/tasks", get(get_task_handler))
        .route("/results", post(post_result_handler))
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    println!("[*] C2 Server запущен на http://127.0.0.1:8080");

    axum::serve(listener, app).await.unwrap();
}

// GET /tasks — агент запрашивает задачу
async fn get_task_handler (
    State(state): State<SharedState>,
) -> Result<Json<Command>, StatusCode> {
    let mut queue = state.lock().unwrap();
    
    if let Some(command) = queue.pop_front() {
        println!("[->] Отправляем агенту команду: {:?}", command);
        Ok(Json(command))
    } else {
        // Если задач нет, возвращаем HTTP 204 No Content
        Err(StatusCode::NO_CONTENT)
    }
}

async fn post_result_handler (
    State(_state): State<SharedState>,
    Json(response): Json<Response>,
) -> StatusCode {
    println!("[<-] Получен отчёт от агента:\n{:#?}\n", response);
    StatusCode::OK
}