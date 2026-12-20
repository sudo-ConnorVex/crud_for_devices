## New version (1.1.0)
In this version, the web server connects to the PostgreSQL database using SeaORM and the sqlx query engine, storing all devices in a table called 'devices'. Then, using handlers, CRUD capabilities were implemented.

## Description
A CRUD REST API using Rust and the Axum web framework to manage devices. Operations such as Create, Read, Update, and Delete (CRUD). With the ability to connect and store information in a PostgreSQL database using SeaORM

![testing the project](assets/test_project.gif)
## Usage
- Create a new device
```sh
curl "http://localhost:8000/devices" \ 
-X POST \ 
-H "Content-Type: application/json" \ 
-d '{"name":"Poco M4 Pro","model":"xiaumi","category":"Phone","online":true}' | jq
```
```json
{
  "id": 5,
  "name": "Poco M4 Pro",
  "model": "xiaumi",
  "category": "phone",
  "online": true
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
curl "http://localhost:8000/devices" \
-X PUT \
-H "Content-Type: application/json" \
-d '{"id":1,"online":false}' | jq
```
```json
{
  "id": 1,
  "name": "Poco M4 Pro",
  "model": "Miui",
  "category": "phone",
  "online": false
}
```

- Delete a device
```sh
curl "http://localhost:8000/devices?id=0" -X DELETE | jq
```
```json
"Deleted successfully"
```

## How to run
firstly, Installing this program on the current system and running it locally is a bit of a hassle.

In the current version of the program, you need to install Postgres on your system to run.
```sh
sudo pacman -S postgresql
sudo apt install postgresql
sudo dnf install postgresql-server
```
Next, initialization
```sh
sudo -iu postgres initdb -D /var/lib/postgres/data
```

Then we run postgresql service
```sh
sudo systemctl start postgresql
```

And finally, we enter the Postgres console and create the user and the related database
```sh
sudo -iu postgres psql
```
```sql
CREATE USER crud_for_devices WITH PASSWORD '1234';
CREATE DATABASE crud_for_devices OWNER crud_for_devices;
GRANT ALL PRIVILEGES ON crud_for_devices TO crud_for_devices;
\q
```
Done. Now it's time to perform the program

There are two ways to run it:

- Download the release file from GitHub (recommended)<br>You can also use the link https://github.com/sudo-ConnorVex/crud_for_devices/releases/tag/v1.1.0

- Clone the source code and run it. This method requires Rust to be installed beforehand

For the 2nd method:
```sh
git clone https://github.com/sudo-ConnorVex/crud_for_devices.git
cd crud_for_devices
```
Then we need to install the sea-orm-cli tool
And create tables by migrate up.
```sh
cargo install sea-orm-cli
sea-orm-cli migrate up
```
```sh
DATABASE_URL=postgres://crud_for_devices:1234@localhost/crud_for_devices cargo run
# or at the root of the project
echo 'DATABASE_URL=postgres://crud_for_devices:1234@localhost/crud_for_devices' > .env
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
In the next update, I'll try to use Docker so the user doesn't need to install other things like a database on their system. But right now I don't even know what Docker is.
