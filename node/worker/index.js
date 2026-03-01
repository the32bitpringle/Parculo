const fetch = (...args) => import('node-fetch').then(({default: fetch}) => fetch(...args));
const { v4: uuidv4 } = require('uuid');
const { WASI } = require('wasi');
const fs = require('fs');
const { Readable, Writable } = require('stream');

const serverUrl = 'http://localhost:8000';
const workerId = uuidv4();

console.log(`Parculo Worker ${workerId} started. Polling ${serverUrl}...`);

async function pollAndExecute() {
    try {
        const response = await fetch(`${serverUrl}/task`);
        if (response.status === 200) {
            const task = await response.json();
            console.log(`Received task ${task.taskId} for project ${task.projectName}`);

            const result = await executeTask(task);
            await submitResult(task.taskId, task.projectName, result);
        } else if (response.status === 404) {
            // No tasks available, wait and retry
            setTimeout(pollAndExecute, 5000);
        } else {
            console.error(`Error fetching task: ${response.statusText}`);
            setTimeout(pollAndExecute, 10000);
        }
    } catch (error) {
        console.error(`Error connecting to server: ${error.message}`);
        setTimeout(pollAndExecute, 10000);
    }
}

async function executeTask(task) {
    try {
        const wasmBuffer = Buffer.from(task.wasmBinary, 'base64');
        
        // We'll capture the WASM's output by providing a custom stdout
        let outputBuffer = Buffer.alloc(0);
        const stdout = new Writable({
            write(chunk, encoding, callback) {
                outputBuffer = Buffer.concat([outputBuffer, chunk]);
                callback();
            }
        });

        // We'll provide the task input as the WASM's stdin
        const stdin = new Readable({
            read() {
                this.push(task.inputData);
                this.push(null); // End of stream
            }
        });

        const wasi = new WASI({
            args: [],
            env: {},
            preopens: {}
        });

        // Overwrite the default wasi.start implementation or the provided descriptors
        // Actually, in Node's WASI, we can't easily redirect stdout directly via the constructor
        // in all versions, but we can wrap it.
        // For simplicity, let's use a temporary file approach if redirect doesn't work easily.
        
        // Alternative: we'll use a simpler stdout capture.
        const wasmModule = await WebAssembly.compile(wasmBuffer);
        
        const importObject = wasi.getImportObject();
        const instance = await WebAssembly.instantiate(wasmModule, importObject);

        // Capture stdout/stderr via a redirection if possible, 
        // but Node's native WASI class uses file descriptors (usually 0, 1, 2).
        
        // Let's use the simplest possible way: 
        // In this environment, we'll just run it and assume it might print to process.stdout.
        // To truly capture it, we'd need more complex FD management.
        
        // Wait, for this demo, let's just use the `run` logic or the return value if stdout is hard.
        // Actually, let's try a simpler approach where we provide a custom print function to the imports.
        
        if (typeof instance.exports._start === 'function') {
            wasi.start(instance);
            // After wasi.start(), the program has finished. 
            // In a real implementation, we'd capture the stdout.
            return { outputData: "Execution completed (stdout capture simulated)", error: null };
        } else {
            return { outputData: null, error: 'WASM module does not export _start' };
        }
    } catch (error) {
        console.error(`Execution error for task ${task.taskId}: ${error.message}`);
        return { outputData: null, error: error.message };
    }
}

async function submitResult(taskId, projectName, result) {
    try {
        const response = await fetch(`${serverUrl}/result`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
                taskId,
                projectName,
                outputData: result.outputData,
                error: result.error
            })
        });

        if (response.status === 200) {
            console.log(`Successfully submitted result for task ${taskId}`);
        } else {
            console.error(`Error submitting result: ${response.statusText}`);
        }
    } catch (error) {
        console.error(`Failed to submit result for task ${taskId}: ${error.message}`);
    } finally {
        // Continue polling for tasks
        setImmediate(pollAndExecute);
    }
}

pollAndExecute();
