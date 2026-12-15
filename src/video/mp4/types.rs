use std::fmt;
use std::io::{Read, Seek, SeekFrom};
#[derive(Debug)]
pub enum Mp4Error {
    Io(std::io::Error),
    InvalidBox,
    MissingMoov,
    MissingStbl,
    UnsupportedCodec,
    InvalidData,
}
impl fmt::Display for Mp4Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mp4Error::Io(e) => write!(f, "IO error: {e}"),
            Mp4Error::InvalidBox => write!(f, "invalid MP4 box"),
            Mp4Error::MissingMoov => write!(f, "missing moov box"),
            Mp4Error::MissingStbl => write!(f, "missing stbl box"),
            Mp4Error::UnsupportedCodec => write!(f, "unsupported codec"),
            Mp4Error::InvalidData => write!(f, "invalid data"),
        }
    }
}
impl std::error::Error for Mp4Error {}
impl From<std::io::Error> for Mp4Error {
    fn from(e: std::io::Error) -> Self {
        Mp4Error::Io(e)
    }
}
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
#[derive(Debug, Clone)]
pub struct MvhdBox {
    pub version: u8,
    pub flags: u32,
    pub creation_time: u64,
    pub modification_time: u64,
    pub timescale: u32,
    pub duration: u64,
    pub rate: u32,
    pub volume: u16,
    pub reserved: u16,
    pub matrix: [u32; 9],
    pub pre_defined: [u32; 6],
    pub next_track_id: u32,
}
impl MvhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let (creation_time, modification_time, timescale, duration) = if version == 1 { (read_u64(&mut cur)?, read_u64(&mut cur)?, read_u32(&mut cur)?, read_u64(&mut cur)?) } else { (read_u32(&mut cur)? as u64, read_u32(&mut cur)? as u64, read_u32(&mut cur)?, read_u32(&mut cur)? as u64) };
        let rate = read_u32(&mut cur)?;
        let volume = read_u16(&mut cur)?;
        let reserved = read_u16(&mut cur)?;
        let mut matrix = [0u32; 9];
        for m in &mut matrix {
            *m = read_u32(&mut cur)?;
        }
        let mut pre_defined = [0u32; 6];
        for p in &mut pre_defined {
            *p = read_u32(&mut cur)?;
        }
        let next_track_id = read_u32(&mut cur)?;
        Ok(Self { version, flags, creation_time, modification_time, timescale, duration, rate, volume, reserved, matrix, pre_defined, next_track_id })
    }
}
#[derive(Debug, Clone)]
pub struct TkhdBox {
    pub version: u8,
    pub flags: u32,
    pub creation_time: u64,
    pub modification_time: u64,
    pub track_id: u32,
    pub reserved: u32,
    pub duration: u64,
    pub reserved2: [u32; 2],
    pub layer: i16,
    pub alternate_group: i16,
    pub volume: i16,
    pub reserved3: u16,
    pub matrix: [u32; 9],
    pub width: u32,
    pub height: u32,
}
impl TkhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let (creation_time, modification_time, track_id, reserved, duration) = if version == 1 { (read_u64(&mut cur)?, read_u64(&mut cur)?, read_u32(&mut cur)?, read_u32(&mut cur)?, read_u64(&mut cur)?) } else { (read_u32(&mut cur)? as u64, read_u32(&mut cur)? as u64, read_u32(&mut cur)?, read_u32(&mut cur)?, read_u32(&mut cur)? as u64) };
        let reserved2 = [read_u32(&mut cur)?, read_u32(&mut cur)?];
        let layer = read_i16(&mut cur)?;
        let alternate_group = read_i16(&mut cur)?;
        let volume = read_i16(&mut cur)?;
        let reserved3 = read_u16(&mut cur)?;
        let mut matrix = [0u32; 9];
        for m in &mut matrix {
            *m = read_u32(&mut cur)?;
        }
        let width = read_u32(&mut cur)?;
        let height = read_u32(&mut cur)?;
        Ok(Self { version, flags, creation_time, modification_time, track_id, reserved, duration, reserved2, layer, alternate_group, volume, reserved3, matrix, width, height })
    }
}
#[derive(Debug, Clone)]
pub struct MdhdBox {
    pub version: u8,
    pub flags: u32,
    pub creation_time: u64,
    pub modification_time: u64,
    pub timescale: u32,
    pub duration: u64,
    pub language: u16,
    pub pre_defined: u16,
}
impl MdhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let (creation_time, modification_time, timescale, duration) = if version == 1 { (read_u64(&mut cur)?, read_u64(&mut cur)?, read_u32(&mut cur)?, read_u64(&mut cur)?) } else { (read_u32(&mut cur)? as u64, read_u32(&mut cur)? as u64, read_u32(&mut cur)?, read_u32(&mut cur)? as u64) };
        let language = read_u16(&mut cur)?;
        let pre_defined = read_u16(&mut cur)?;
        Ok(Self { version, flags, creation_time, modification_time, timescale, duration, language, pre_defined })
    }
}
#[derive(Debug, Clone)]
pub struct HdlrBox {
    pub version: u8,
    pub flags: u32,
    pub pre_defined: u32,
    pub handler_type: [u8; 4],
    pub reserved: [u32; 3],
    pub name: String,
}
impl HdlrBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let pre_defined = read_u32(&mut cur)?;
        let mut handler_type = [0u8; 4];
        cur.read_exact(&mut handler_type).map_err(Mp4Error::Io)?;
        let mut reserved = [0u32; 3];
        for r in &mut reserved {
            *r = read_u32(&mut cur)?;
        }
        let remaining = buf.len().saturating_sub(cur.position() as usize);
        let mut name_bytes = vec![0u8; remaining];
        if remaining > 0 {
            cur.read_exact(&mut name_bytes).map_err(Mp4Error::Io)?;
        }
        let name = String::from_utf8_lossy(&name_bytes).trim_end_matches('\0').to_string();
        Ok(Self { version, flags, pre_defined, handler_type, reserved, name })
    }
}
#[derive(Debug, Clone)]
pub struct VmhdBox {
    pub version: u8,
    pub flags: u32,
    pub graphics_mode: u16,
    pub op_color: [u16; 3],
}
impl VmhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let graphics_mode = read_u16(&mut cur)?;
        let op_color = [read_u16(&mut cur)?, read_u16(&mut cur)?, read_u16(&mut cur)?];
        Ok(Self { version, flags, graphics_mode, op_color })
    }
}
#[derive(Debug, Clone)]
pub struct SmhdBox {
    pub version: u8,
    pub flags: u32,
    pub balance: i16,
    pub reserved: u16,
}
impl SmhdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let balance = read_i16(&mut cur)?;
        let reserved = read_u16(&mut cur)?;
        Ok(Self { version, flags, balance, reserved })
    }
}
#[derive(Debug, Clone)]
pub struct DrefBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<DataEntry>,
}
#[derive(Debug, Clone)]
pub enum DataEntry {
    Url { flags: u32, location: String },
    Urn { flags: u32, name: String, location: String },
    Unknown { box_type: [u8; 4], data: Vec<u8> },
}
impl DrefBox {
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
            let mut data = vec![0u8; entry_size as usize];
            reader.read_exact(&mut data).map_err(Mp4Error::Io)?;
            match h.box_type {
                BoxType::Url => {
                    let mut cur = std::io::Cursor::new(&data);
                    let vf = cur.read_exact(&mut [0u8; 4]).map(|_| {
                        let mut b = [0u8; 4];
                        cur.set_position(0);
                        let _ = cur.read_exact(&mut b);
                        ((b[0] as u32) << 24) | ((b[1] as u32) << 16) | ((b[2] as u32) << 8) | b[3] as u32
                    })?;
                    let loc_bytes = &data[4..];
                    let location = String::from_utf8_lossy(loc_bytes).trim_end_matches('\0').to_string();
                    entries.push(DataEntry::Url { flags: vf, location });
                }
                BoxType::Urn => {
                    entries.push(DataEntry::Urn { flags: 0, name: String::new(), location: String::new() });
                }
                other => entries.push(DataEntry::Unknown {
                    box_type: match other {
                        BoxType::Unknown(b) => b,
                        _ => [0; 4],
                    },
                    data,
                }),
            }
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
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
#[derive(Debug, Clone)]
pub struct AvcCBox {
    pub configuration_version: u8,
    pub avc_profile_indication: u8,
    pub profile_compatibility: u8,
    pub avc_level_indication: u8,
    pub length_size_minus_one: u8,
    pub num_of_sequence_parameter_sets: u8,
    pub sps: Vec<Vec<u8>>,
    pub num_of_picture_parameter_sets: u8,
    pub pps: Vec<Vec<u8>>,
    pub high_profile_fields: Option<AvcCHighProfile>,
}
#[derive(Debug, Clone)]
pub struct AvcCHighProfile {
    pub chroma_format: u8,
    pub bit_depth_luma_minus8: u8,
    pub bit_depth_chroma_minus8: u8,
    pub num_of_sequence_parameter_set_ext: u8,
}
impl AvcCBox {
    pub fn parse(data: &[u8]) -> Result<Self, Mp4Error> {
        let mut cur = std::io::Cursor::new(data);
        let configuration_version = read_u8(&mut cur)?;
        let avc_profile_indication = read_u8(&mut cur)?;
        let profile_compatibility = read_u8(&mut cur)?;
        let avc_level_indication = read_u8(&mut cur)?;
        let length_size_minus_one = read_u8(&mut cur)? & 0x3;
        let num_of_sequence_parameter_sets = read_u8(&mut cur)? & 0x1F;
        let mut sps = Vec::new();
        for _ in 0..num_of_sequence_parameter_sets {
            let len = read_u16(&mut cur)? as usize;
            let mut buf = vec![0u8; len];
            cur.read_exact(&mut buf).map_err(Mp4Error::Io)?;
            sps.push(buf);
        }
        let num_of_picture_parameter_sets = read_u8(&mut cur)?;
        let mut pps = Vec::new();
        for _ in 0..num_of_picture_parameter_sets {
            let len = read_u16(&mut cur)? as usize;
            let mut buf = vec![0u8; len];
            cur.read_exact(&mut buf).map_err(Mp4Error::Io)?;
            pps.push(buf);
        }
        let high_profile_fields = if avc_profile_indication == 100 || avc_profile_indication == 110 || avc_profile_indication == 122 || avc_profile_indication == 144 {
            let chroma_format = read_u8(&mut cur)? & 0x3;
            let bit_depth_luma_minus8 = read_u8(&mut cur)? & 0x7;
            let bit_depth_chroma_minus8 = read_u8(&mut cur)? & 0x7;
            let num_of_sequence_parameter_set_ext = read_u8(&mut cur)?;
            Some(AvcCHighProfile { chroma_format, bit_depth_luma_minus8, bit_depth_chroma_minus8, num_of_sequence_parameter_set_ext })
        } else {
            None
        };
        Ok(Self { configuration_version, avc_profile_indication, profile_compatibility, avc_level_indication, length_size_minus_one, num_of_sequence_parameter_sets, sps, num_of_picture_parameter_sets, pps, high_profile_fields })
    }
}
#[derive(Debug, Clone)]
pub struct HvcCBox {
    pub configuration_version: u8,
    pub general_profile_space: u8,
    pub general_tier_flag: u8,
    pub general_profile_idc: u8,
    pub general_profile_compatibility_flags: u32,
    pub general_constraint_indicator_flags: [u8; 6],
    pub general_level_idc: u8,
    pub min_spatial_segmentation_idc: u16,
    pub parallelism_type: u8,
    pub chroma_format_idc: u8,
    pub bit_depth_luma_minus8: u8,
    pub bit_depth_chroma_minus8: u8,
    pub avg_frame_rate: u16,
    pub constant_frame_rate: u8,
    pub num_temporal_layers: u8,
    pub temporal_id_nested: u8,
    pub length_size_minus_one: u8,
    pub num_of_arrays: u8,
    pub arrays: Vec<HvcCArray>,
}
#[derive(Debug, Clone)]
pub struct HvcCArray {
    pub array_completeness: u8,
    pub nal_unit_type: u8,
    pub num_nalus: u16,
    pub nalus: Vec<Vec<u8>>,
}
impl HvcCBox {
    pub fn parse(data: &[u8]) -> Result<Self, Mp4Error> {
        let mut cur = std::io::Cursor::new(data);
        let configuration_version = read_u8(&mut cur)?;
        let b1 = read_u8(&mut cur)?;
        let general_profile_space = (b1 >> 6) & 0x3;
        let general_tier_flag = (b1 >> 5) & 0x1;
        let general_profile_idc = b1 & 0x1F;
        let general_profile_compatibility_flags = read_u32(&mut cur)?;
        let mut general_constraint_indicator_flags = [0u8; 6];
        cur.read_exact(&mut general_constraint_indicator_flags).map_err(Mp4Error::Io)?;
        let general_level_idc = read_u8(&mut cur)?;
        let min_spatial_segmentation_idc = read_u16(&mut cur)? & 0x0FFF;
        let parallelism_type = read_u8(&mut cur)? & 0x3;
        let chroma_format_idc = read_u8(&mut cur)? & 0x3;
        let bit_depth_luma_minus8 = read_u8(&mut cur)? & 0x7;
        let bit_depth_chroma_minus8 = read_u8(&mut cur)? & 0x7;
        let avg_frame_rate = read_u16(&mut cur)?;
        let b2 = read_u8(&mut cur)?;
        let constant_frame_rate = (b2 >> 6) & 0x3;
        let num_temporal_layers = (b2 >> 3) & 0x7;
        let temporal_id_nested = (b2 >> 2) & 0x1;
        let length_size_minus_one = b2 & 0x3;
        let num_of_arrays = read_u8(&mut cur)?;
        let mut arrays = Vec::new();
        for _ in 0..num_of_arrays {
            let a = read_u8(&mut cur)?;
            let array_completeness = (a >> 7) & 0x1;
            let nal_unit_type = a & 0x3F;
            let num_nalus = read_u16(&mut cur)?;
            let mut nalus = Vec::new();
            for _ in 0..num_nalus {
                let len = read_u16(&mut cur)? as usize;
                let mut buf = vec![0u8; len];
                cur.read_exact(&mut buf).map_err(Mp4Error::Io)?;
                nalus.push(buf);
            }
            arrays.push(HvcCArray { array_completeness, nal_unit_type, num_nalus, nalus });
        }
        Ok(Self { configuration_version, general_profile_space, general_tier_flag, general_profile_idc, general_profile_compatibility_flags, general_constraint_indicator_flags, general_level_idc, min_spatial_segmentation_idc, parallelism_type, chroma_format_idc, bit_depth_luma_minus8, bit_depth_chroma_minus8, avg_frame_rate, constant_frame_rate, num_temporal_layers, temporal_id_nested, length_size_minus_one, num_of_arrays, arrays })
    }
}
#[derive(Debug, Clone)]
pub struct EsdsBox {
    pub version: u8,
    pub flags: u32,
    pub es_descriptor: EsDescriptor,
}
#[derive(Debug, Clone)]
pub struct EsDescriptor {
    pub es_id: u16,
    pub flags: u8,
    pub decoder_config: DecoderConfigDescriptor,
    pub sl_config: Option<SlConfigDescriptor>,
}
#[derive(Debug, Clone)]
pub struct DecoderConfigDescriptor {
    pub object_type_indication: u8,
    pub stream_type: u8,
    pub up_stream: u8,
    pub buffer_size_db: u32,
    pub max_bitrate: u32,
    pub avg_bitrate: u32,
    pub decoder_specific_info: Option<Vec<u8>>,
}
#[derive(Debug, Clone)]
pub struct SlConfigDescriptor {
    pub predefined: u8,
}
impl EsdsBox {
    pub fn parse(data: &[u8]) -> Result<Option<Self>, Mp4Error> {
        let mut cur = std::io::Cursor::new(data);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let mut es_descriptor = None;
        while (cur.position() as usize) < data.len() {
            let tag = read_u8(&mut cur)?;
            let len = read_descriptor_len(&mut cur)?;
            let start = cur.position() as usize;
            let end = start + len;
            if tag == 0x03 {
                let es_id = read_u16(&mut cur)?;
                let flags_byte = read_u8(&mut cur)?;
                let mut decoder_config = None;
                let mut sl_config = None;
                while (cur.position() as usize) < end {
                    let sub_tag = read_u8(&mut cur)?;
                    let sub_len = read_descriptor_len(&mut cur)?;
                    let sub_start = cur.position() as usize;
                    let sub_end = sub_start + sub_len;
                    if sub_tag == 0x04 {
                        let object_type_indication = read_u8(&mut cur)?;
                        let st = read_u8(&mut cur)?;
                        let stream_type = (st >> 2) & 0x3F;
                        let up_stream = st & 0x1;
                        let buffer_size_db = read_u24(&mut cur)?;
                        let max_bitrate = read_u32(&mut cur)?;
                        let avg_bitrate = read_u32(&mut cur)?;
                        let mut decoder_specific_info = None;
                        if (cur.position() as usize) < sub_end {
                            let tag2 = read_u8(&mut cur)?;
                            let len2 = read_descriptor_len(&mut cur)?;
                            if tag2 == 0x05 {
                                let mut dsi = vec![0u8; len2];
                                cur.read_exact(&mut dsi).map_err(Mp4Error::Io)?;
                                decoder_specific_info = Some(dsi);
                            }
                        }
                        decoder_config = Some(DecoderConfigDescriptor { object_type_indication, stream_type, up_stream, buffer_size_db, max_bitrate, avg_bitrate, decoder_specific_info });
                    } else if sub_tag == 0x06 {
                        let predefined = read_u8(&mut cur)?;
                        sl_config = Some(SlConfigDescriptor { predefined });
                    }
                    cur.set_position(sub_end as u64);
                }
                if let Some(dc) = decoder_config {
                    es_descriptor = Some(EsDescriptor { es_id, flags: flags_byte, decoder_config: dc, sl_config });
                }
            }
            cur.set_position(end as u64);
        }
        Ok(es_descriptor.map(|es_descriptor| Self { version, flags, es_descriptor }))
    }
}
fn read_descriptor_len<R: Read>(reader: &mut R) -> Result<usize, Mp4Error> {
    let mut len = 0usize;
    for _ in 0..4 {
        let b = read_u8(reader)?;
        len = (len << 7) | (b & 0x7F) as usize;
        if b & 0x80 == 0 {
            break;
        }
    }
    Ok(len)
}
#[derive(Debug, Clone)]
pub struct SttsBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<SttsEntry>,
}
#[derive(Debug, Clone, Copy)]
pub struct SttsEntry {
    pub sample_count: u32,
    pub sample_delta: u32,
}
impl SttsBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut entries = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            entries.push(SttsEntry { sample_count: read_u32(&mut cur)?, sample_delta: read_u32(&mut cur)? });
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
#[derive(Debug, Clone)]
pub struct CttsBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<CttsEntry>,
}
#[derive(Debug, Clone, Copy)]
pub struct CttsEntry {
    pub sample_count: u32,
    pub sample_offset: i32,
}
impl CttsBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut entries = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            let sample_count = read_u32(&mut cur)?;
            let sample_offset = read_i32(&mut cur)?;
            entries.push(CttsEntry { sample_count, sample_offset });
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
#[derive(Debug, Clone)]
pub struct StssBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub sample_numbers: Vec<u32>,
}
impl StssBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut sample_numbers = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            sample_numbers.push(read_u32(&mut cur)?);
        }
        Ok(Self { version, flags, entry_count, sample_numbers })
    }
}
#[derive(Debug, Clone)]
pub struct StscBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<StscEntry>,
}
#[derive(Debug, Clone, Copy)]
pub struct StscEntry {
    pub first_chunk: u32,
    pub samples_per_chunk: u32,
    pub sample_description_index: u32,
}
impl StscBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut entries = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            entries.push(StscEntry { first_chunk: read_u32(&mut cur)?, samples_per_chunk: read_u32(&mut cur)?, sample_description_index: read_u32(&mut cur)? });
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
#[derive(Debug, Clone)]
pub struct StszBox {
    pub version: u8,
    pub flags: u32,
    pub sample_size: u32,
    pub sample_count: u32,
    pub entry_sizes: Vec<u32>,
}
impl StszBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let sample_size = read_u32(&mut cur)?;
        let sample_count = read_u32(&mut cur)?;
        let mut entry_sizes = Vec::new();
        if sample_size == 0 {
            entry_sizes.reserve(sample_count as usize);
            for _ in 0..sample_count {
                entry_sizes.push(read_u32(&mut cur)?);
            }
        }
        Ok(Self { version, flags, sample_size, sample_count, entry_sizes })
    }
}
#[derive(Debug, Clone)]
pub struct Stz2Box {
    pub version: u8,
    pub flags: u32,
    pub field_size: u8,
    pub sample_count: u32,
    pub entry_sizes: Vec<u32>,
}
impl Stz2Box {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let _reserved = read_u24(&mut cur)?;
        let field_size = read_u8(&mut cur)?;
        let sample_count = read_u32(&mut cur)?;
        let mut entry_sizes = Vec::new();
        match field_size {
            4 => {
                let mut i = 0;
                while i < sample_count {
                    let b = read_u8(&mut cur)?;
                    entry_sizes.push((b >> 4) as u32);
                    if i + 1 < sample_count {
                        entry_sizes.push((b & 0x0F) as u32);
                    }
                    i += 2;
                }
            }
            8 => {
                for _ in 0..sample_count {
                    entry_sizes.push(read_u8(&mut cur)? as u32);
                }
            }
            16 => {
                for _ in 0..sample_count {
                    entry_sizes.push(read_u16(&mut cur)? as u32);
                }
            }
            _ => return Err(Mp4Error::InvalidData),
        }
        Ok(Self { version, flags, field_size, sample_count, entry_sizes })
    }
}
#[derive(Debug, Clone)]
pub struct StcoBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub chunk_offsets: Vec<u32>,
}
impl StcoBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut chunk_offsets = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            chunk_offsets.push(read_u32(&mut cur)?);
        }
        Ok(Self { version, flags, entry_count, chunk_offsets })
    }
}
#[derive(Debug, Clone)]
pub struct Co64Box {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub chunk_offsets: Vec<u64>,
}
impl Co64Box {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut chunk_offsets = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            chunk_offsets.push(read_u64(&mut cur)?);
        }
        Ok(Self { version, flags, entry_count, chunk_offsets })
    }
}
#[derive(Debug, Clone)]
pub struct SgpdBox {
    pub version: u8,
    pub flags: u32,
    pub grouping_type: [u8; 4],
    pub default_length: Option<u32>,
    pub default_sample_description_index: Option<u32>,
    pub entries: Vec<Vec<u8>>,
}
impl SgpdBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let mut grouping_type = [0u8; 4];
        cur.read_exact(&mut grouping_type).map_err(Mp4Error::Io)?;
        let default_length = if version >= 1 { Some(read_u32(&mut cur)?) } else { None };
        let default_sample_description_index = if version >= 2 { Some(read_u32(&mut cur)?) } else { None };
        let mut entries = Vec::new();
        let remaining = buf.len().saturating_sub(cur.position() as usize);
        if let Some(dl) = default_length {
            if dl == 0 {
                while (cur.position() as usize) < buf.len() {
                    let l = read_u32(&mut cur)?;
                    let mut d = vec![0u8; l as usize];
                    cur.read_exact(&mut d).map_err(Mp4Error::Io)?;
                    entries.push(d);
                }
            } else {
                let count = remaining / dl as usize;
                for _ in 0..count {
                    let mut d = vec![0u8; dl as usize];
                    cur.read_exact(&mut d).map_err(Mp4Error::Io)?;
                    entries.push(d);
                }
            }
        }
        Ok(Self { version, flags, grouping_type, default_length, default_sample_description_index, entries })
    }
}
#[derive(Debug, Clone)]
pub struct SbgpBox {
    pub version: u8,
    pub flags: u32,
    pub grouping_type: [u8; 4],
    pub grouping_type_parameter: Option<u32>,
    pub entry_count: u32,
    pub entries: Vec<SbgpEntry>,
}
#[derive(Debug, Clone, Copy)]
pub struct SbgpEntry {
    pub sample_count: u32,
    pub group_description_index: u32,
}
impl SbgpBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let mut grouping_type = [0u8; 4];
        cur.read_exact(&mut grouping_type).map_err(Mp4Error::Io)?;
        let grouping_type_parameter = if version == 1 { Some(read_u32(&mut cur)?) } else { None };
        let entry_count = read_u32(&mut cur)?;
        let mut entries = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            entries.push(SbgpEntry { sample_count: read_u32(&mut cur)?, group_description_index: read_u32(&mut cur)? });
        }
        Ok(Self { version, flags, grouping_type, grouping_type_parameter, entry_count, entries })
    }
}
#[derive(Debug, Clone)]
pub struct SaizBox {
    pub version: u8,
    pub flags: u32,
    pub aux_info_type: Option<([u8; 4], u32)>,
    pub default_sample_info_size: u8,
    pub sample_count: u32,
    pub sample_info_sizes: Vec<u8>,
}
impl SaizBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let aux_info_type = if flags & 0x1 != 0 {
            let mut t = [0u8; 4];
            cur.read_exact(&mut t).map_err(Mp4Error::Io)?;
            let idx = read_u32(&mut cur)?;
            Some((t, idx))
        } else {
            None
        };
        let default_sample_info_size = read_u8(&mut cur)?;
        let sample_count = read_u32(&mut cur)?;
        let mut sample_info_sizes = Vec::new();
        if default_sample_info_size == 0 {
            for _ in 0..sample_count {
                sample_info_sizes.push(read_u8(&mut cur)?);
            }
        }
        Ok(Self { version, flags, aux_info_type, default_sample_info_size, sample_count, sample_info_sizes })
    }
}
#[derive(Debug, Clone)]
pub struct SaioBox {
    pub version: u8,
    pub flags: u32,
    pub aux_info_type: Option<([u8; 4], u32)>,
    pub entry_count: u32,
    pub offsets: Vec<u64>,
}
impl SaioBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let aux_info_type = if flags & 0x1 != 0 {
            let mut t = [0u8; 4];
            cur.read_exact(&mut t).map_err(Mp4Error::Io)?;
            let idx = read_u32(&mut cur)?;
            Some((t, idx))
        } else {
            None
        };
        let entry_count = read_u32(&mut cur)?;
        let mut offsets = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            if version == 0 {
                offsets.push(read_u32(&mut cur)? as u64);
            } else {
                offsets.push(read_u64(&mut cur)?);
            }
        }
        Ok(Self { version, flags, aux_info_type, entry_count, offsets })
    }
}
#[derive(Debug, Clone, Default)]
pub struct StblBox {
    pub stsd: Option<StsdBox>,
    pub stts: Option<SttsBox>,
    pub ctts: Option<CttsBox>,
    pub stss: Option<StssBox>,
    pub stsc: Option<StscBox>,
    pub stsz: Option<StszBox>,
    pub stz2: Option<Stz2Box>,
    pub stco: Option<StcoBox>,
    pub co64: Option<Co64Box>,
    pub sgpd: Vec<SgpdBox>,
    pub sbgp: Vec<SbgpBox>,
    pub saiz: Vec<SaizBox>,
    pub saio: Vec<SaioBox>,
}
impl StblBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut stbl = StblBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Stsd => stbl.stsd = Some(StsdBox::read(reader, content_size)?),
                BoxType::Stts => stbl.stts = Some(SttsBox::read(reader, content_size)?),
                BoxType::Ctts => stbl.ctts = Some(CttsBox::read(reader, content_size)?),
                BoxType::Stss => stbl.stss = Some(StssBox::read(reader, content_size)?),
                BoxType::Stsc => stbl.stsc = Some(StscBox::read(reader, content_size)?),
                BoxType::Stsz => stbl.stsz = Some(StszBox::read(reader, content_size)?),
                BoxType::Stz2 => stbl.stz2 = Some(Stz2Box::read(reader, content_size)?),
                BoxType::Stco => stbl.stco = Some(StcoBox::read(reader, content_size)?),
                BoxType::Co64 => stbl.co64 = Some(Co64Box::read(reader, content_size)?),
                BoxType::Sgpd => stbl.sgpd.push(SgpdBox::read(reader, content_size)?),
                BoxType::Sbgp => stbl.sbgp.push(SbgpBox::read(reader, content_size)?),
                BoxType::Saiz => stbl.saiz.push(SaizBox::read(reader, content_size)?),
                BoxType::Saio => stbl.saio.push(SaioBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(stbl)
    }
}
#[derive(Debug, Clone, Default)]
pub struct DinfBox {
    pub dref: Option<DrefBox>,
}
impl DinfBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut dinf = DinfBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Dref => dinf.dref = Some(DrefBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(dinf)
    }
}
#[derive(Debug, Clone, Default)]
pub struct MinfBox {
    pub vmhd: Option<VmhdBox>,
    pub smhd: Option<SmhdBox>,
    pub dinf: Option<DinfBox>,
    pub stbl: Option<StblBox>,
}
impl MinfBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut minf = MinfBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Vmhd => minf.vmhd = Some(VmhdBox::read(reader, content_size)?),
                BoxType::Smhd => minf.smhd = Some(SmhdBox::read(reader, content_size)?),
                BoxType::Dinf => minf.dinf = Some(DinfBox::read(reader, content_size)?),
                BoxType::Stbl => minf.stbl = Some(StblBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(minf)
    }
}
#[derive(Debug, Clone, Default)]
pub struct MdiaBox {
    pub mdhd: Option<MdhdBox>,
    pub hdlr: Option<HdlrBox>,
    pub minf: Option<MinfBox>,
}
impl MdiaBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut mdia = MdiaBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Mdhd => mdia.mdhd = Some(MdhdBox::read(reader, content_size)?),
                BoxType::Hdlr => mdia.hdlr = Some(HdlrBox::read(reader, content_size)?),
                BoxType::Minf => mdia.minf = Some(MinfBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(mdia)
    }
}
#[derive(Debug, Clone, Default)]
pub struct EdtsBox {
    pub elst: Option<ElstBox>,
}
#[derive(Debug, Clone)]
pub struct ElstBox {
    pub version: u8,
    pub flags: u32,
    pub entry_count: u32,
    pub entries: Vec<ElstEntry>,
}
#[derive(Debug, Clone, Copy)]
pub struct ElstEntry {
    pub segment_duration: u64,
    pub media_time: i64,
    pub media_rate_integer: i16,
    pub media_rate_fraction: i16,
}
impl EdtsBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut edts = EdtsBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Elst => edts.elst = Some(ElstBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(edts)
    }
}
impl ElstBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let version = read_u8(&mut cur)?;
        let flags = read_u24(&mut cur)?;
        let entry_count = read_u32(&mut cur)?;
        let mut entries = Vec::with_capacity(entry_count as usize);
        for _ in 0..entry_count {
            let (segment_duration, media_time) = if version == 1 { (read_u64(&mut cur)?, read_i64(&mut cur)?) } else { (read_u32(&mut cur)? as u64, read_i32(&mut cur)? as i64) };
            entries.push(ElstEntry { segment_duration, media_time, media_rate_integer: read_i16(&mut cur)?, media_rate_fraction: read_i16(&mut cur)? });
        }
        Ok(Self { version, flags, entry_count, entries })
    }
}
#[derive(Debug, Clone, Default)]
pub struct TrakBox {
    pub tkhd: Option<TkhdBox>,
    pub edts: Option<EdtsBox>,
    pub mdia: Option<MdiaBox>,
    pub tref: Option<TrefBox>,
}
#[derive(Debug, Clone, Default)]
pub struct TrefBox {
    pub references: Vec<TrefReference>,
}
#[derive(Debug, Clone)]
pub struct TrefReference {
    pub reference_type: [u8; 4],
    pub track_ids: Vec<u32>,
}
impl TrefBox {
    pub fn read<R: Read>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let mut buf = vec![0u8; size as usize];
        reader.read_exact(&mut buf).map_err(Mp4Error::Io)?;
        let mut cur = std::io::Cursor::new(&buf);
        let mut references = Vec::new();
        while (cur.position() as usize) < buf.len() {
            let mut rtype = [0u8; 4];
            cur.read_exact(&mut rtype).map_err(Mp4Error::Io)?;
            let box_size = read_u32(&mut cur)? as usize;
            let count = (box_size.saturating_sub(8)) / 4;
            let mut track_ids = Vec::with_capacity(count);
            for _ in 0..count {
                track_ids.push(read_u32(&mut cur)?);
            }
            references.push(TrefReference { reference_type: rtype, track_ids });
        }
        Ok(Self { references })
    }
}
impl TrakBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut trak = TrakBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Tkhd => trak.tkhd = Some(TkhdBox::read(reader, content_size)?),
                BoxType::Edts => trak.edts = Some(EdtsBox::read(reader, content_size)?),
                BoxType::Mdia => trak.mdia = Some(MdiaBox::read(reader, content_size)?),
                BoxType::Tref => trak.tref = Some(TrefBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        Ok(trak)
    }
}
#[derive(Debug, Clone, Default)]
pub struct MoovBox {
    pub mvhd: Option<MvhdBox>,
    pub traks: Vec<TrakBox>,
    pub raw: Vec<u8>,
}
impl MoovBox {
    pub fn read<R: Read + Seek>(reader: &mut R, size: u64) -> Result<Self, Mp4Error> {
        let start = reader.stream_position().map_err(Mp4Error::Io)?;
        let end = start + size;
        let mut moov = MoovBox::default();
        while reader.stream_position().map_err(Mp4Error::Io)? < end {
            let h = BoxHeader::read(reader)?;
            let content_size = h.size.saturating_sub(h.header_len());
            match h.box_type {
                BoxType::Mvhd => moov.mvhd = Some(MvhdBox::read(reader, content_size)?),
                BoxType::Trak => moov.traks.push(TrakBox::read(reader, content_size)?),
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64)).map_err(Mp4Error::Io)?;
                }
            }
        }
        reader.seek(SeekFrom::Start(start)).map_err(Mp4Error::Io)?;
        let mut raw = vec![0u8; size as usize];
        reader.read_exact(&mut raw).map_err(Mp4Error::Io)?;
        moov.raw = raw;
        Ok(moov)
    }
}
#[derive(Debug, Clone, Default)]
pub struct Mp4File {
    pub ftyp: Option<FtypBox>,
    pub moov: Option<MoovBox>,
    pub mdat_offset: u64,
    pub mdat_size: u64,
}
fn read_u8<R: Read>(reader: &mut R) -> Result<u8, Mp4Error> {
    let mut b = [0u8; 1];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(b[0])
}
fn read_u16<R: Read>(reader: &mut R) -> Result<u16, Mp4Error> {
    let mut b = [0u8; 2];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(u16::from_be_bytes(b))
}
fn read_i16<R: Read>(reader: &mut R) -> Result<i16, Mp4Error> {
    let mut b = [0u8; 2];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(i16::from_be_bytes(b))
}
fn read_u24<R: Read>(reader: &mut R) -> Result<u32, Mp4Error> {
    let mut b = [0u8; 3];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32)
}
fn read_u32<R: Read>(reader: &mut R) -> Result<u32, Mp4Error> {
    let mut b = [0u8; 4];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(u32::from_be_bytes(b))
}
fn read_i32<R: Read>(reader: &mut R) -> Result<i32, Mp4Error> {
    let mut b = [0u8; 4];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(i32::from_be_bytes(b))
}
fn read_u64<R: Read>(reader: &mut R) -> Result<u64, Mp4Error> {
    let mut b = [0u8; 8];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(u64::from_be_bytes(b))
}
fn read_i64<R: Read>(reader: &mut R) -> Result<i64, Mp4Error> {
    let mut b = [0u8; 8];
    reader.read_exact(&mut b).map_err(Mp4Error::Io)?;
    Ok(i64::from_be_bytes(b))
}
