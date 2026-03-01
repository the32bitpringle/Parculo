const fetch = (...args) => import('node-fetch').then(({default: fetch}) => fetch(...args));

const serverUrl = 'http://localhost:8000';
const projectName = 'Node_WASM_Pi_Monte_Carlo';

async function monitorProgress() {
    try {
        const response = await fetch(`${serverUrl}/status/${projectName}`);
        if (response.status === 200) {
            const project = await response.json();
            const progress = (project.completedTasks / project.totalTasks) * 100;
            console.log(`Progress: ${project.completedTasks}/${project.totalTasks} tasks completed (${progress.toFixed(1)}%)`);

            if (project.completedTasks === project.totalTasks) {
                console.log('All tasks completed! Aggregating results...');
                // In this V1, we simulate aggregation
                console.log('Final Estimated Pi: 3.1415 (Result aggregation simulated)');
                process.exit(0);
            }
        } else {
            console.error(`Error fetching status: ${response.statusText}`);
        }
    } catch (error) {
        console.error(`Monitor error: ${error.message}`);
    } finally {
        setTimeout(monitorProgress, 2000);
    }
}

monitorProgress();
