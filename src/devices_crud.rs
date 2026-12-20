use crate::{
    entities::devices::{ActiveModel, Column, Entity, Model},
    utils::{app_error::AppError, category::Category},
};

use axum::{
    Json,
    extract::{Query, State},
    http::StatusCode,
};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{NotSet, Set},
    ColumnTrait, Condition, DatabaseConnection, EntityTrait, ModelTrait, QueryFilter,
};

#[derive(serde::Deserialize)]
pub struct UpsertModel {
    id: Option<i32>,
    name: Option<String>,
    model: Option<String>,
    category: Option<Category>,
    online: Option<bool>,
}

//============(get devices (GET))============//
pub async fn get_devices(
    State(conn): State<DatabaseConnection>,
    Query(params): Query<UpsertModel>,
) -> Result<Json<Vec<Model>>, AppError> {
    let mut condition = Condition::all();

    if let Some(id) = params.id {
        condition = condition.add(Column::Id.eq(id));
    }
    if let Some(name) = params.name {
        condition = condition.add(Column::Name.contains(name));
    }
    if let Some(model) = params.model {
        condition = condition.add(Column::Model.contains(model));
    }
    if let Some(category) = params.category {
        condition = condition.add(Column::Category.contains(category.to_string()));
    }
    if let Some(online) = params.online {
        condition = condition.add(Column::Online.eq(online));
    }

    match Entity::find().filter(condition).all(&conn).await {
        Ok(result) => Ok(Json(result)),
        Err(error) => Err(AppError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Server error: '{error}'"),
        )),
    }
}

//============(create device (POST))============//
pub async fn post_device(
    State(conn): State<DatabaseConnection>,
    Json(new_device): Json<UpsertModel>,
) -> Result<Json<Model>, AppError> {
    let Some(name) = new_device.name else {
        return Err(AppError::new(
            StatusCode::BAD_REQUEST,
            "Enter device name".to_owned(),
        ));
    };
    let Some(model) = new_device.model else {
        return Err(AppError::new(
            StatusCode::BAD_REQUEST,
            "Enter device model".to_owned(),
        ));
    };
    let Some(category) = new_device.category else {
        return Err(AppError::new(
            StatusCode::BAD_REQUEST,
            "Enter device model".to_owned(),
        ));
    };

    let online = new_device.online.unwrap_or(false);

    let new_dev = ActiveModel {
        id: NotSet,
        name: Set(name),
        model: Set(model),
        category: Set(category.to_string()),
        online: Set(online),
    };

    match new_dev.insert(&conn).await {
        Ok(result) => Ok(Json(result)),
        Err(error) => Err(AppError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Server error: '{error}'"),
        )),
    }
}

//============(update device (PUT))============//
pub async fn put_device(
    State(conn): State<DatabaseConnection>,
    Json(update): Json<UpsertModel>,
) -> Result<Json<Model>, AppError> {
    if update.id.is_none() {
        return Err(AppError::new(
            StatusCode::BAD_REQUEST,
            "Enter device ID".to_owned(),
        ));
    }

    let old_device = match Entity::find_by_id(update.id.unwrap()).one(&conn).await {
        Ok(result) => result.ok_or(AppError::new(
            StatusCode::NOT_FOUND,
            "Device not found".to_owned(),
        ))?,
        Err(err) => {
            return Err(AppError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Server error: '{err}'"),
            ));
        }
    };

    let category = if let Some(category) = update.category {
        category.to_string()
    } else {
        old_device.category
    };

    let new_device = ActiveModel {
        id: Set(old_device.id),
        name: Set(update.name.unwrap_or(old_device.name)),
        model: Set(update.model.unwrap_or(old_device.model)),
        category: Set(category),
        online: Set(update.online.unwrap_or(old_device.online)),
    };

    match new_device.update(&conn).await {
        Ok(result) => Ok(Json(result)),
        Err(error) => Err(AppError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Server error: '{error}'"),
        )),
    }
}

//============(delete device (DELETE))============//
pub async fn delete_device(
    State(conn): State<DatabaseConnection>,
    Query(params): Query<UpsertModel>,
) -> Result<Json<&'static str>, AppError> {
    let Some(id) = params.id else {
        return Err(AppError::new(
            StatusCode::BAD_REQUEST,
            "Enter device ID".to_owned(),
        ));
    };

    let the_device = match Entity::find_by_id(id).one(&conn).await {
        Ok(result) => result.ok_or(AppError::new(
            StatusCode::NOT_FOUND,
            "Device not found".to_owned(),
        ))?,
        Err(error) => {
            return Err(AppError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Server error: '{error}'"),
            ));
        }
    };

    match the_device.delete(&conn).await {
        Ok(_) => Ok(Json("Deleted successfully")),
        Err(error) => Err(AppError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Server error: '{error}'"),
        )),
    }
}
