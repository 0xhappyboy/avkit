use super::super::error::Mp4Error;
use super::super::reader::*;
use std::io::Read;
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
