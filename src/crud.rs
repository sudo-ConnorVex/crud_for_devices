use crate::*;

pub async fn create_device(
    State(state): State<Db>,
    Json(new_dev): Json<CreateDevice>,
) -> (StatusCode, Json<Message>) {
    let name: String;
    if let Some(n) = new_dev.name {
        name = n;
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(Message {
                value: "please set 'name'".to_owned(),
            }),
        );
    }

    let model: String;
    if let Some(m) = new_dev.model {
        model = m;
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(Message {
                value: "please set 'model'".to_owned(),
            }),
        );
    }

    let category: Category;
    if let Some(c) = new_dev.category {
        category = c
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(Message {
                value: "please set category".to_owned(),
            }),
        );
    }

    let online = new_dev.online.unwrap_or(false);

    let mut devices = state
        .lock()
        .expect("Error: failed to lock 'state' in handler 'create_device'");
    let id = gen_id(&devices);

    devices.push(Devices {
        id,
        name,
        model,
        category,
        online,
    });

    (
        StatusCode::CREATED,
        Json(Message {
            value: "Devices created successfully".to_owned(),
        }),
    )
}

pub async fn get_devices(
    Query(params): Query<SearchDevices>,
    State(state): State<Db>,
) -> (StatusCode, Json<Vec<Devices>>) {
    let devices = state
        .lock()
        .expect("Error: failed to lock 'state' in handler 'get_devices'");

    let devs: Vec<Devices> = devices
        .iter()
        .filter(|dev| {
            if let Some(id) = params.id
                && dev.id != id
            {
                return false;
            }

            if let Some(ref name) = params.name
                && !dev.name.contains(name)
            {
                return false;
            }

            if let Some(ref model) = params.model
                && !dev.model.contains(model)
            {
                return false;
            }

            if let Some(ref category) = params.category
                && dev.category != *category
            {
                return false;
            }

            if let Some(online) = params.online
                && dev.online != online
            {
                return false;
            }

            true
        })
        .cloned()
        .collect();

    (StatusCode::OK, Json(devs))
}

pub async fn update_device(
    State(state): State<Db>,
    Path(target): Path<u64>,
    Json(new): Json<UpdateDevice>,
) -> (StatusCode, Json<Message>) {
    let mut devices = state
        .lock()
        .expect("Error: failed lock 'state' in handler 'update_device'");

    let device = devices.iter_mut().find(|dev| dev.id == target);

    match device {
        Some(dev) => {
            if let Some(name) = new.name {
                dev.name = name
            }
            if let Some(model) = new.model {
                dev.model = model
            }
            if let Some(category) = new.category {
                dev.category = category
            }
            if let Some(online) = new.online {
                dev.online = online
            }
        }
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(Message {
                    value: "the id not found".to_owned(),
                }),
            );
        }
    }

    (
        StatusCode::OK,
        Json(Message {
            value: "device updated successfully".to_owned(),
        }),
    )
}

pub async fn delete_device(
    State(state): State<Db>,
    Path(target): Path<u64>,
) -> (StatusCode, Json<Message>) {
    let mut devices = state
        .lock()
        .expect("Error: failed to lock 'state' in handler 'delete_device'");

    let idx = devices.iter().position(|dev| dev.id == target);
    match idx {
        Some(id) => devices.remove(id),
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(Message {
                    value: "the id not found".to_owned(),
                }),
            );
        }
    };

    (
        StatusCode::OK,
        Json(Message {
            value: "device deleted successfully".to_owned(),
        }),
    )
}

//======(helper functions)======//
fn gen_id(list: &[Devices]) -> u64 {
    list.iter()
        .map(|dev| dev.id)
        .max()
        .map_or(0, |m| m.saturating_add(1))
}
