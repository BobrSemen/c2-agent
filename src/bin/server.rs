use std::{collections::VecDeque, sync::{Arc, Mutex}};
use tokio::{io::{AsyncBufReadExt, BufReader}, net::TcpListener};
use axum::{Json, Router, extract::State, http::StatusCode, routing::{get, post}};
use c2_agent::protocol::{Command, Response};

type SharedState = Arc<Mutex<VecDeque<Command>>>;

#[tokio::main]
async fn main() {
    let state: SharedState = Arc::new(Mutex::new(VecDeque::new()));
    
    let queue_clone = Arc::clone(&state);
    tokio::spawn(async move {
        run_input_thread(queue_clone).await;
    });
    

    let app: Router = Router::new()
        .route("/tasks", get(get_task_handler))
        .route("/results", post(post_result_handler))
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    println!("[*] C2 Server запущен на http://127.0.0.1:8080");

    axum::serve(listener, app).await.unwrap();
}

async fn run_input_thread(queue: SharedState) {
    let mut reader = BufReader::new(tokio::io::stdin()).lines();

    println!("[+] Поток чтения ввода запущен.");
    println!("\nВыберите действие:");
    println!("1. ping — Отправить Ping");
    println!("2. info — Запросить системную информацию");
    println!("3. exec [нужная команда] — Выполнить команду ОС");
    println!("4. exit — Выйти");

    loop {
        match reader.next_line().await {
            Ok(Some(line)) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                let mut parts = trimmed.split_whitespace();
                let main_cmd = parts.next().unwrap_or("");

                let command = match main_cmd.to_lowercase().as_str() {
                    "ping" => Some(Command::Ping),
                    "info" => Some(Command::GetSystemInfo),
                    "exec" => {
                        let cmd_name = parts.next().unwrap_or("").to_string();
                        let args: Vec<String> = parts.map(|s| s.to_string()).collect();

                        if cmd_name.is_empty() {
                            println!("[!] Отсутствует команда для исполнения");
                            None
                        } else {
                            Some(Command::ExecuteTask { id: 2, cmd: cmd_name, args })
                        }
                    }
                    "exit" => {
                        println!("[*] Завершение работы...");
                        std::process::exit(0);
                    }
                    _ => {
                        println!("[!] Неизвестная команда: {}", main_cmd);
                        None
                    }
                };

                if let Some(cmd) = command {
                   let mut q = queue.lock().unwrap();
                   q.push_back(cmd.clone());
                   println!("[+] Команда {:?} добавлена в очередь", cmd);
                }
            }

            Ok(None) => break,

            Err(e) => {
                eprintln!("[!] Ошибка чтения ввода: {}", e);
                break;
            }
        }
    }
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