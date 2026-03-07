# Parculo: Distributed Computing Platform

Parculo is a high-performance, safe, and easily deployable distributed computing platform designed to allow users to share idle computing power over a network. It is inspired by projects like SETI@home and ROSETTA@home.

With Parculo, developers can easily create and deploy distributed projects using their favorite programming languages, while workers contribute compute power by executing those tasks in a sandboxed WebAssembly (WASM) environment.

## 🚀 Key Features

*   **Multi-Stack Support:** Implementations available in **Node.js**, **Rust**, and **Python**.
*   **WASM Sandboxing:** Workers execute code in a safe, isolated environment using WebAssembly, protecting the host machine.
*   **Simple Developer SDK:** Easily turn your computational logic into a distributed project.
*   **Distributed Architecture:** A central Coordinator manages task distribution and result aggregation across many remote Workers.

## 🏗️ Architecture

1.  **Coordinator (Server):**
    - Manages project registrations (WASM binaries + task inputs).
    - Distributes "Work Units" (tasks) to requesting Workers.
    - Collects and aggregates results from completed tasks.
    - Tracks project status and progress.

2.  **Worker (Client):**
    - Periodically polls the Coordinator for available tasks.
    - Downloads the serialized task (WASM binary + JSON data).
    - Executes the task logic in a sandboxed WASM runtime (Node.js/WASI or Rust/Wasmtime).
    - Submits the computed result back to the server.

3.  **SDK (Developer Tools):**
    - Provided in multiple languages to wrap computational logic into a Parculo-compatible task.
    - Handles reading from `stdin` and writing to `stdout` within the WASM sandbox.

## 🛠️ Getting Started

### Prerequisites

*   **Node.js** (v18+) or **Rust** (stable) or **Python** (3.8+).
*   **Git** for source control.

### Installation

```bash
git clone https://github.com/the32bitpringle/Parculo.git
cd parculo
```

### Running the Node.js Coordinator & Worker

1.  **Start the Coordinator:**
    ```bash
    cd node
    npm install
    node coordinator/index.js
    ```

2.  **Start a Worker:**
    ```bash
    cd node
    node worker/index.js
    ```

3.  **Deploy an Example Project (Pi Estimation):**
    ```bash
    cd node
    node examples/pi/index.js
    ```

4.  **Monitor Progress:**
    ```bash
    cd node
    node examples/pi/monitor.js
    ```

## 📂 Project Structure

*   `node/`: Node.js implementation (Coordinator, Worker, SDK, Examples).
*   `rust/`: Rust implementation (Axum-based Coordinator, Wasmtime-based Worker, SDK).
*   `parculo/`: Original Python prototype (for legacy support).
*   `examples/`: Sample projects including Monte Carlo Pi estimation.

## 📄 License

This project is licensed under the MIT License.
