use anyhow::{anyhow, Result};
use base64::{engine::general_purpose, Engine as _};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;
use wasmtime::*;
use wasmtime_wasi::pipe::MemoryOutputPipe;
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiView};
use wasmtime_wasi::preview1::WasiP1Ctx;

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub task_id: Uuid,
    pub project_name: String,
    pub wasm_binary_base64: String,
    pub input_data: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskResult {
    pub task_id: Uuid,
    pub project_name: String,
    pub output_data: Option<String>,
    pub error: Option<String>,
}

struct HostState {
    wasi: WasiCtx,
    wasi_p1: WasiP1Ctx,
    table: wasmtime_wasi::ResourceTable,
}

impl WasiView for HostState {
    fn ctx(&mut self) -> &mut WasiCtx {
        &mut self.wasi
    }
    fn table(&mut self) -> &mut wasmtime_wasi::ResourceTable {
        &mut self.table
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let server_url = "http://localhost:8000";
    let client = reqwest::Client::new();

    println!("Parculo Worker starting. Polling {}...", server_url);

    loop {
        match poll_task(&client, server_url).await {
            Ok(Some(task)) => {
                println!("Received task {} for project '{}'", task.task_id, task.project_name);
                let result = execute_task(task).await;
                if let Err(e) = submit_result(&client, server_url, result).await {
                    eprintln!("Failed to submit result: {}", e);
                }
            }
            Ok(None) => {
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
            Err(e) => {
                eprintln!("Error polling for tasks: {}. Retrying in 5s...", e);
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

async fn poll_task(client: &reqwest::Client, server_url: &str) -> Result<Option<Task>> {
    let resp = client.get(format!("{}/get_task", server_url)).send().await?;
    if resp.status().is_success() {
        let task: Option<Task> = resp.json().await?;
        Ok(task)
    } else {
        Err(anyhow!("Server returned status {}", resp.status()))
    }
}

async fn execute_task(task: Task) -> TaskResult {
    let task_id = task.task_id;
    let project_name = task.project_name.clone();

    match run_wasm(&task.wasm_binary_base64, &task.input_data) {
        Ok(output) => TaskResult {
            task_id,
            project_name,
            output_data: Some(output),
            error: None,
        },
        Err(e) => TaskResult {
            task_id,
            project_name,
            output_data: None,
            error: Some(e.to_string()),
        },
    }
}

fn run_wasm(wasm_base64: &str, input_json: &str) -> Result<String> {
    let wasm_bytes = general_purpose::STANDARD.decode(wasm_base64)?;

    let engine = Engine::default();
    let module = Module::from_binary(&engine, &wasm_bytes)?;

    let stdout_pipe = MemoryOutputPipe::new(10 * 1024 * 1024); // 10MB buffer
    let stdin_pipe = wasmtime_wasi::pipe::MemoryInputPipe::new(input_json.as_bytes().to_vec());

    let mut wasi_builder = WasiCtxBuilder::new();
    wasi_builder.stdin(stdin_pipe);
    wasi_builder.stdout(stdout_pipe.clone());
    wasi_builder.inherit_stderr();
    
    // I need to use two builders because build() consumes the builder.
    // Or I'll just use build_p1() if I only need P1.
    // Since I'm using core WASI (Preview 1), I only need P1.
    
    let mut table = wasmtime_wasi::ResourceTable::new();
    let wasi_p1 = wasi_builder.build_p1(); 
    
    // Create a dummy WasiCtx for the HostState struct if needed, 
    // or change HostState to only have what it needs.
    // Actually WasiView requires WasiCtx.
    
    // Let's just create a default one for now to satisfy the trait.
    let wasi = WasiCtxBuilder::new().build();

    let mut store = Store::new(&engine, HostState { wasi, wasi_p1, table });

    let mut linker: Linker<HostState> = Linker::new(&engine);
    
    wasmtime_wasi::preview1::add_to_linker_sync(&mut linker, |s| &mut s.wasi_p1)?;

    let instance = linker.instantiate(&mut store, &module)?;
    
    let func = instance.get_typed_func::<(), ()>(&mut store, "_start")?;
    
    match func.call(&mut store, ()) {
        Ok(_) => (),
        Err(_e) => {
        }
    }

    let output_bytes = stdout_pipe.contents();
    let output = String::from_utf8(output_bytes.to_vec())?;
    
    Ok(output)
}

async fn submit_result(client: &reqwest::Client, server_url: &str, result: TaskResult) -> Result<()> {
    let resp = client
        .post(format!("{}/submit_result", server_url))
        .json(&result)
        .send()
        .await?;
    if resp.status().is_success() {
        println!("Result for task {} submitted successfully", result.task_id);
        Ok(())
    } else {
        Err(anyhow!("Failed to submit result: {}", resp.status()))
    }
}
