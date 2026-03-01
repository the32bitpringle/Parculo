use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TaskResult {
    pub task_id: uuid::Uuid,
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

#[derive(Deserialize)]
struct Output {
    inside: u64,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let project_name = "Pi_Monte_Carlo_Rust";
    let server_url = "http://localhost:8000";
    let client = reqwest::Client::new();

    println!("Monitoring project '{}' at {}...", project_name, server_url);

    loop {
        let resp = client
            .get(format!("{}/project_status/{}", server_url, project_name))
            .send()
            .await?;

        if resp.status().is_success() {
            let status: ProjectStatus = resp.json().await?;
            let progress = (status.completed_tasks as f64 / status.total_tasks as f64) * 100.0;
            println!(
                "Progress: {}/{} tasks completed ({:.1}%)",
                status.completed_tasks, status.total_tasks, progress
            );

            if status.completed_tasks == status.total_tasks {
                println!("All tasks completed! Aggregating results...");
                let mut total_inside = 0;
                let mut total_samples = 0;
                
                for res in status.results {
                    if let Some(data) = res.output_data {
                        let out: Output = serde_json::from_str(&data)?;
                        total_inside += out.inside;
                        // For simplicity, we know each task had 1M samples
                        total_samples += 1_000_000;
                    }
                }
                
                let pi = 4.0 * (total_inside as f64) / (total_samples as f64);
                println!("Final Pi Estimate: {}", pi);
                break;
            }
        } else if resp.status() == reqwest::StatusCode::NOT_FOUND {
             println!("Project not found. Waiting for registration...");
        } else {
            eprintln!("Error fetching status: {}", resp.status());
        }

        tokio::time::sleep(Duration::from_secs(2)).await;
    }

    Ok(())
}
