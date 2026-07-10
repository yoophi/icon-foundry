use crate::{
    domain::icon_job::{BuildIconRequest, BuildIconResult, IconBuildError, is_supported_image},
    ports::icon_writer::IconWriter,
};

pub struct IconBuilderService<W> {
    writer: W,
}

impl<W: IconWriter> IconBuilderService<W> {
    pub fn new(writer: W) -> Self {
        Self { writer }
    }

    pub fn build(&self, request: BuildIconRequest) -> Result<BuildIconResult, IconBuildError> {
        let request = request.validate()?;
        if !request.source_path.is_file() {
            return Err(IconBuildError::MissingSource(request.source_path));
        }
        if !request.output_dir.is_dir() {
            return Err(IconBuildError::MissingOutputDirectory(request.output_dir));
        }
        if !is_supported_image(&request.source_path) {
            return Err(IconBuildError::UnsupportedFormat);
        }
        self.writer.write(&request)
    }
}
