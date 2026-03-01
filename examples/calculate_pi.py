import random
import sys
import time
import requests
from parculo.sdk import Project

# Initialize a new Parculo project
project = Project(name="Pi_Monte_Carlo", server_url="http://localhost:8000")

@project.task
def monte_carlo_pi(num_samples: int) -> int:
    """
    This function will be serialized and sent to worker nodes.
    It performs a Monte Carlo simulation to estimate Pi.
    """
    inside_circle = 0
    for _ in range(num_samples):
        x = random.random()
        y = random.random()
        if x**2 + y**2 <= 1.0:
            inside_circle += 1
    return inside_circle

def main():
    total_samples = 10_000_000
    num_tasks = 10
    samples_per_task = total_samples // num_tasks
    
    # Create the data chunks to be distributed
    tasks_data = [samples_per_task] * num_tasks

    print(f"Submitting project '{project.name}' with {num_tasks} tasks...")
    try:
        project.submit(tasks_data)
    except requests.exceptions.ConnectionError:
        print("Failed to connect to the Parculo Coordinator. Make sure it's running on http://localhost:8000")
        sys.exit(1)

    print("Project submitted successfully. Waiting for results...")
    
    # Simple loop to poll for completion
    while True:
        try:
            status_response = requests.get(f"{project.server_url}/project_status/{project.name}")
            status_response.raise_for_status()
            status = status_response.json()
            
            completed = status["completed_tasks"]
            total = status["total_tasks"]
            progress = status["progress_percentage"]
            
            print(f"Progress: {completed}/{total} tasks completed ({progress:.1f}%)", end="\r")
            
            if completed == total:
                print("\nAll tasks completed. Aggregating results...")
                
                total_inside = 0
                import cloudpickle
                import base64
                
                for result in status["results"]:
                    if "result_data" in result:
                        try:
                            decoded = base64.b64decode(result["result_data"])
                            inside = cloudpickle.loads(decoded)
                            total_inside += inside
                        except Exception as e:
                            print(f"\nError deserializing a result: {e}")
                    elif "error" in result:
                        print(f"\nA task failed: {result['error']}")
                
                # Calculate Pi
                pi_estimate = 4 * total_inside / total_samples
                print(f"\nFinal Estimated Pi: {pi_estimate}")
                break
                
            time.sleep(2)
            
        except requests.exceptions.RequestException as e:
            print(f"\nError polling status: {e}")
            time.sleep(2)

if __name__ == "__main__":
    main()
