use crate::domain::icon_job::{BuildIconRequest, BuildIconResult, IconBuildError};

pub trait IconWriter {
    fn write(&self, request: &BuildIconRequest) -> Result<BuildIconResult, IconBuildError>;
}
