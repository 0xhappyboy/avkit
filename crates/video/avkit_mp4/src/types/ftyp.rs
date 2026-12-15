use super::error::Mp4Error;
use std::io::Read;
#[derive(Debug, Clone)]
pub struct FtypBox {
    pub major_brand: [u8; 4],
    pub minor_version: u32,
    pub compatible_brands: Vec<[u8; 4]>,
}
impl FtypBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        if buf.len() < 8 {
            return Err(Mp4Error::InvalidBox);
        }
        let major_brand = [buf[0], buf[1], buf[2], buf[3]];
        let minor_version = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
        let mut compatible_brands = Vec::new();
        let mut i = 8;
        while i + 4 <= buf.len() {
            compatible_brands.push([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
            i += 4;
        }
        Ok(Self { major_brand, minor_version, compatible_brands })
    }
}
