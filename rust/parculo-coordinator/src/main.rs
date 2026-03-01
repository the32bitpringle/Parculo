use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProjectRegistration {
    pub project_name: String,
    pub wasm_binary_base64: String,
    pub task_inputs: Vec<String>, // Each input is a JSON string
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub task_id: Uuid,
    pub project_name: String,
    pub wasm_binary_base64: String,
    pub input_data: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskResult {
    pub task_id: Uuid,
    pub project_name: String,
    pub output_data: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProjectStatus {
    pub project_name: String,
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub results: Vec<TaskResult>,
}

struct AppState {
    projects: Mutex<HashMap<String, ProjectStatus>>,
    wasm_binaries: Mutex<HashMap<String, String>>, // project_name -> wasm_binary_base64
    pending_tasks: Mutex<VecDeque<Task>>,
    in_progress_tasks: Mutex<HashMap<Uuid, Task>>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let state = Arc::new(AppState {
        projects: Mutex::new(HashMap::new()),
        wasm_binaries: Mutex::new(HashMap::new()),
        pending_tasks: Mutex::new(VecDeque::new()),
        in_progress_tasks: Mutex::new(HashMap::new()),
    });

    let app = Router::new()
        .route("/register_project", post(register_project))
        .route("/get_task", get(get_task))
        .route("/submit_result", post(submit_result))
        .route("/project_status/:name", get(get_project_status))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    println!("Parculo Coordinator running on http://localhost:8000");
    axum::serve(listener, app).await.unwrap();
}

async fn register_project(
    State(state): State<Arc<AppState>>,
    Json(reg): Json<ProjectRegistration>,
) -> (StatusCode, Json<serde_json::Value>) {
    let mut projects = state.projects.lock().unwrap();
    let mut wasm_binaries = state.wasm_binaries.lock().unwrap();
    let mut pending_tasks = state.pending_tasks.lock().unwrap();

    if projects.contains_key(&reg.project_name) {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::Value::String("Project already exists".to_string())),
        );
    }

    let total_tasks = reg.task_inputs.len();
    projects.insert(
        reg.project_name.clone(),
        ProjectStatus {
            project_name: reg.project_name.clone(),
            total_tasks,
            completed_tasks: 0,
            results: Vec::new(),
        },
    );

    wasm_binaries.insert(reg.project_name.clone(), reg.wasm_binary_base64.clone());

    for input in reg.task_inputs {
        let task_id = Uuid::new_v4();
        pending_tasks.push_back(Task {
            task_id,
            project_name: reg.project_name.clone(),
            wasm_binary_base64: reg.wasm_binary_base64.clone(),
            input_data: input,
        });
    }

    (
        StatusCode::OK,
        Json(serde_json::Value::String(format!(
            "Project '{}' registered with {} tasks",
            reg.project_name, total_tasks
        ))),
    )
}

async fn get_task(State(state): State<Arc<AppState>>) -> (StatusCode, Json<Option<Task>>) {
    let mut pending_tasks = state.pending_tasks.lock().unwrap();
    let mut in_progress_tasks = state.in_progress_tasks.lock().unwrap();

    if let Some(task) = pending_tasks.pop_front() {
        in_progress_tasks.insert(task.task_id, task.clone());
        (StatusCode::OK, Json(Some(task)))
    } else {
        (StatusCode::OK, Json(None))
    }
}

async fn submit_result(
    State(state): State<Arc<AppState>>,
    Json(result): Json<TaskResult>,
) -> StatusCode {
    let mut in_progress_tasks = state.in_progress_tasks.lock().unwrap();
    let mut projects = state.projects.lock().unwrap();

    if let Some(_task) = in_progress_tasks.remove(&result.task_id) {
        if let Some(project) = projects.get_mut(&result.project_name) {
            project.completed_tasks += 1;
            project.results.push(result);
            StatusCode::OK
        } else {
            StatusCode::NOT_FOUND
        }
    } else {
        StatusCode::BAD_REQUEST
    }
}

async fn get_project_status(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> (StatusCode, Json<Option<ProjectStatus>>) {
    let projects = state.projects.lock().unwrap();
    if let Some(project) = projects.get(&name) {
        (StatusCode::OK, Json(Some(project.clone())))
    } else {
        (StatusCode::NOT_FOUND, Json(None))
    }
}
