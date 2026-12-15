use super::error::Mp4Error;
use std::io::Read;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[rustfmt::skip]
pub enum BoxType {
    Ftyp, Moov, Mdat, Free, Skip, Wide, Uuid, Trak, Tkhd, Tref, 
    Edts, Elst, Mdia, Mdhd, Mvhd, Hdlr, Minf, Vmhd, Smhd, Dinf, 
    Dref, Url, Urn, Stbl, Stsd, Stts, Ctts, Stss, Stsc, Stsz, Stz2, 
    Stco, Co64, Sgpd, Sbgp, Saiz, Saio, Unknown([u8; 4]),
}
impl BoxType {
    pub fn from_bytes(bytes: [u8; 4]) -> Self {
        match &bytes {
            b"ftyp" => BoxType::Ftyp,
            b"moov" => BoxType::Moov,
            b"mdat" => BoxType::Mdat,
            b"free" => BoxType::Free,
            b"skip" => BoxType::Skip,
            b"wide" => BoxType::Wide,
            b"uuid" => BoxType::Uuid,
            b"trak" => BoxType::Trak,
            b"tkhd" => BoxType::Tkhd,
            b"tref" => BoxType::Tref,
            b"edts" => BoxType::Edts,
            b"elst" => BoxType::Elst,
            b"mdia" => BoxType::Mdia,
            b"mdhd" => BoxType::Mdhd,
            b"mvhd" => BoxType::Mvhd,
            b"hdlr" => BoxType::Hdlr,
            b"minf" => BoxType::Minf,
            b"vmhd" => BoxType::Vmhd,
            b"smhd" => BoxType::Smhd,
            b"dinf" => BoxType::Dinf,
            b"dref" => BoxType::Dref,
            b"url " => BoxType::Url,
            b"urn " => BoxType::Urn,
            b"stbl" => BoxType::Stbl,
            b"stsd" => BoxType::Stsd,
            b"stts" => BoxType::Stts,
            b"ctts" => BoxType::Ctts,
            b"stss" => BoxType::Stss,
            b"stsc" => BoxType::Stsc,
            b"stsz" => BoxType::Stsz,
            b"stz2" => BoxType::Stz2,
            b"stco" => BoxType::Stco,
            b"co64" => BoxType::Co64,
            b"sgpd" => BoxType::Sgpd,
            b"sbgp" => BoxType::Sbgp,
            b"saiz" => BoxType::Saiz,
            b"saio" => BoxType::Saio,
            _ => BoxType::Unknown(bytes),
        }
    }
}
#[derive(Debug, Clone, Copy)]
pub struct BoxHeader {
    pub size: u64,
    pub box_type: BoxType,
    pub large_size: bool,
    pub uuid: Option<[u8; 16]>,
}
impl BoxHeader {
    pub fn read<R: Read>(reader: &mut R) -> Result<Self, Mp4Error> {
        let mut buf = [0u8; 8];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut size = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as u64;
        let box_type = BoxType::from_bytes([buf[4], buf[5], buf[6], buf[7]]);
        let mut large_size = false;
        if size == 1 {
            let mut ext = [0u8; 8];
            reader.read_exact(&mut ext).map_err(Mp4Error::Io)?;
            size = u64::from_be_bytes(ext);
            large_size = true;
        } else if size == 0 {
            size = 0;
        }
        let uuid = if box_type == BoxType::Uuid {
            let mut u = [0u8; 16];
            reader.read_exact(&mut u).map_err(Mp4Error::Io)?;
            Some(u)
        } else {
            None
        };
        Ok(Self { size, box_type, large_size, uuid })
    }
    pub fn header_len(&self) -> u64 {
        let mut len = 8;
        if self.large_size {
            len += 8;
        }
        if self.uuid.is_some() {
            len += 16;
        }
        len
    }
}
