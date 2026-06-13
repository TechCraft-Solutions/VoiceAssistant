/* models */

#[derive(Debug, Clone)]
pub enum CrudOperation {
  Get,
  GetAll,
  Create,
  Update,
  Delete,
}

#[macro_export]
macro_rules! crud_route {
  ($route:ident, $service:expr, $table:expr, $operation:expr) => {
    #[tauri::command]
    pub async fn $route(
      state: tauri::State<'_, crate::AppState>,
      id: Option<String>,
      data: Option<Value>,
    ) -> Result<Response<Value>, String> {
      let logger = state.logger.clone();
      let service = state.$service.lock().await;

      match $operation {
        CrudOperation::Get => {
          if let Some(id) = id {
            logger.debug(&format!("Route: Getting {} by id {}", $table, id));
            match service.get_by_id(&id).await {
              Ok(result) => {
                logger.success(&format!("Route: {} retrieved successfully", $table));
                Ok(Response::success(format!("{} retrieved", $table), result))
              }
              Err(e) => {
                logger.error(&format!("Route: Failed to get {} - {}", $table, e));
                Ok(Response::error(e, Value::Null))
              }
            }
          } else {
            Ok(Response::error(
              "ID required for get operation".to_string(),
              Value::Null,
            ))
          }
        }
        CrudOperation::GetAll => {
          logger.debug(&format!("Route: Getting all {} ", $table));
          match service.get_all().await {
            Ok(items) => {
              logger.success(&format!("Route: Retrieved {} {} ", items.len(), $table));
              Ok(Response::success(
                format!("All {} retrieved", $table),
                items,
              ))
            }
            Err(e) => {
              logger.error(&format!("Route: Failed to get all {} - {}", $table, e));
              Ok(Response::error(e, Value::Null))
            }
          }
        }
        CrudOperation::Create => {
          if let Some(data) = data {
            logger.debug(&format!("Route: Creating {} ", $table));
            match service.create(data).await {
              Ok(result) => {
                logger.success(&format!("Route: {} created successfully", $table));
                Ok(Response::success(format!("{} created", $table), result))
              }
              Err(e) => {
                logger.error(&format!("Route: Failed to create {} - {}", $table, e));
                Ok(Response::error(e, Value::Null))
              }
            }
          } else {
            Ok(Response::error(
              "Data required for create operation".to_string(),
              Value::Null,
            ))
          }
        }
        CrudOperation::Update => {
          if let (Some(id), Some(data)) = (id, data) {
            logger.debug(&format!("Route: Updating {} {} ", $table, id));
            match service.update(&id, data).await {
              Ok(result) => {
                logger.success(&format!("Route: {} {} updated", $table, id));
                Ok(Response::success(format!("{} updated", $table), result))
              }
              Err(e) => {
                logger.error(&format!("Route: Failed to update {} - {}", $table, e));
                Ok(Response::error(e, Value::Null))
              }
            }
          } else {
            Ok(Response::error(
              "ID and data required for update operation".to_string(),
              Value::Null,
            ))
          }
        }
        CrudOperation::Delete => {
          if let Some(id) = id {
            logger.debug(&format!("Route: Deleting {} {} ", $table, id));
            match service.delete(&id).await {
              Ok(_) => {
                logger.success(&format!("Route: {} {} deleted", $table, id));
                Ok(Response::success(
                  format!("{} deleted", $table),
                  Value::Null,
                ))
              }
              Err(e) => {
                logger.error(&format!("Route: Failed to delete {} - {}", $table, e));
                Ok(Response::error(e, Value::Null))
              }
            }
          } else {
            Ok(Response::error(
              "ID required for delete operation".to_string(),
              Value::Null,
            ))
          }
        }
      }
    }
  };
}

#[macro_export]
macro_rules! crud_routes {
  ($service:expr, $table:expr) => {
    crud_route!(get_entity, $service, $table, CrudOperation::Get);
    crud_route!(get_entities, $service, $table, CrudOperation::GetAll);
    crud_route!(create_entity, $service, $table, CrudOperation::Create);
    crud_route!(update_entity, $service, $table, CrudOperation::Update);
    crud_route!(delete_entity, $service, $table, CrudOperation::Delete);
  };
}
