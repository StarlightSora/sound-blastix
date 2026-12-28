use godot::{classes::FileAccess, prelude::*};
use sha2::{Digest, Sha256};

pub mod song_select_db;

#[derive(Debug, thiserror::Error)]
pub enum FileMetadataFailure {
    #[error("FileAccess::get_modified_time failed")]
    TimestampReadError,
    #[error("FileAccess::get_file_size failed")]
    FilesizeReadError,
}
impl FileMetadataFailure {
    /// # Errors
    ///
    /// if `timestamp` is zero.
    pub fn raw_timestamp_to_fallible(timestamp: u64) -> Result<u64, Self> {
        if timestamp == 0 {
            Err(Self::TimestampReadError)
        } else {
            Ok(timestamp)
        }
    }
    /// # Errors
    ///
    /// if `filesize` is negative.
    pub fn raw_filesize_to_fallible(filesize: i64) -> Result<u64, Self> {
        if filesize < 0 {
            Err(Self::FilesizeReadError)
        } else {
            Ok(filesize.cast_unsigned())
        }
    }
}

#[derive(Debug, GodotClass)]
#[class(base=RefCounted, init)]
pub struct DbAccessHelper {
    base: Base<RefCounted>,
}

#[godot_api]
impl DbAccessHelper {
    #[func]
    pub fn gstring_to_packed_byte_array(gstring: GString) -> PackedByteArray {
        let mut bytes = PackedByteArray::new();
        for byte in Sha256::digest(gstring.to_string()) {
            bytes.push(byte);
        }
        bytes
    }
    #[func]
    pub fn gstring_to_hex_gstring(gstring: GString) -> GString {
        hex::encode(Sha256::digest(gstring.to_string())).to_gstring()
    }
    #[func]
    pub fn packed_byte_array_to_hex_gstring(bytes: PackedByteArray) -> GString {
        let bytes: Vec<u8> = bytes.to_vec();
        Self::bytes_to_hex_string(&bytes).to_gstring()
    }
    #[func]
    pub fn hex_gstring_to_packed_byte_array(gstring: GString) -> PackedByteArray {
        let mut bytes = PackedByteArray::new();
        match Self::hex_string_to_bytes(gstring.to_string()) {
            Ok(source) => {
                for byte in source {
                    bytes.push(byte);
                }
                bytes
            }
            Err(err) => {
                godot_warn!("hex_string_to_bytes failed: {:?}", err);
                PackedByteArray::new()
            }
        }
    }
    pub fn str_to_sha256_bytes(str: &str) -> [u8; 32] {
        Sha256::digest(str).into()
    }
    pub fn bytes_to_hex_string(bytes: &[u8]) -> String {
        hex::encode(bytes)
    }
    /// # Errors
    ///
    /// if `hex::decode` errors.
    pub fn hex_string_to_bytes(string: String) -> Result<Vec<u8>, hex::FromHexError> {
        hex::decode(string)
    }
    /// # Errors
    ///
    /// if `FileAccess` fails to get tge `timestamp` or `filesize`.
    pub fn timestamp_filesize_from_pth(abs_pth: &GString) -> anyhow::Result<(u64, u64)> {
        let timestamp =
            FileMetadataFailure::raw_timestamp_to_fallible(FileAccess::get_modified_time(abs_pth))?;
        let filesize =
            FileMetadataFailure::raw_filesize_to_fallible(FileAccess::get_size(abs_pth))?;
        Ok((timestamp, filesize))
    }
    #[func]
    /// This does a naive linear color interpolation.
    /// Will give you a garbage color if `colors.is_empty()`.
    ///
    /// # Panics
    ///
    /// If `colors.len() > points.len()`.
    pub fn interpolate_color(
        colors: PackedColorArray,
        points: PackedFloat32Array,
        position: f32,
    ) -> Color {
        for idx in 0..points.len() {
            let pt = points[idx];
            if pt > position {
                let col = colors
                    .get(idx)
                    .expect("should be Some as long as colors.len() <= points.len()");
                if idx == 0 {
                    return col;
                }
                let last_pt = points[idx - 1];
                let last_col = colors
                    .get(idx - 1)
                    .expect("should be Some as long as colors.len() <= points.len()");
                let dilated_pos = (position - last_pt) / (pt - last_pt);
                return last_col.lerp(col, dilated_pos.into());
            }
        }
        if colors.is_empty() {
            Color::default()
        } else {
            colors[colors.len() - 1]
        }
    }
    /// This does a naive linear color interpolation.
    /// Will give you None if `colors.is_empty()`.
    /// # Panics
    ///
    /// If `colors.len() > points.len()`.
    pub fn interpolate_color_from_slices(
        colors: &[Color],
        points: &[f32],
        position: f32,
    ) -> Option<Color> {
        for idx in 0..points.len() {
            let pt = points[idx];
            if pt > position {
                let col = colors
                    .get(idx)
                    .expect("should be Some as long as colors.len() <= points.len()");
                if idx == 0 {
                    return Some(*col);
                }
                let last_pt = points[idx - 1];
                let last_col = colors
                    .get(idx - 1)
                    .expect("should be Some as long as colors.len() <= points.len()");
                let dilated_pos = (position - last_pt) / (pt - last_pt);
                return Some(last_col.lerp(*col, dilated_pos.into()));
            }
        }
        if colors.is_empty() {
            None
        } else {
            Some(colors[colors.len() - 1])
        }
    }
}
