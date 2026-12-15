use std::fmt;
#[derive(Debug)]
pub enum Mp3Error {
    Io(std::io::Error),
    InvalidSync,
    InvalidFrame,
    UnsupportedVersion,
    UnsupportedLayer,
    UnsupportedBitrate,
    UnsupportedSampleRate,
    InvalidId3,
    InvalidBitstream,
}
impl fmt::Display for Mp3Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mp3Error::Io(e) => write!(f, "IO error: {e}"),
            Mp3Error::InvalidSync => write!(f, "invalid MP3 sync word"),
            Mp3Error::InvalidFrame => write!(f, "invalid MP3 frame"),
            Mp3Error::UnsupportedVersion => write!(f, "unsupported MPEG version"),
            Mp3Error::UnsupportedLayer => write!(f, "unsupported MPEG layer"),
            Mp3Error::UnsupportedBitrate => write!(f, "unsupported bitrate"),
            Mp3Error::UnsupportedSampleRate => write!(f, "unsupported sample rate"),
            Mp3Error::InvalidId3 => write!(f, "invalid ID3 tag"),
            Mp3Error::InvalidBitstream => write!(f, "invalid bitstream"),
        }
    }
}
impl std::error::Error for Mp3Error {}
#[derive(Debug, Clone)]
pub struct Id3v2Header {
    pub version_major: u8,
    pub version_revision: u8,
    pub flags: u8,
    pub size: u32,
}
impl Id3v2Header {
    pub fn parse(buf: &[u8; 10]) -> Result<Self, Mp3Error> {
        if &buf[0..3] != b"ID3" {
            return Err(Mp3Error::InvalidId3);
        }
        let version_major = buf[3];
        let version_revision = buf[4];
        let flags = buf[5];
        let size = ((buf[6] as u32 & 0x7F) << 21) | ((buf[7] as u32 & 0x7F) << 14) | ((buf[8] as u32 & 0x7F) << 7) | (buf[9] as u32 & 0x7F);
        Ok(Self { version_major, version_revision, flags, size })
    }
}
#[derive(Debug, Clone)]
pub struct Id3v1Tag {
    pub title: [u8; 30],
    pub artist: [u8; 30],
    pub album: [u8; 30],
    pub year: [u8; 4],
    pub comment: [u8; 30],
    pub genre: u8,
}
impl Id3v1Tag {
    pub fn parse(buf: &[u8; 128]) -> Result<Self, Mp3Error> {
        if &buf[0..3] != b"TAG" {
            return Err(Mp3Error::InvalidId3);
        }
        let mut title = [0u8; 30];
        let mut artist = [0u8; 30];
        let mut album = [0u8; 30];
        let mut year = [0u8; 4];
        let mut comment = [0u8; 30];
        title.copy_from_slice(&buf[3..33]);
        artist.copy_from_slice(&buf[33..63]);
        album.copy_from_slice(&buf[63..93]);
        year.copy_from_slice(&buf[93..97]);
        comment.copy_from_slice(&buf[97..127]);
        let genre = buf[127];
        Ok(Self { title, artist, album, year, comment, genre })
    }
}
#[derive(Debug, Clone, Copy)]
pub struct FrameHeader {
    pub version: MpegVersion,
    pub layer: MpegLayer,
    pub protection: bool,
    pub bitrate: u32,
    pub sample_rate: u32,
    pub padding: bool,
    pub private_bit: bool,
    pub channel_mode: ChannelMode,
    pub mode_extension: u8,
    pub copyright: bool,
    pub original: bool,
    pub emphasis: Emphasis,
}
impl FrameHeader {
    pub fn parse(buf: &[u8; 4]) -> Result<Self, Mp3Error> {
        let word = u32::from_be_bytes(*buf);
        if (word >> 21) & 0x7FF != 0x7FF {
            return Err(Mp3Error::InvalidSync);
        }
        let version = match (word >> 19) & 0x3 {
            0 => MpegVersion::Mpeg25,
            2 => MpegVersion::Mpeg2,
            3 => MpegVersion::Mpeg1,
            _ => return Err(Mp3Error::UnsupportedVersion),
        };
        let layer = match (word >> 17) & 0x3 {
            1 => MpegLayer::Layer3,
            2 => MpegLayer::Layer2,
            3 => MpegLayer::Layer1,
            _ => return Err(Mp3Error::UnsupportedLayer),
        };
        let protection = ((word >> 16) & 0x1) == 0;
        let bitrate_index = (word >> 12) & 0xF;
        let bitrate = Self::bitrate_table(version, layer, bitrate_index).ok_or(Mp3Error::UnsupportedBitrate)?;
        let sample_rate_index = (word >> 10) & 0x3;
        let sample_rate = Self::sample_rate_table(version, sample_rate_index).ok_or(Mp3Error::UnsupportedSampleRate)?;
        let padding = ((word >> 9) & 0x1) != 0;
        let private_bit = ((word >> 8) & 0x1) != 0;
        let channel_mode = match (word >> 6) & 0x3 {
            0 => ChannelMode::Stereo,
            1 => ChannelMode::JointStereo,
            2 => ChannelMode::DualChannel,
            3 => ChannelMode::Mono,
            _ => unreachable!(),
        };
        let mode_extension = ((word >> 4) & 0x3) as u8;
        let copyright = ((word >> 3) & 0x1) != 0;
        let original = ((word >> 2) & 0x1) != 0;
        let emphasis = match word & 0x3 {
            0 => Emphasis::None,
            1 => Emphasis::MSOn,
            2 => Emphasis::Reserved,
            3 => Emphasis::CCITJ17,
            _ => unreachable!(),
        };
        Ok(Self { version, layer, protection, bitrate, sample_rate, padding, private_bit, channel_mode, mode_extension, copyright, original, emphasis })
    }
    pub fn channels(&self) -> u8 {
        match self.channel_mode {
            ChannelMode::Mono => 1,
            _ => 2,
        }
    }
    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    pub fn bitrate(&self) -> u32 {
        self.bitrate
    }
    pub fn side_info_len(&self) -> usize {
        match self.version {
            MpegVersion::Mpeg1 => {
                if self.channels() == 1 {
                    17
                } else {
                    32
                }
            }
            MpegVersion::Mpeg2 | MpegVersion::Mpeg25 => {
                if self.channels() == 1 {
                    9
                } else {
                    17
                }
            }
        }
    }
    pub fn frame_len(&self) -> usize {
        let coeff = match self.version {
            MpegVersion::Mpeg1 => 144,
            MpegVersion::Mpeg2 | MpegVersion::Mpeg25 => 72,
        };
        ((coeff * self.bitrate as usize) / self.sample_rate as usize) + if self.padding { 1 } else { 0 }
    }
    fn bitrate_table(version: MpegVersion, layer: MpegLayer, index: u32) -> Option<u32> {
        if index == 0 || index == 15 {
            return None;
        }
        let table: &[u32; 16] = match (version, layer) {
            (MpegVersion::Mpeg1, MpegLayer::Layer1) => &[0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 0],
            (MpegVersion::Mpeg1, MpegLayer::Layer2) => &[0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 0],
            (MpegVersion::Mpeg1, MpegLayer::Layer3) => &[0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0],
            (MpegVersion::Mpeg2, MpegLayer::Layer1) | (MpegVersion::Mpeg25, MpegLayer::Layer1) => &[0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 0],
            (MpegVersion::Mpeg2, MpegLayer::Layer2) | (MpegVersion::Mpeg25, MpegLayer::Layer2) => &[0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0],
            (MpegVersion::Mpeg2, MpegLayer::Layer3) | (MpegVersion::Mpeg25, MpegLayer::Layer3) => &[0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0],
        };
        Some(table[index as usize] * 1000)
    }
    fn sample_rate_table(version: MpegVersion, index: u32) -> Option<u32> {
        let table: &[u32; 3] = match version {
            MpegVersion::Mpeg1 => &[44100, 48000, 32000],
            MpegVersion::Mpeg2 => &[22050, 24000, 16000],
            MpegVersion::Mpeg25 => &[11025, 12000, 8000],
        };
        table.get(index as usize).copied()
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MpegVersion {
    Mpeg1,
    Mpeg2,
    Mpeg25,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MpegLayer {
    Layer1,
    Layer2,
    Layer3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelMode {
    Stereo,
    JointStereo,
    DualChannel,
    Mono,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emphasis {
    None,
    MSOn,
    Reserved,
    CCITJ17,
}
#[derive(Debug, Clone)]
pub struct PcmFrame {
    pub sample_rate: u32,
    pub channels: u8,
    pub bitrate: u32,
    pub data: Vec<u8>,
}
