use super::error::Mp4Error;
use std::io::Read;
pub(crate) fn read_u8<R: Read>(reader: &mut R) -> Result<u8, Mp4Error> {
    let mut b = [0u8; 1];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(b[0])
}
pub(crate) fn read_u16<R: Read>(reader: &mut R) -> Result<u16, Mp4Error> {
    let mut b = [0u8; 2];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(u16::from_be_bytes(b))
}
pub(crate) fn read_i16<R: Read>(reader: &mut R) -> Result<i16, Mp4Error> {
    let mut b = [0u8; 2];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(i16::from_be_bytes(b))
}
pub(crate) fn read_u24<R: Read>(reader: &mut R) -> Result<u32, Mp4Error> {
    let mut b = [0u8; 3];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32)
}
pub(crate) fn read_u32<R: Read>(reader: &mut R) -> Result<u32, Mp4Error> {
    let mut b = [0u8; 4];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(u32::from_be_bytes(b))
}
pub(crate) fn read_i32<R: Read>(reader: &mut R) -> Result<i32, Mp4Error> {
    let mut b = [0u8; 4];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(i32::from_be_bytes(b))
}
pub(crate) fn read_u64<R: Read>(reader: &mut R) -> Result<u64, Mp4Error> {
    let mut b = [0u8; 8];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(u64::from_be_bytes(b))
}
pub(crate) fn read_i64<R: Read>(reader: &mut R) -> Result<i64, Mp4Error> {
    let mut b = [0u8; 8];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(i64::from_be_bytes(b))
}
