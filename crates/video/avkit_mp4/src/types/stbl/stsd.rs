use super::super::error::Mp4Error;
use super::super::header::{BoxHeader, BoxType};
use super::super::reader::*;
use super::codec::*;
use std::io::{Read, Seek};
#[derive(Debug, Clone)]
pub struct StsdBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<SampleEntry>,
}
#[derive(Debug, Clone)]
pub enum SampleEntry {
    Avc1 { data_reference_index: u16, width: u16, height: u16, horizresolution: u32, vertresolution: u32, frame_count: u16, compressorname: String, depth: u16, avcc: Option<AvcCBox> },
    Hev1 { data_reference_index: u16, width: u16, height: u16, hvc_c: Option<HvcCBox> },
    Mp4a { data_reference_index: u16, channel_count: u16, sample_size: u16, sample_rate: u32, esds: Option<EsdsBox> },
    Unknown { format: [u8; 4], data: Vec<u8> },
}
impl StsdBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let mut head = [0u8; 8];
        reader.read_exact(&mut head).map_err(Mp4Error::Io)?;
        let version = head[0];
        let flags = ((head[1] as u32) << 16) | ((head[2] as u32) << 8) | head[3] as u32;
        let entry_count = u32::from_be_bytes([head[4], head[5], head[6], head[7]]);
        let mut entries = Vec::new();
        let end = start + size;
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let entry_size = h.size.saturating_sub(h.header_len());
            let format = match h.box_type {
                BoxType::Unknown(b) => b,
                _ => [0; 4],
            };
            let mut data = vec![0u8; entry_size as usize];
            reader.read_exact(&mut data).map_err(Mp4Error::Io)?;
            match &format {
                b"avc1" => {
                    let entry = parse_avc1(&data)?;
                    entries.push(entry);
                }
                b"hev1" | b"hvc1" => {
                    let entry = parse_hev1(&format, &data)?;
                    entries.push(entry);
                }
                b"mp4a" => {
                    let entry = parse_mp4a(&data)?;
                    entries.push(entry);
                }
                _ => entries.push(SampleEntry::Unknown { format, data }),
            }
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
fn parse_avc1(data: &[u8]) -> Result<SampleEntry, Mp4Error> {
    let mut cur = std::io::Cursor::new(data);
    let _reserved = [read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?];
    let data_reference_index = read_u16(&mut cur)?;
    let _pre_defined = read_u16(&mut cur)?;
    let _reserved2 = read_u16(&mut cur)?;
    let _pre_defined2 = [read_u32(&mut cur)?, read_u32(&mut cur)?, read_u32(&mut cur)?];
    let width = read_u16(&mut cur)?;
    let height = read_u16(&mut cur)?;
    let horizresolution = read_u32(&mut cur)?;
    let vertresolution = read_u32(&mut cur)?;
    let _reserved3 = read_u32(&mut cur)?;
    let frame_count = read_u16(&mut cur)?;
    let mut compressorname_bytes = [0u8; 32];
    cur.read_exact(&mut compressorname_bytes).map_err(Mp4Error::Io)?;
    let compressorname = String::from_utf8_lossy(&compressorname_bytes).trim_end_matches('\0').to_string();
    let depth = read_u16(&mut cur)?;
    let _pre_defined3 = read_i16(&mut cur)?;
    let mut avcc = None;
    let remaining = data.len().saturating_sub(cur.position() as usize);
    if remaining >= 8 {
        let mut sub = std::io::Cursor::new(&data[cur.position() as usize..]);
        while let Ok(h) = BoxHeader::read(&mut sub) {
            let sub_size = h.size.saturating_sub(h.header_len());
            let mut sub_data = vec![0u8; sub_size as usize];
            if sub.read_exact(&mut sub_data).is_err() {
                break;
            }
            if let BoxType::Unknown(b) = h.box_type {
                if &b == b"avcC" {
                    avcc = Some(AvcCBox::parse(&sub_data)?);
                }
            }
            if sub.position() as usize >= remaining {
                break;
            }
        }
    }
    Ok(SampleEntry::Avc1 { data_reference_index, width, height, horizresolution, vertresolution, frame_count, compressorname, depth, avcc })
}
fn parse_hev1(format: &[u8; 4], data: &[u8]) -> Result<SampleEntry, Mp4Error> {
    let mut cur = std::io::Cursor::new(data);
    let _reserved = [read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?];
    let data_reference_index = read_u16(&mut cur)?;
    let _pre_defined = read_u16(&mut cur)?;
    let _reserved2 = read_u16(&mut cur)?;
    let _pre_defined2 = [read_u32(&mut cur)?, read_u32(&mut cur)?, read_u32(&mut cur)?];
    let width = read_u16(&mut cur)?;
    let height = read_u16(&mut cur)?;
    let _horizresolution = read_u32(&mut cur)?;
    let _vertresolution = read_u32(&mut cur)?;
    let _reserved3 = read_u32(&mut cur)?;
    let _frame_count = read_u16(&mut cur)?;
    let mut compressorname_bytes = [0u8; 32];
    cur.read_exact(&mut compressorname_bytes).map_err(Mp4Error::Io)?;
    let _depth = read_u16(&mut cur)?;
    let _pre_defined3 = read_i16(&mut cur)?;
    let mut hvc_c = None;
    let remaining = data.len().saturating_sub(cur.position() as usize);
    if remaining >= 8 {
        let mut sub = std::io::Cursor::new(&data[cur.position() as usize..]);
        while let Ok(h) = BoxHeader::read(&mut sub) {
            let sub_size = h.size.saturating_sub(h.header_len());
            let mut sub_data = vec![0u8; sub_size as usize];
            if sub.read_exact(&mut sub_data).is_err() {
                break;
            }
            if let BoxType::Unknown(b) = h.box_type {
                if &b == b"hvcC" {
                    hvc_c = Some(HvcCBox::parse(&sub_data)?);
                }
            }
            if sub.position() as usize >= remaining {
                break;
            }
        }
    }
    let _ = format;
    Ok(SampleEntry::Hev1 { data_reference_index, width, height, hvc_c })
}
fn parse_mp4a(data: &[u8]) -> Result<SampleEntry, Mp4Error> {
    let mut cur = std::io::Cursor::new(data);
    let _reserved = [read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?, read_u8(&mut cur)?];
    let data_reference_index = read_u16(&mut cur)?;
    let _reserved2 = [read_u32(&mut cur)?, read_u32(&mut cur)?];
    let channel_count = read_u16(&mut cur)?;
    let sample_size = read_u16(&mut cur)?;
    let _pre_defined = read_u16(&mut cur)?;
    let _reserved3 = read_u16(&mut cur)?;
    let sample_rate = read_u32(&mut cur)? >> 16;
    let mut esds = None;
    let remaining = data.len().saturating_sub(cur.position() as usize);
    if remaining >= 8 {
        let mut sub = std::io::Cursor::new(&data[cur.position() as usize..]);
        while let Ok(h) = BoxHeader::read(&mut sub) {
            let sub_size = h.size.saturating_sub(h.header_len());
            let mut sub_data = vec![0u8; sub_size as usize];
            if sub.read_exact(&mut sub_data).is_err() {
                break;
            }
            if let BoxType::Unknown(b) = h.box_type {
                if &b == b"esds" {
                    esds = EsdsBox::parse(&sub_data)?;
                }
            }
            if sub.position() as usize >= remaining {
                break;
            }
        }
    }
    Ok(SampleEntry::Mp4a { data_reference_index, channel_count, sample_size, sample_rate, esds })
}
