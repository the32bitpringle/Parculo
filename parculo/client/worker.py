import time
import requests
import cloudpickle
import base64
import argparse
import sys

def deserialize_object(encoded_str: str):
    """Deserialize a base64 encoded cloudpickled object."""
    try:
        decoded = base64.b64decode(encoded_str)
        return cloudpickle.loads(decoded)
    except Exception as e:
        print(f"Deserialization error: {e}")
        return None

def serialize_object(obj) -> str:
    """Serialize an object to a base64 encoded string."""
    pickled = cloudpickle.dumps(obj)
    return base64.b64encode(pickled).decode('utf-8')

def worker_loop(server_url: str, poll_interval: int = 5):
    print(f"Starting Parculo Worker. Polling {server_url} every {poll_interval} seconds...")
    while True:
        try:
            # Poll for work
            response = requests.get(f"{server_url}/get_work")
            if response.status_code == 200:
                data = response.json()
                
                if "message" in data and data["message"] == "No work available":
                    time.sleep(poll_interval)
                    continue

                task_id = data.get("task_id")
                project_name = data.get("project_name")
                serialized_function = data.get("serialized_function")
                serialized_data = data.get("data")
                
                print(f"Received task {task_id} for project '{project_name}'.")

                func = deserialize_object(serialized_function)
                task_data = deserialize_object(serialized_data)
                
                if func is None or task_data is None:
                    print("Failed to deserialize task. Skipping.")
                    continue

                # Execute the function
                result_payload = {"task_id": task_id, "project_name": project_name}
                try:
                    print(f"Executing task {task_id}...")
                    result = func(task_data)
                    result_payload["result_data"] = serialize_object(result)
                    print(f"Task {task_id} completed successfully.")
                except Exception as e:
                    print(f"Task {task_id} failed with error: {e}")
                    result_payload["error"] = str(e)

                # Submit result
                submit_response = requests.post(f"{server_url}/submit_result", json=result_payload)
                if submit_response.status_code == 200:
                    print(f"Successfully submitted result for task {task_id}.")
                else:
                    print(f"Failed to submit result: {submit_response.text}")

            else:
                print(f"Error checking for work: {response.status_code} - {response.text}")
                time.sleep(poll_interval)
                
        except requests.exceptions.ConnectionError:
            print(f"Failed to connect to {server_url}. Is the coordinator running? Retrying in {poll_interval}s...")
            time.sleep(poll_interval)
        except Exception as e:
            print(f"Unexpected error: {e}")
            time.sleep(poll_interval)

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Parculo Distributed Computing Worker")
    parser.add_argument("--server", type=str, default="http://localhost:8000", help="URL of the Parculo Coordinator")
    parser.add_argument("--interval", type=int, default=5, help="Polling interval in seconds")
    
    args = parser.parse_args()
    
    try:
        worker_loop(args.server, args.interval)
    except KeyboardInterrupt:
        print("
Worker shutting down. Goodbye!")
        sys.exit(0)
