const fetch = (...args) => import('node-fetch').then(({default: fetch}) => fetch(...args));
const fs = require('fs');
const path = require('path');

const serverUrl = 'http://localhost:8000';
const projectName = 'Node_WASM_Pi_Monte_Carlo';
const wasmPath = path.join(__dirname, '../../../rust/target/wasm32-wasip1/release/pi-estimator-rust.wasm');

async function registerProject() {
    try {
        console.log(`Reading WASM from ${wasmPath}...`);
        const wasmBuffer = fs.readFileSync(wasmPath);
        const wasmBase64 = wasmBuffer.toString('base64');

        const numTasks = 10;
        const samplesPerTask = 1000000;
        const taskInputs = [];

        for (let i = 0; i < numTasks; i++) {
            taskInputs.push(JSON.stringify({ samples: samplesPerTask }));
        }

        const registration = {
            projectName,
            wasmBinary: wasmBase64,
            taskInputs
        };

        console.log(`Registering project '${projectName}' to ${serverUrl}...`);
        const response = await fetch(`${serverUrl}/register`, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(registration)
        });

        if (response.status === 201) {
            console.log('Project registered successfully!');
            const message = await response.text();
            console.log(message);
        } else {
            console.error(`Failed to register project: ${response.statusText}`);
            const error = await response.text();
            console.log(error);
        }
    } catch (error) {
        console.error(`Error registering project: ${error.message}`);
    }
}

registerProject();
