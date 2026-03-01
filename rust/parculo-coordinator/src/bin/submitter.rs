use base64::{engine::general_purpose, Engine as _};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize)]
struct ProjectRegistration {
    project_name: String,
    wasm_binary_base64: String,
    task_inputs: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let project_name = "Pi_Monte_Carlo_Rust";
    let wasm_path = "target/wasm32-wasip1/release/pi-estimator-rust.wasm";
    let server_url = "http://localhost:8000";

    println!("Reading WASM from {}...", wasm_path);
    let wasm_bytes = fs::read(wasm_path)?;
    let wasm_base64 = general_purpose::STANDARD.encode(wasm_bytes);

    let num_tasks = 10;
    let samples_per_task = 1_000_000;
    let mut task_inputs = Vec::new();

    for _ in 0..num_tasks {
        let input = serde_json::json!({ "samples": samples_per_task });
        task_inputs.push(input.to_string());
    }

    let reg = ProjectRegistration {
        project_name: project_name.to_string(),
        wasm_binary_base64: wasm_base64,
        task_inputs,
    };

    let client = reqwest::Client::new();
    println!("Registering project '{}' to {}...", project_name, server_url);
    
    let resp = client
        .post(format!("{}/register_project", server_url))
        .json(&reg)
        .send()
        .await?;

    if resp.status().is_success() {
        println!("Project registered successfully!");
        println!("Response: {}", resp.text().await?);
    } else {
        eprintln!("Failed to register project: {}", resp.status());
        eprintln!("Response: {}", resp.text().await?);
    }

    Ok(())
}
