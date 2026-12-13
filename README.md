## Description
A CRUD REST API using Rust and the Axum web framework for managing Devices. Operations such as create, read, update, and delete (CRUD). For now, they are stored in a hypothetical in-memory database, but in the future I will connect it to PostgreSQL.

![test project](assets/test_project.gif)
## Usage
- Create a new device
```sh
curl "http://localhost:8000/devices/create" \ 
-X POST \ 
-H "Content-Type: application/json" \ 
-d '{"name":"Poco M4 Pro","model":"xiaumi","category":"Phone","online":true}' | jq
```
```json
{
  "value": "Devices created successfully"
}
```

- Show all devices
```sh
curl "http://localhost:8000/devices" | jq
```
```json
[
  {
    "id": 0,
    "name": "Poco M4 Pro",
    "model": "xiaumi",
    "category": "Phone",
    "online": true
  },
  {
    "id": 1,
    "name": "Lenovo G510",
    "model": "lenovo",
    "category": "Laptop",
    "online": true
  }
]
```
..or filtering the results
```sh
curl "http://localhost:8000/devices?name=oco" | jq
```
```json
[
  {
    "id": 0,
    "name": "Poco M4 Pro",
    "model": "xiaumi",
    "category": "Phone",
    "online": true
  }
]
```
- Update a device
```sh
curl "http://localhost:8000/devices/update/1" \
-X PATCH \
-H "Content-Type: application/json" \
-d '{"online":false}' | jq
```
```json
{
  "value": "device updated successfully"
}
```

- Delete a device
```sh
curl "http://localhost:8000/devices/delete/0" -X DELETE | jq
```
```json
{
  "value": "device deleted successfully"
}
```

## How to run
There are two ways to run it:

- Download the release file from GitHub (recommended)<br>You can also use the link https://github.com/sudo-ConnorVex/crud_for_devices/releases/tag/v1.0.1

- Clone the source code and run it. This method requires Rust to be installed beforehand

For the 2nd method:
```sh 
git clone https://github.com/sudo-ConnorVex/crud_for_devices.git
cd crud_for_devices

cargo run
```
And then the installation of dependencies and compilation of the code begins

## Passed tests
```sh
cargo clippy          # No warnings or errors
cargo fmt
cargo build --release # The release version was built without any issues
```

## Next version
In the next update, I'll try to also persist the data to disk, but using a file and serializing/deserializing the information with the serde crate
