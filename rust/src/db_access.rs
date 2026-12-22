use godot::prelude::*;
use sha2::{Digest, Sha256};

pub mod song_select_db;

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
}
