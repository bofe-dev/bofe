use bytes::Bytes;
use file_format::FileFormat;
use serde::{Deserialize, Serialize};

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
    #[sqlx(rename = "video/webm")]
    #[strum(serialize = "video/webm")]
    VideoWebm,
}

impl TryFrom<&Bytes> for BlobFileType {
    type Error = std::io::Error;

    fn try_from(value: &Bytes) -> Result<Self, Self::Error> {
        let file_format = FileFormat::from_bytes(value);

        match file_format {
            FileFormat::AnimatedPortableNetworkGraphics => Ok(Self::ImageApng),
            FileFormat::Av1ImageFileFormat => Ok(Self::ImageAvif),
            FileFormat::GraphicsInterchangeFormat => Ok(Self::ImageGif),
            FileFormat::JointPhotographicExpertsGroup => Ok(Self::ImageJpeg),
            FileFormat::Mpeg4Part14Video => Ok(Self::VideoMp4),
            FileFormat::OggMedia | FileFormat::OggTheora => Ok(Self::VideoOgg),
            FileFormat::PortableDocumentFormat => Ok(Self::ApplicationPdf),
            FileFormat::PortableNetworkGraphics => Ok(Self::ImagePng),
            FileFormat::ScalableVectorGraphics => Ok(Self::ImageSvgXml),
            FileFormat::PlainText => Ok(Self::TextPlain),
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

impl BlobFileType {
    pub fn extension(&self) -> &str {
        match self {
            Self::ApplicationPdf => "pdf",
            Self::ImageApng => "apng",
            Self::ImageAvif => "avif",
            Self::ImageBmp => "bmp",
            Self::ImageGif => "gif",
            Self::ImageIco => "ico",
            Self::ImageJpeg => "jpg",
            Self::ImagePng => "png",
            Self::ImageSvgXml => "svg",
            Self::ImageWebp => "webp",
            Self::TextPlain => "txt",
            Self::VideoMp4 => "mp4",
            Self::VideoOgg => "ogg",
            Self::VideoWebm => "webm",
        }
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
        ]
        .contains(self)
    }

    pub fn support_thumbnails(&self) -> bool {
        [
            Self::ApplicationPdf,
            Self::ImageApng,
            Self::ImageAvif,
            Self::ImageBmp,
            Self::ImageGif,
            Self::ImageIco,
            Self::ImageJpeg,
            Self::ImagePng,
            Self::ImageSvgXml,
            Self::ImageWebp,
            Self::VideoMp4,
            Self::VideoOgg,
            Self::VideoWebm,
        ]
        .contains(self)
    }
}
