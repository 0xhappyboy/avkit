use super::types::*;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::Path;
pub const MIN_H264_UNIT: &[u8] = &[0x00, 0x00, 0x00, 0x01];
impl Mp4 {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, Mp4Error> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let mut mp4 = Mp4::default();
        let file_size = reader.seek(SeekFrom::End(0))?;
        reader.seek(SeekFrom::Start(0))?;
        while reader.stream_position()? < file_size {
            let header = BoxHeader::read(&mut reader)?;
            if header.size < header.header_len() {
                return Err(Mp4Error::InvalidBox);
            }
            let content_size = header.size - header.header_len();
            match header.box_type {
                BoxType::Ftyp => mp4.ftyp = Some(FtypBox::read(&mut reader, content_size)?),
                BoxType::Moov => mp4.moov = Some(MoovBox::read(&mut reader, content_size)?),
                BoxType::Mdat => {
                    mp4.mdat_offset = reader.stream_position()?;
                    mp4.mdat_size = content_size;
                    reader.seek(SeekFrom::Current(content_size as i64))?;
                }
                _ => {
                    reader.seek(SeekFrom::Current(content_size as i64))?;
                }
            }
        }
        if mp4.moov.is_none() {
            return Err(Mp4Error::MissingMoov);
        }
        Ok(mp4)
    }
    pub fn extract_frame<P: AsRef<Path>>(&self, path: P, frame_index: usize) -> Result<Vec<u8>, Mp4Error> {
        let moov = self.moov.as_ref().ok_or(Mp4Error::MissingMoov)?;
        let trak = moov.traks.first().ok_or(Mp4Error::InvalidData)?;
        let stbl = trak.mdia.as_ref().and_then(|m| m.minf.as_ref()).and_then(|m| m.stbl.as_ref()).ok_or(Mp4Error::MissingStbl)?;
        let stsz = stbl.stsz.as_ref().ok_or(Mp4Error::InvalidData)?;
        if frame_index >= stsz.sample_count as usize {
            return Err(Mp4Error::InvalidData);
        }
        let sample_size = if stsz.sample_size > 0 { stsz.sample_size as usize } else { stsz.entry_sizes.get(frame_index).copied().unwrap_or(0) as usize };
        let mut file = File::open(path)?;
        let sample_offset = self.find_sample_offset(&mut file, stbl, frame_index)?;
        file.seek(SeekFrom::Start(sample_offset))?;
        let mut data = vec![0u8; sample_size];
        file.read_exact(&mut data)?;
        Ok(data)
    }
    pub fn extract_frame_with_config<P: AsRef<Path>>(&self, path: P, frame_index: usize) -> Result<Vec<u8>, Mp4Error> {
        let moov = self.moov.as_ref().ok_or(Mp4Error::MissingMoov)?;
        let trak = moov.traks.first().ok_or(Mp4Error::InvalidData)?;
        let stbl = trak.mdia.as_ref().and_then(|m| m.minf.as_ref()).and_then(|m| m.stbl.as_ref()).ok_or(Mp4Error::MissingStbl)?;
        let stsd = stbl.stsd.as_ref().ok_or(Mp4Error::InvalidData)?;
        let mut result = Vec::new();
        for entry in &stsd.entries {
            if let SampleEntry::Avc1 { avcc: Some(avcc), .. } = entry {
                for sps in &avcc.sps {
                    result.extend_from_slice(MIN_H264_UNIT);
                    result.extend_from_slice(sps);
                }
                for pps in &avcc.pps {
                    result.extend_from_slice(MIN_H264_UNIT);
                    result.extend_from_slice(pps);
                }
            }
        }
        let frame_data = self.extract_frame(path, frame_index)?;
        let annexb = self.convert_avcc_to_annexb(&frame_data)?;
        result.extend_from_slice(&annexb);
        Ok(result)
    }
    fn convert_avcc_to_annexb(&self, data: &[u8]) -> Result<Vec<u8>, Mp4Error> {
        let mut result = Vec::new();
        let mut i = 0;
        while i + 4 <= data.len() {
            let nal_len = u32::from_be_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]) as usize;
            if i + 4 + nal_len > data.len() {
                break;
            }
            result.extend_from_slice(MIN_H264_UNIT);
            result.extend_from_slice(&data[i + 4..i + 4 + nal_len]);
            i += 4 + nal_len;
        }
        Ok(result)
    }
    fn find_sample_offset(&self, _file: &mut File, stbl: &StblBox, sample_index: usize) -> Result<u64, Mp4Error> {
        let stsc = stbl.stsc.as_ref().ok_or(Mp4Error::InvalidData)?;
        let stco = stbl.stco.as_ref().ok_or(Mp4Error::InvalidData)?;
        let stsz = stbl.stsz.as_ref().ok_or(Mp4Error::InvalidData)?;
        let mut sample_count = 0usize;
        for (chunk_idx, &chunk_offset) in stco.chunk_offsets.iter().enumerate() {
            let samples_in_chunk = self.samples_per_chunk(stsc, chunk_idx as u32 + 1);
            if sample_index < sample_count + samples_in_chunk as usize {
                let offset_in_chunk = (sample_index - sample_count) as u64;
                let mut pos = chunk_offset as u64;
                for i in 0..offset_in_chunk as usize {
                    let size = if stsz.sample_size > 0 { stsz.sample_size as u64 } else { stsz.entry_sizes.get(sample_count + i).copied().unwrap_or(0) as u64 };
                    pos += size;
                }
                return Ok(pos);
            }
            sample_count += samples_in_chunk as usize;
        }
        Err(Mp4Error::InvalidData)
    }
    fn samples_per_chunk(&self, stsc: &StscBox, chunk_number: u32) -> u32 {
        let mut result = 1;
        for entry in &stsc.entries {
            if entry.first_chunk <= chunk_number {
                result = entry.samples_per_chunk;
            } else {
                break;
            }
        }
        result
    }
}
pub fn print_mp4_info(mp4: &Mp4) {
    println!("========== MP4 Info ==========");
    if let Some(ftyp) = &mp4.ftyp {
        println!("ftyp: major_brand={} minor_version={} compatible_brands={:?}", String::from_utf8_lossy(&ftyp.major_brand), ftyp.minor_version, ftyp.compatible_brands.iter().map(|b| String::from_utf8_lossy(b).to_string()).collect::<Vec<_>>());
    }
    println!("mdat: offset={} size={}", mp4.mdat_offset, mp4.mdat_size);
    if let Some(moov) = &mp4.moov {
        if let Some(mvhd) = &moov.mvhd {
            println!("mvhd: timescale={} duration={} ({}s) rate={} volume={}", mvhd.timescale, mvhd.duration, mvhd.duration as f64 / mvhd.timescale as f64, mvhd.rate as f64 / 65536.0, mvhd.volume as f64 / 256.0);
        }
        println!("tracks: {}", moov.traks.len());
        for (i, trak) in moov.traks.iter().enumerate() {
            println!("---------- track #{} ----------", i);
            if let Some(tkhd) = &trak.tkhd {
                println!("tkhd: track_id={} duration={} width={} height={}", tkhd.track_id, tkhd.duration, tkhd.width as f64 / 65536.0, tkhd.height as f64 / 65536.0);
            }
            if let Some(mdia) = &trak.mdia {
                if let Some(mdhd) = &mdia.mdhd {
                    println!("mdhd: timescale={} duration={} ({}s)", mdhd.timescale, mdhd.duration, mdhd.duration as f64 / mdhd.timescale as f64);
                }
                if let Some(hdlr) = &mdia.hdlr {
                    println!("hdlr: handler_type={} name={}", String::from_utf8_lossy(&hdlr.handler_type), hdlr.name);
                }
                if let Some(minf) = &mdia.minf {
                    if let Some(stbl) = &minf.stbl {
                        print_stbl_info(stbl);
                    }
                }
            }
        }
    }
    println!("================================");
}
fn print_stbl_info(stbl: &StblBox) {
    if let Some(stsd) = &stbl.stsd {
        println!("stsd: entry_count={}", stsd.entry_count);
        for entry in &stsd.entries {
            match entry {
                SampleEntry::Avc1 { width, height, avcc, .. } => {
                    println!("  avc1: width={} height={}", width, height);
                    if let Some(avcc) = avcc {
                        println!("    avcC: profile={} level={} sps_count={} pps_count={}", avcc.avc_profile_indication, avcc.avc_level_indication, avcc.sps.len(), avcc.pps.len());
                    }
                }
                SampleEntry::Hev1 { width, height, hvc_c, .. } => {
                    println!("  hev1: width={} height={}", width, height);
                    if let Some(hvc_c) = hvc_c {
                        println!("    hvcC: profile_idc={} level_idc={} arrays={}", hvc_c.general_profile_idc, hvc_c.general_level_idc, hvc_c.arrays.len());
                    }
                }
                SampleEntry::Mp4a { channel_count, sample_size, sample_rate, esds, .. } => {
                    println!("  mp4a: channel_count={} sample_size={} sample_rate={}", channel_count, sample_size, sample_rate);
                    if let Some(esds) = esds {
                        println!("    esds: object_type={} stream_type={} avg_bitrate={}", esds.es_descriptor.decoder_config.object_type_indication, esds.es_descriptor.decoder_config.stream_type, esds.es_descriptor.decoder_config.avg_bitrate);
                    }
                }
                SampleEntry::Unknown { format, data } => {
                    println!("  unknown: format={} data_len={}", String::from_utf8_lossy(format), data.len());
                }
            }
        }
    }
    if let Some(stts) = &stbl.stts {
        let total_samples: u64 = stts.entries.iter().map(|e| e.sample_count as u64).sum();
        println!("stts: entry_count={} total_samples={}", stts.entry_count, total_samples);
    }
    if let Some(ctts) = &stbl.ctts {
        println!("ctts: entry_count={}", ctts.entry_count);
    }
    if let Some(stss) = &stbl.stss {
        println!("stss: keyframe_count={}", stss.sample_numbers.len());
    }
    if let Some(stsc) = &stbl.stsc {
        println!("stsc: entry_count={}", stsc.entry_count);
    }
    if let Some(stsz) = &stbl.stsz {
        println!("stsz: sample_count={} sample_size={}", stsz.sample_count, stsz.sample_size);
    }
    if let Some(stz2) = &stbl.stz2 {
        println!("stz2: sample_count={} field_size={}", stz2.sample_count, stz2.field_size);
    }
    if let Some(stco) = &stbl.stco {
        println!("stco: chunk_count={}", stco.chunk_offsets.len());
    }
    if let Some(co64) = &stbl.co64 {
        println!("co64: chunk_count={}", co64.chunk_offsets.len());
    }
}
