const express = require('express');
const bodyParser = require('body-parser');
const cors = require('cors');
const { v4: uuidv4 } = require('uuid');

const app = express();
const port = 8000;

app.use(cors());
app.use(bodyParser.json({ limit: '50mb' }));

// In-memory data structures
const projects = {};
const pendingTasks = [];
const inProgressTasks = {};
const completedTasks = {};

// Register a new distributed project
app.post('/register', (req, res) => {
    const { projectName, wasmBinary, taskInputs } = req.body;

    if (!projectName || !wasmBinary || !taskInputs) {
        return res.status(400).send('Missing projectName, wasmBinary, or taskInputs');
    }

    if (projects[projectName]) {
        return res.status(400).send('Project already exists');
    }

    const projectId = uuidv4();
    projects[projectName] = {
        projectId,
        projectName,
        wasmBinary,
        totalTasks: taskInputs.length,
        completedTasks: 0,
        results: []
    };

    taskInputs.forEach(input => {
        const taskId = uuidv4();
        const task = {
            taskId,
            projectId,
            projectName,
            inputData: input,
            wasmBinary // Workers will fetch this for each task
        };
        pendingTasks.push(task);
    });

    console.log(`Registered project ${projectName} with ${taskInputs.length} tasks.`);
    res.status(201).send(`Project ${projectName} registered with ${taskInputs.length} tasks.`);
});

// Worker fetches a task
app.get('/task', (req, res) => {
    if (pendingTasks.length === 0) {
        return res.status(404).send('No tasks available');
    }

    const task = pendingTasks.shift();
    inProgressTasks[task.taskId] = { ...task, startedAt: Date.now() };

    res.status(200).json(task);
});

// Worker submits a result
app.post('/result', (req, res) => {
    const { taskId, projectName, outputData, error } = req.body;

    if (!inProgressTasks[taskId]) {
        return res.status(404).send('Task not found or already completed');
    }

    const task = inProgressTasks[taskId];
    delete inProgressTasks[taskId];

    const project = projects[projectName];
    if (project) {
        project.completedTasks += 1;
        project.results.push({ taskId, outputData, error });
    }

    console.log(`Completed task ${taskId} for project ${projectName}.`);
    res.status(200).send('Result received');
});

// Monitoring project status
app.get('/status/:projectName', (req, res) => {
    const { projectName } = req.params;
    const project = projects[projectName];

    if (!project) {
        return res.status(404).send('Project not found');
    }

    res.status(200).json(project);
});

app.listen(port, () => {
    console.log(`Parculo Coordinator listening at http://localhost:${port}`);
});
