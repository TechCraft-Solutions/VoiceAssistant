#[macro_export]
macro_rules! impl_state_command {
  ($name:ident, $state_field:ident, $response_type:ty) => {
    #[tauri::command]
    pub async fn $name(state: State<'_, AppState>) -> Result<Response<$response_type>, String> {
      let service = state.$state_field.service.lock().await;
      let result = service.$name().await;
      Ok(Response::new(Status::Success, format!("{} completed", stringify!($name)), result))
    }
  };
}

#[macro_export]
macro_rules! impl_state_command_with_data {
  ($name:ident, $state_field:ident, $data_type:ty, $response_type:ty) => {
    #[tauri::command]
    pub async fn $name(
      state: State<'_, AppState>,
      data: $data_type,
    ) -> Result<Response<$response_type>, String> {
      let service = state.$state_field.service.lock().await;
      let result = service.$name(data).await;
      Ok(Response::new(Status::Success, format!("{} completed", stringify!($name)), result))
    }
  };
}

#[macro_export]
macro_rules! impl_settings_command {
  ($name:ident) => {
    #[tauri::command]
    pub async fn $name(state: State<'_, AppState>) -> Result<Response<SettingsModel>, String> {
      let service = state.settings_state.service.clone();
      Ok(service.$name().await)
    }
  };
}

#[macro_export]
macro_rules! impl_settings_command_with_data {
  ($name:ident, $data_type:ty) => {
    #[tauri::command]
    pub async fn $name(
      state: State<'_, AppState>,
      data: $data_type,
    ) -> Result<Response<()>, String> {
      let service = state.settings_state.service.clone();
      Ok(service.$name(data).await)
    }
  };
}

#[macro_export]
macro_rules! impl_command_route {
  ($name:ident, $store_field:ident, $data_type:ty) => {
    #[tauri::command]
    pub async fn $name(
      state: State<'_, AppState>,
      data: $data_type,
    ) -> Result<Response<()>, String> {
      let service = state.$store_field.service.lock().await;
      service.$name(data.clone()).await?;
      let message = format!("Successfully processed {}", stringify!($name));
      Ok(Response::new(Status::Success, message, ()))
    }
  };
}

#[macro_export]
macro_rules! impl_command_route_no_data {
  ($name:ident, $store_field:ident, $response_type:ty) => {
    #[tauri::command]
    pub async fn $name(state: State<'_, AppState>) -> Result<Response<$response_type>, String> {
      let service = state.$store_field.service.lock().await;
      let result = service.$name().await;
      Ok(Response::new(Status::Success, format!("{} completed", stringify!($name)), result))
    }
  };
}
