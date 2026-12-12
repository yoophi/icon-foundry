#[cfg(target_os = "macos")]
use std::process::Command;
use std::{fs, path::Path};

use image::{
    DynamicImage, GenericImageView, ImageFormat, Rgba, RgbaImage,
    imageops::{FilterType, crop_imm, overlay, resize},
};

use crate::{
    domain::icon_job::{
        BuildIconRequest, BuildIconResult, CONTENT_OFFSET, CONTENT_SIZE, CORNER_RADIUS,
        IconBuildError, MASTER_SIZE,
    },
    ports::icon_writer::IconWriter,
};

pub struct MacOsIconWriter;

const ICON_FILES: [(&str, u32); 10] = [
    ("icon_16x16.png", 16),
    ("icon_16x16@2x.png", 32),
    ("icon_32x32.png", 32),
    ("icon_32x32@2x.png", 64),
    ("icon_128x128.png", 128),
    ("icon_128x128@2x.png", 256),
    ("icon_256x256.png", 256),
    ("icon_256x256@2x.png", 512),
    ("icon_512x512.png", 512),
    ("icon_512x512@2x.png", 1024),
];

impl IconWriter for MacOsIconWriter {
    fn write(&self, request: &BuildIconRequest) -> Result<BuildIconResult, IconBuildError> {
        let source = image::open(&request.source_path)
            .map_err(|error| IconBuildError::Decode(error.to_string()))?;
        let master = make_master_icon(&source);
        let iconset_path = request.iconset_path();
        let icns_path = request.icns_path();

        prepare_output(&iconset_path, &icns_path)?;
        for (filename, size) in ICON_FILES {
            write_variant(&master, &iconset_path.join(filename), size)?;
        }
        write_icns(&iconset_path, &icns_path)?;

        Ok(BuildIconResult {
            icns_path,
            iconset_path,
            generated_files: ICON_FILES.len() + 1,
        })
    }
}

fn make_master_icon(source: &DynamicImage) -> RgbaImage {
    let (width, height) = source.dimensions();
    let crop_size = width.min(height);
    let crop_x = (width - crop_size) / 2;
    let crop_y = (height - crop_size) / 2;
    let square = crop_imm(source, crop_x, crop_y, crop_size, crop_size).to_image();
    let mut content = resize(&square, CONTENT_SIZE, CONTENT_SIZE, FilterType::Lanczos3);
    apply_rounded_mask(&mut content, CORNER_RADIUS);

    let mut master = RgbaImage::from_pixel(MASTER_SIZE, MASTER_SIZE, Rgba([0, 0, 0, 0]));
    overlay(
        &mut master,
        &content,
        i64::from(CONTENT_OFFSET),
        i64::from(CONTENT_OFFSET),
    );
    master
}

fn apply_rounded_mask(image: &mut RgbaImage, radius: f32) {
    let size = image.width() as f32;
    let half = size / 2.0;
    let inner = half - radius;

    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let px = ((x as f32 + 0.5) - half).abs() - inner;
        let py = ((y as f32 + 0.5) - half).abs() - inner;
        let outside = px.max(0.0).hypot(py.max(0.0));
        let inside = px.max(py).min(0.0);
        let distance = outside + inside - radius;
        let coverage = (0.5 - distance).clamp(0.0, 1.0);
        pixel.0[3] = ((pixel.0[3] as f32) * coverage).round() as u8;
    }
}

fn prepare_output(iconset_path: &Path, icns_path: &Path) -> Result<(), IconBuildError> {
    if iconset_path.exists() {
        fs::remove_dir_all(iconset_path)
            .map_err(|error| IconBuildError::Write(error.to_string()))?;
    }
    if icns_path.exists() {
        fs::remove_file(icns_path).map_err(|error| IconBuildError::Write(error.to_string()))?;
    }
    fs::create_dir_all(iconset_path).map_err(|error| IconBuildError::Write(error.to_string()))
}

fn write_variant(master: &RgbaImage, path: &Path, size: u32) -> Result<(), IconBuildError> {
    let variant = resize(master, size, size, FilterType::Lanczos3);
    variant
        .save_with_format(path, ImageFormat::Png)
        .map_err(|error| IconBuildError::Write(error.to_string()))
}

#[cfg(target_os = "macos")]
fn write_icns(iconset_path: &Path, icns_path: &Path) -> Result<(), IconBuildError> {
    let output = Command::new("/usr/bin/iconutil")
        .args(["-c", "icns"])
        .arg(iconset_path)
        .arg("-o")
        .arg(icns_path)
        .output()
        .map_err(|error| IconBuildError::IconUtil(error.to_string()))?;

    if output.status.success() {
        Ok(())
    } else {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(IconBuildError::IconUtil(if message.is_empty() {
            format!("iconutil exited with {}", output.status)
        } else {
            message
        }))
    }
}

// Modern ICNS elements contain PNG data. Both the container and each element
// include their own eight-byte header in the big-endian length.
#[cfg(not(target_os = "macos"))]
fn write_icns(iconset_path: &Path, icns_path: &Path) -> Result<(), IconBuildError> {
    const TYPES: [&[u8; 4]; ICON_FILES.len()] = [
        b"icp4", b"ic11", b"icp5", b"ic12", b"ic07", b"ic13", b"ic08", b"ic14", b"ic09", b"ic10",
    ];
    let mut data = b"icns\0\0\0\0".to_vec();
    for ((name, _), kind) in ICON_FILES.iter().zip(TYPES) {
        let png = fs::read(iconset_path.join(name))
            .map_err(|error| IconBuildError::Write(error.to_string()))?;
        data.extend(kind);
        data.extend(((png.len() + 8) as u32).to_be_bytes());
        data.extend(png);
    }
    let size = data.len() as u32;
    data[4..8].copy_from_slice(&size.to_be_bytes());
    fs::write(icns_path, data).map_err(|error| IconBuildError::Write(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::icon_job::BuildIconRequest;

    #[test]
    fn master_icon_has_transparent_margin_and_opaque_center() {
        let source =
            DynamicImage::ImageRgba8(RgbaImage::from_pixel(1200, 800, Rgba([220, 80, 30, 255])));
        let master = make_master_icon(&source);

        assert_eq!(master.dimensions(), (MASTER_SIZE, MASTER_SIZE));
        assert_eq!(master.get_pixel(0, 0).0[3], 0);
        assert_eq!(master.get_pixel(MASTER_SIZE / 2, MASTER_SIZE / 2).0[3], 255);
        assert_eq!(master.get_pixel(CONTENT_OFFSET, CONTENT_OFFSET).0[3], 0);
    }

    #[test]
    fn writes_a_valid_icns_and_iconset() {
        let temp = tempfile::tempdir().unwrap();
        let source_path = temp.path().join("source.png");
        RgbaImage::from_pixel(1200, 800, Rgba([40, 160, 220, 255]))
            .save(&source_path)
            .unwrap();
        let request = BuildIconRequest {
            source_path,
            output_dir: temp.path().to_path_buf(),
            output_name: "Sample Icon".into(),
        };

        let result = MacOsIconWriter.write(&request).unwrap();

        assert!(result.icns_path.is_file());
        assert!(result.iconset_path.join("icon_512x512@2x.png").is_file());
        assert_eq!(result.generated_files, 11);
        let data = fs::read(result.icns_path).unwrap();
        assert_eq!(&data[..4], b"icns");
        assert_eq!(
            u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize,
            data.len()
        );
        let mut pos = 8;
        let mut master = false;
        while pos < data.len() {
            let len = u32::from_be_bytes(data[pos + 4..pos + 8].try_into().unwrap()) as usize;
            assert!(len > 8 && pos + len <= data.len());
            if &data[pos..pos + 4] == b"ic10" {
                let png = image::load_from_memory(&data[pos + 8..pos + len]).unwrap();
                assert_eq!(png.dimensions(), (1024, 1024));
                master = true;
            }
            pos += len;
        }
        assert!(master);
    }
}
