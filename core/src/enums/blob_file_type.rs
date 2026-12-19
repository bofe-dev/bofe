use bytes::Bytes;
use file_format::FileFormat;
use serde::{Deserialize, Serialize};

#[cfg_attr(test, derive(Debug))]
#[derive(
    async_graphql::Enum,
    sqlx::Type,
    strum::Display,
    strum::EnumString,
    Clone,
    Copy,
    Deserialize,
    Eq,
    PartialEq,
    Serialize,
)]
#[sqlx(type_name = "blob_file_type")]
pub enum BlobFileType {
    #[sqlx(rename = "application/pdf")]
    #[strum(serialize = "application/pdf")]
    ApplicationPdf,
    #[sqlx(rename = "audio/aac")]
    #[strum(serialize = "audio/aac")]
    AudioAac,
    #[sqlx(rename = "audio/flac")]
    #[strum(serialize = "audio/flac")]
    AudioFlac,
    #[sqlx(rename = "audio/mp4")]
    #[strum(serialize = "audio/mp4")]
    AudioMp4,
    #[sqlx(rename = "audio/mpeg")]
    #[strum(serialize = "audio/mpeg")]
    AudioMpeg,
    #[sqlx(rename = "audio/ogg")]
    #[strum(serialize = "audio/ogg")]
    AudioOgg,
    #[sqlx(rename = "audio/opus")]
    #[strum(serialize = "audio/opus")]
    AudioOpus,
    #[sqlx(rename = "audio/vnd.wave")]
    #[strum(serialize = "audio/vnd.wave")]
    AudioVndWave,
    #[sqlx(rename = "audio/x-m4a")]
    #[strum(serialize = "audio/x-m4a")]
    AudioXM4a,
    #[sqlx(rename = "image/apng")]
    #[strum(serialize = "image/apng")]
    ImageApng,
    #[sqlx(rename = "image/avif")]
    #[strum(serialize = "image/avif")]
    ImageAvif,
    #[sqlx(rename = "image/bmp")]
    #[strum(serialize = "image/bmp")]
    ImageBmp,
    #[sqlx(rename = "image/gif")]
    #[strum(serialize = "image/gif")]
    ImageGif,
    #[sqlx(rename = "image/vnd.microsoft.icon")]
    #[strum(serialize = "image/vnd.microsoft.icon")]
    ImageIco,
    #[sqlx(rename = "image/jpeg")]
    #[strum(serialize = "image/jpeg")]
    ImageJpeg,
    #[sqlx(rename = "image/jxl")]
    #[strum(serialize = "image/jxl")]
    ImageJxl,
    #[sqlx(rename = "image/png")]
    #[strum(serialize = "image/png")]
    ImagePng,
    #[sqlx(rename = "image/svg+xml")]
    #[strum(serialize = "image/svg+xml")]
    ImageSvgXml,
    #[sqlx(rename = "image/webp")]
    #[strum(serialize = "image/webp")]
    ImageWebp,
    #[sqlx(rename = "text/plain")]
    #[strum(serialize = "text/plain")]
    TextPlain,
    #[sqlx(rename = "video/mp4")]
    #[strum(serialize = "video/mp4")]
    VideoMp4,
    #[sqlx(rename = "video/ogg")]
    #[strum(serialize = "video/ogg")]
    VideoOgg,
    #[sqlx(rename = "video/quicktime")]
    #[strum(serialize = "video/quicktime")]
    VideoQuicktime,
    #[sqlx(rename = "video/webm")]
    #[strum(serialize = "video/webm")]
    VideoWebm,
    #[sqlx(rename = "video/x-m4v")]
    #[strum(serialize = "video/x-m4v")]
    VideoXM4v,
}

impl BlobFileType {
    pub fn extension(&self) -> String {
        self.to_file_format().extension().to_owned()
    }

    pub fn is_raster_image(&self) -> bool {
        [
            Self::ImageApng,
            Self::ImageAvif,
            Self::ImageBmp,
            Self::ImageGif,
            Self::ImageIco,
            Self::ImageJpeg,
            Self::ImagePng,
            Self::ImageWebp,
            Self::ImageJxl,
        ]
        .contains(self)
    }

    pub fn is_scalable_image(&self) -> bool {
        self == &Self::ImageSvgXml
    }

    pub fn kind(&self) -> BlobKind {
        BlobKind::from(*self)
    }

    pub fn support_thumbnails(&self) -> bool {
        self.kind().support_thumbnails()
    }

    fn to_file_format(self) -> FileFormat {
        FileFormat::from(self)
    }
}

impl TryFrom<&Bytes> for BlobFileType {
    type Error = std::io::Error;

    fn try_from(value: &Bytes) -> Result<Self, Self::Error> {
        let file_format = FileFormat::from_bytes(value);

        match file_format {
            FileFormat::AdvancedAudioCoding => Ok(Self::AudioAac),
            FileFormat::AnimatedPortableNetworkGraphics => Ok(Self::ImageApng),
            FileFormat::AppleItunesAudio => Ok(Self::AudioXM4a),
            FileFormat::AppleItunesVideo => Ok(Self::VideoXM4v),
            FileFormat::AppleQuicktime => Ok(Self::VideoQuicktime),
            FileFormat::Av1ImageFileFormat => Ok(Self::ImageAvif),
            FileFormat::FreeLosslessAudioCodec => Ok(Self::AudioFlac),
            FileFormat::GraphicsInterchangeFormat => Ok(Self::ImageGif),
            FileFormat::JointPhotographicExpertsGroup => Ok(Self::ImageJpeg),
            FileFormat::JpegXl => Ok(Self::ImageJxl),
            FileFormat::Mpeg12AudioLayer3 => Ok(Self::AudioMpeg),
            FileFormat::Mpeg4Part14Audio => Ok(Self::AudioMp4),
            FileFormat::Mpeg4Part14Video => Ok(Self::VideoMp4),
            FileFormat::OggFlac | FileFormat::OggSpeex | FileFormat::OggVorbis => Ok(Self::AudioOgg),
            FileFormat::OggMedia | FileFormat::OggTheora => Ok(Self::VideoOgg),
            FileFormat::OggOpus => Ok(Self::AudioOpus),
            FileFormat::PortableDocumentFormat => Ok(Self::ApplicationPdf),
            FileFormat::PortableNetworkGraphics => Ok(Self::ImagePng),
            FileFormat::ScalableVectorGraphics => Ok(Self::ImageSvgXml),
            FileFormat::PlainText => Ok(Self::TextPlain),
            FileFormat::WaveformAudio => Ok(Self::AudioVndWave),
            FileFormat::Webm => Ok(Self::VideoWebm),
            FileFormat::Webp => Ok(Self::ImageWebp),
            FileFormat::WindowsBitmap => Ok(Self::ImageBmp),
            FileFormat::WindowsIcon => Ok(Self::ImageIco),
            _ => Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Unsupported file format",
            )),
        }
    }
}

impl From<BlobFileType> for FileFormat {
    fn from(value: BlobFileType) -> Self {
        match value {
            BlobFileType::ApplicationPdf => Self::PortableDocumentFormat,
            BlobFileType::AudioAac => Self::AdvancedAudioCoding,
            BlobFileType::AudioFlac => Self::FreeLosslessAudioCodec,
            BlobFileType::AudioMp4 => Self::Mpeg4Part14Audio,
            BlobFileType::AudioMpeg => Self::Mpeg12AudioLayer3,
            BlobFileType::AudioOgg => Self::OggVorbis,
            BlobFileType::AudioOpus => Self::OggOpus,
            BlobFileType::AudioVndWave => Self::WaveformAudio,
            BlobFileType::AudioXM4a => Self::AppleItunesAudio,
            BlobFileType::ImageApng => Self::AnimatedPortableNetworkGraphics,
            BlobFileType::ImageAvif => Self::Av1ImageFileFormat,
            BlobFileType::ImageBmp => Self::WindowsBitmap,
            BlobFileType::ImageGif => Self::GraphicsInterchangeFormat,
            BlobFileType::ImageIco => Self::WindowsIcon,
            BlobFileType::ImageJpeg => Self::JointPhotographicExpertsGroup,
            BlobFileType::ImageJxl => Self::JpegXl,
            BlobFileType::ImagePng => Self::PortableNetworkGraphics,
            BlobFileType::ImageSvgXml => Self::ScalableVectorGraphics,
            BlobFileType::ImageWebp => Self::Webp,
            BlobFileType::TextPlain => Self::PlainText,
            BlobFileType::VideoMp4 => Self::Mpeg4Part14Video,
            BlobFileType::VideoOgg => Self::OggTheora,
            BlobFileType::VideoQuicktime => Self::AppleQuicktime,
            BlobFileType::VideoWebm => Self::Webm,
            BlobFileType::VideoXM4v => Self::AppleItunesVideo,
        }
    }
}

#[cfg_attr(test, derive(Debug))]
#[derive(async_graphql::Enum, Clone, Copy, Eq, PartialEq)]
pub enum BlobKind {
    Audio,
    Document,
    Image,
    Text,
    Video,
}

impl BlobKind {
    fn support_thumbnails(&self) -> bool {
        ![Self::Audio, Self::Text].contains(self)
    }
}

impl From<BlobFileType> for BlobKind {
    fn from(value: BlobFileType) -> Self {
        match value {
            BlobFileType::ApplicationPdf => Self::Document,
            BlobFileType::AudioAac
            | BlobFileType::AudioFlac
            | BlobFileType::AudioMp4
            | BlobFileType::AudioMpeg
            | BlobFileType::AudioOgg
            | BlobFileType::AudioOpus
            | BlobFileType::AudioVndWave
            | BlobFileType::AudioXM4a => Self::Audio,
            BlobFileType::ImageApng
            | BlobFileType::ImageAvif
            | BlobFileType::ImageBmp
            | BlobFileType::ImageGif
            | BlobFileType::ImageIco
            | BlobFileType::ImageJpeg
            | BlobFileType::ImageJxl
            | BlobFileType::ImagePng
            | BlobFileType::ImageSvgXml
            | BlobFileType::ImageWebp => Self::Image,
            BlobFileType::TextPlain => Self::Text,
            BlobFileType::VideoMp4
            | BlobFileType::VideoOgg
            | BlobFileType::VideoQuicktime
            | BlobFileType::VideoWebm
            | BlobFileType::VideoXM4v => Self::Video,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::{fake_mp4_bytes, fake_ogg_bytes};

    #[test]
    fn blob_file_type_try_from_maps_media_formats_directly() {
        let cases: &[(&[u8], BlobFileType)] = &[
            (b"\xFF\xF1", BlobFileType::AudioAac),
            (b"fLaC\0\0\0\0", BlobFileType::AudioFlac),
            (b"\0\0\0\x0CftypM4A ", BlobFileType::AudioXM4a),
            (b"\xFF\xFB\x90\x64\0\0\0\0", BlobFileType::AudioMpeg),
            (b"RIFF\0\0\0\0WAVE", BlobFileType::AudioVndWave),
            (b"\0\0\0\x0CftypM4V ", BlobFileType::VideoXM4v),
            (b"\0\0\0\x0Cftypqt  ", BlobFileType::VideoQuicktime),
            (b"\xFF\n", BlobFileType::ImageJxl),
        ];

        for &(bytes, expected) in cases {
            assert_eq!(
                BlobFileType::try_from(&Bytes::copy_from_slice(bytes)).unwrap(),
                expected
            );
        }

        assert_eq!(
            BlobFileType::try_from(&fake_mp4_bytes(b"soun")).unwrap(),
            BlobFileType::AudioMp4
        );
        assert_eq!(
            BlobFileType::try_from(&fake_mp4_bytes(b"vide")).unwrap(),
            BlobFileType::VideoMp4
        );
        assert_eq!(
            BlobFileType::try_from(&fake_ogg_bytes(b"OpusHead")).unwrap(),
            BlobFileType::AudioOpus
        );
        for codec in [b"\x01vorbis".as_slice(), b"\x7FFLAC".as_slice(), b"Speex  ".as_slice()] {
            assert_eq!(
                BlobFileType::try_from(&fake_ogg_bytes(codec)).unwrap(),
                BlobFileType::AudioOgg
            );
        }
    }

    #[test]
    fn blob_file_type_try_from_maps_id3v2_tagged_audio() {
        let tagged_mp3 = b"ID3\x04\x00\x00\x00\x00\x00\x00\xFF\xFB\x90\x64\0\0\0\0\0\0";
        let mut tagged_flac = b"ID3\x04\x00\x00\x00\x00\x00\x00".to_vec();
        tagged_flac.extend_from_slice(b"fLaC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0");

        assert_eq!(
            BlobFileType::try_from(&Bytes::from_static(tagged_mp3)).unwrap(),
            BlobFileType::AudioMpeg
        );
        assert_eq!(
            BlobFileType::try_from(&Bytes::from(tagged_flac)).unwrap(),
            BlobFileType::AudioFlac
        );
    }

    #[test]
    fn blob_kind_maps_supported_file_formats() {
        assert_eq!(BlobKind::from(BlobFileType::ApplicationPdf), BlobKind::Document);
        assert_eq!(BlobKind::from(BlobFileType::AudioMpeg), BlobKind::Audio);
        assert_eq!(BlobKind::from(BlobFileType::ImageJpeg), BlobKind::Image);
        assert_eq!(BlobKind::from(BlobFileType::VideoMp4), BlobKind::Video);
    }

    #[test]
    fn blob_file_type_try_from_maps_jpeg_xl_signature() {
        let bytes = Bytes::from_static(b"\xFF\x0A");
        assert_eq!(BlobFileType::try_from(&bytes).unwrap(), BlobFileType::ImageJxl,);
    }

    #[test]
    fn blob_file_type_maps_media_types_to_direct_mime_types_and_extensions() {
        for (file_type, mime_type, extension) in [
            (BlobFileType::AudioAac, "audio/aac", "aac"),
            (BlobFileType::AudioFlac, "audio/flac", "flac"),
            (BlobFileType::AudioXM4a, "audio/x-m4a", "m4a"),
            (BlobFileType::AudioMp4, "audio/mp4", "mp4"),
            (BlobFileType::AudioMpeg, "audio/mpeg", "mp3"),
            (BlobFileType::AudioOgg, "audio/ogg", "ogg"),
            (BlobFileType::AudioOpus, "audio/opus", "opus"),
            (BlobFileType::AudioVndWave, "audio/vnd.wave", "wav"),
            (BlobFileType::ImageJxl, "image/jxl", "jxl"),
            (BlobFileType::VideoXM4v, "video/x-m4v", "m4v"),
            (BlobFileType::VideoQuicktime, "video/quicktime", "mov"),
        ] {
            assert_eq!(file_type.to_string(), mime_type);
            assert_eq!(file_type.extension(), extension);
        }
    }

    #[test]
    fn thumbnail_support_includes_video_types_and_excludes_audio() {
        for file_type in [
            BlobFileType::VideoMp4,
            BlobFileType::VideoOgg,
            BlobFileType::VideoQuicktime,
            BlobFileType::VideoWebm,
            BlobFileType::VideoXM4v,
        ] {
            assert!(file_type.support_thumbnails());
        }

        for file_type in [
            BlobFileType::AudioAac,
            BlobFileType::AudioFlac,
            BlobFileType::AudioXM4a,
            BlobFileType::AudioMp4,
            BlobFileType::AudioMpeg,
            BlobFileType::AudioOgg,
            BlobFileType::AudioOpus,
            BlobFileType::AudioVndWave,
        ] {
            assert!(!file_type.support_thumbnails());
        }
    }
}
