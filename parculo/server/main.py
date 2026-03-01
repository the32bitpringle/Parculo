from fastapi import FastAPI, HTTPException, BackgroundTasks
from pydantic import BaseModel
from typing import List, Dict, Optional
import uuid

app = FastAPI(title="Parculo Coordinator")

# Models
class ProjectRegistration(BaseModel):
    project_name: str
    serialized_function: str
    tasks_data: List[str]

class TaskResult(BaseModel):
    task_id: str
    project_name: str
    result_data: Optional[str] = None
    error: Optional[str] = None

# In-memory database
projects: Dict[str, dict] = {}
pending_tasks: List[dict] = []
in_progress_tasks: Dict[str, dict] = {}
completed_tasks: Dict[str, dict] = {}

@app.post("/register_project")
def register_project(registration: ProjectRegistration):
    project_name = registration.project_name
    
    if project_name in projects:
        return {"message": "Project already registered or exists. Overwriting."}
    
    projects[project_name] = {
        "function": registration.serialized_function,
        "total_tasks": len(registration.tasks_data),
        "completed_tasks": 0,
        "results": []
    }
    
    for data in registration.tasks_data:
        task_id = str(uuid.uuid4())
        task = {
            "task_id": task_id,
            "project_name": project_name,
            "data": data,
        }
        pending_tasks.append(task)
        
    return {"message": f"Project '{project_name}' registered with {len(registration.tasks_data)} tasks."}

@app.get("/get_work")
def get_work():
    if not pending_tasks:
        return {"message": "No work available"}
    
    # Simple FIFO
    task = pending_tasks.pop(0)
    in_progress_tasks[task["task_id"]] = task
    
    project_name = task["project_name"]
    serialized_function = projects[project_name]["function"]
    
    return {
        "task_id": task["task_id"],
        "project_name": project_name,
        "serialized_function": serialized_function,
        "data": task["data"]
    }

@app.post("/submit_result")
def submit_result(result: TaskResult):
    task_id = result.task_id
    project_name = result.project_name
    
    if task_id not in in_progress_tasks:
        raise HTTPException(status_code=400, detail="Task not found in progress list")
    
    # Remove from in progress
    task = in_progress_tasks.pop(task_id)
    
    if project_name not in projects:
        raise HTTPException(status_code=400, detail="Project not found")
        
    project = projects[project_name]
    project["completed_tasks"] += 1
    
    if result.result_data:
        project["results"].append({
            "task_id": task_id,
            "result_data": result.result_data
        })
    elif result.error:
         project["results"].append({
            "task_id": task_id,
            "error": result.error
        })
         
    return {"message": "Result successfully submitted"}

@app.get("/project_status/{project_name}")
def get_project_status(project_name: str):
    if project_name not in projects:
        raise HTTPException(status_code=404, detail="Project not found")
    
    project = projects[project_name]
    status = {
        "project_name": project_name,
        "total_tasks": project["total_tasks"],
        "completed_tasks": project["completed_tasks"],
        "progress_percentage": (project["completed_tasks"] / project["total_tasks"] * 100) if project["total_tasks"] > 0 else 0,
        "results": project["results"]
    }
    return status
