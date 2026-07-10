use crate::{
    application::icon_builder_service::IconBuilderService,
    domain::icon_job::{BuildIconRequest, BuildIconResult},
    infrastructure::macos_icon_writer::MacOsIconWriter,
};

#[tauri::command]
pub fn build_macos_icon(request: BuildIconRequest) -> Result<BuildIconResult, String> {
    IconBuilderService::new(MacOsIconWriter)
        .build(request)
        .map_err(|error| error.to_string())
}
