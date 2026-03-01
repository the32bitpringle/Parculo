import cloudpickle
import base64
import requests
from typing import Callable, Any, List

class Project:
    def __init__(self, name: str, server_url: str = "http://localhost:8000"):
        self.name = name
        self.server_url = server_url
        self.map_function = None
        self.reduce_function = None

    def task(self, func: Callable):
        """Decorator to define the map function (the work to be distributed)."""
        self.map_function = func
        return func

    def aggregator(self, func: Callable):
        """Decorator to define the reduce function (aggregating results)."""
        self.reduce_function = func
        return func

    def _serialize_function(self, func: Callable) -> str:
        pickled_func = cloudpickle.dumps(func)
        return base64.b64encode(pickled_func).decode('utf-8')

    def _serialize_data(self, data: Any) -> str:
        pickled_data = cloudpickle.dumps(data)
        return base64.b64encode(pickled_data).decode('utf-8')

    def submit(self, tasks_data: List[Any]):
        """Submit the project and data to the server."""
        if not self.map_function:
            raise ValueError("No task function defined. Use @project.task")
        
        serialized_map = self._serialize_function(self.map_function)
        
        serialized_tasks = [self._serialize_data(data) for data in tasks_data]

        payload = {
            "project_name": self.name,
            "serialized_function": serialized_map,
            "tasks_data": serialized_tasks
        }

        try:
            response = requests.post(f"{self.server_url}/register_project", json=payload)
            response.raise_for_status()
            print(f"Project '{self.name}' successfully submitted with {len(tasks_data)} tasks.")
            return response.json()
        except requests.exceptions.RequestException as e:
            print(f"Failed to submit project: {e}")
            raise
