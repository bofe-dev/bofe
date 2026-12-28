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
    #[sqlx(rename = "application/atom+xml")]
    #[strum(serialize = "application/atom+xml")]
    ApplicationAtomXml,
    #[sqlx(rename = "application/dash+xml")]
    #[strum(serialize = "application/dash+xml")]
    ApplicationDashXml,
    #[sqlx(rename = "application/gml+xml")]
    #[strum(serialize = "application/gml+xml")]
    ApplicationGmlXml,
    #[sqlx(rename = "application/mathml+xml")]
    #[strum(serialize = "application/mathml+xml")]
    ApplicationMathmlXml,
    #[sqlx(rename = "application/pdf")]
    #[strum(serialize = "application/pdf")]
    ApplicationPdf,
    #[sqlx(rename = "application/pgp-keys")]
    #[strum(serialize = "application/pgp-keys")]
    ApplicationPgpKeys,
    #[sqlx(rename = "application/pgp-signature")]
    #[strum(serialize = "application/pgp-signature")]
    ApplicationPgpSignature,
    #[sqlx(rename = "application/postscript")]
    #[strum(serialize = "application/postscript")]
    ApplicationPostscript,
    #[sqlx(rename = "application/rtf")]
    #[strum(serialize = "application/rtf")]
    ApplicationRtf,
    #[sqlx(rename = "application/soap+xml")]
    #[strum(serialize = "application/soap+xml")]
    ApplicationSoapXml,
    #[sqlx(rename = "application/ttml+xml")]
    #[strum(serialize = "application/ttml+xml")]
    ApplicationTtmlXml,
    #[sqlx(rename = "application/vnd.google-earth.kml+xml")]
    #[strum(serialize = "application/vnd.google-earth.kml+xml")]
    ApplicationVndGoogleEarthKmlXml,
    #[sqlx(rename = "application/vnd.ms-wpl")]
    #[strum(serialize = "application/vnd.ms-wpl")]
    ApplicationVndMsWpl,
    #[sqlx(rename = "application/vnd.recordare.musicxml+xml")]
    #[strum(serialize = "application/vnd.recordare.musicxml+xml")]
    ApplicationVndRecordareMusicxmlXml,
    #[sqlx(rename = "application/xliff+xml")]
    #[strum(serialize = "application/xliff+xml")]
    ApplicationXliffXml,
    #[sqlx(rename = "application/xslt+xml")]
    #[strum(serialize = "application/xslt+xml")]
    ApplicationXsltXml,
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
    #[graphql(name = "AUDIO_X_M4A")]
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
    #[sqlx(rename = "model/iges")]
    #[strum(serialize = "model/iges")]
    ModelIges,
    #[sqlx(rename = "model/step")]
    #[strum(serialize = "model/step")]
    ModelStep,
    #[sqlx(rename = "model/vnd.collada+xml")]
    #[strum(serialize = "model/vnd.collada+xml")]
    ModelVndColladaXml,
    #[sqlx(rename = "model/vrml")]
    #[strum(serialize = "model/vrml")]
    ModelVrml,
    #[sqlx(rename = "model/x3d+xml")]
    #[strum(serialize = "model/x3d+xml")]
    ModelX3dXml,
    #[sqlx(rename = "text/calendar")]
    #[strum(serialize = "text/calendar")]
    TextCalendar,
    #[sqlx(rename = "text/html")]
    #[strum(serialize = "text/html")]
    TextHtml,
    #[sqlx(rename = "text/plain")]
    #[strum(serialize = "text/plain")]
    TextPlain,
    #[sqlx(rename = "text/vcard")]
    #[strum(serialize = "text/vcard")]
    TextVcard,
    #[sqlx(rename = "text/vtt")]
    #[strum(serialize = "text/vtt")]
    TextVtt,
    #[sqlx(rename = "text/xml")]
    #[strum(serialize = "text/xml")]
    TextXml,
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
    #[graphql(name = "VIDEO_X_M4V")]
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
            FileFormat::Atom => Ok(Self::ApplicationAtomXml),
            FileFormat::Av1ImageFileFormat => Ok(Self::ImageAvif),
            FileFormat::CollaborativeDesignActivity => Ok(Self::ModelVndColladaXml),
            FileFormat::Extensible3d => Ok(Self::ModelX3dXml),
            FileFormat::ExtensibleMarkupLanguage => Ok(Self::TextXml),
            FileFormat::ExtensibleStylesheetLanguageTransformations => Ok(Self::ApplicationXsltXml),
            FileFormat::FreeLosslessAudioCodec => Ok(Self::AudioFlac),
            FileFormat::GeographyMarkupLanguage => Ok(Self::ApplicationGmlXml),
            FileFormat::GraphicsInterchangeFormat => Ok(Self::ImageGif),
            FileFormat::HypertextMarkupLanguage => Ok(Self::TextHtml),
            FileFormat::Icalendar | FileFormat::Vcalendar => Ok(Self::TextCalendar),
            FileFormat::InitialGraphicsExchangeSpecification => Ok(Self::ModelIges),
            FileFormat::JointPhotographicExpertsGroup => Ok(Self::ImageJpeg),
            FileFormat::JpegXl => Ok(Self::ImageJxl),
            FileFormat::KeyholeMarkupLanguage => Ok(Self::ApplicationVndGoogleEarthKmlXml),
            FileFormat::MathematicalMarkupLanguage => Ok(Self::ApplicationMathmlXml),
            FileFormat::Mpeg12AudioLayer3 => Ok(Self::AudioMpeg),
            FileFormat::Mpeg4Part14Audio => Ok(Self::AudioMp4),
            FileFormat::Mpeg4Part14Video => Ok(Self::VideoMp4),
            FileFormat::MpegDashMpd => Ok(Self::ApplicationDashXml),
            FileFormat::Musicxml => Ok(Self::ApplicationVndRecordareMusicxmlXml),
            FileFormat::OggFlac | FileFormat::OggSpeex | FileFormat::OggVorbis => Ok(Self::AudioOgg),
            FileFormat::OggMedia | FileFormat::OggTheora => Ok(Self::VideoOgg),
            FileFormat::OggOpus => Ok(Self::AudioOpus),
            FileFormat::PgpPrivateKeyBlock | FileFormat::PgpPublicKeyBlock => Ok(Self::ApplicationPgpKeys),
            FileFormat::PgpSignature => Ok(Self::ApplicationPgpSignature),
            FileFormat::PortableDocumentFormat => Ok(Self::ApplicationPdf),
            FileFormat::PortableNetworkGraphics => Ok(Self::ImagePng),
            FileFormat::Postscript => Ok(Self::ApplicationPostscript),
            FileFormat::RichTextFormat => Ok(Self::ApplicationRtf),
            FileFormat::ScalableVectorGraphics => Ok(Self::ImageSvgXml),
            FileFormat::SimpleObjectAccessProtocol => Ok(Self::ApplicationSoapXml),
            FileFormat::StandardForTheExchangeOfProductModelData => Ok(Self::ModelStep),
            FileFormat::TimedTextMarkupLanguage => Ok(Self::ApplicationTtmlXml),
            FileFormat::Vcard => Ok(Self::TextVcard),
            FileFormat::VirtualRealityModelingLanguage => Ok(Self::ModelVrml),
            FileFormat::WaveformAudio => Ok(Self::AudioVndWave),
            FileFormat::WebVideoTextTracks => Ok(Self::TextVtt),
            FileFormat::Webm => Ok(Self::VideoWebm),
            FileFormat::Webp => Ok(Self::ImageWebp),
            FileFormat::WindowsBitmap => Ok(Self::ImageBmp),
            FileFormat::WindowsIcon => Ok(Self::ImageIco),
            FileFormat::WindowsMediaPlaylist => Ok(Self::ApplicationVndMsWpl),
            FileFormat::XmlLocalizationInterchangeFileFormat => Ok(Self::ApplicationXliffXml),
            FileFormat::AdvancedStreamRedirector
            | FileFormat::Bittorrent
            | FileFormat::BmfontAscii
            | FileFormat::ClojureScript
            | FileFormat::DrawingExchangeFormatAscii
            | FileFormat::EncapsulatedPostscript
            | FileFormat::Fictionbook
            | FileFormat::FigletFont
            | FileFormat::Glyphs
            | FileFormat::GpsExchangeFormat
            | FileFormat::InterQuakeExport
            | FileFormat::JsonFeed
            | FileFormat::Latex
            | FileFormat::LuaScript
            | FileFormat::MayaAscii
            | FileFormat::MicrosoftVisualStudioSolution
            | FileFormat::Model3dAscii
            | FileFormat::Mp3Url
            | FileFormat::MsDosBatch
            | FileFormat::PemCertificate
            | FileFormat::PemCertificateSigningRequest
            | FileFormat::PemPrivateKey
            | FileFormat::PemPublicKey
            | FileFormat::PerlScript
            | FileFormat::PgpMessage
            | FileFormat::PgpSignedMessage
            | FileFormat::PlainText
            | FileFormat::PolygonAscii
            | FileFormat::PythonScript
            | FileFormat::ReallySimpleSyndication
            | FileFormat::RubyScript
            | FileFormat::ShellScript
            | FileFormat::ShoutcastPlaylist
            | FileFormat::StereolithographyAscii
            | FileFormat::SubripText
            | FileFormat::TiledMapXml
            | FileFormat::TiledTilesetXml
            | FileFormat::ToolCommandLanguageScript
            | FileFormat::TrainingCenterXml
            | FileFormat::UniversalSceneDescriptionAscii
            | FileFormat::UniversalSubtitleFormat
            | FileFormat::WebassemblyText
            | FileFormat::XmlShareablePlaylistFormat
            | FileFormat::XPixmap => Ok(Self::TextPlain),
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
            BlobFileType::ApplicationAtomXml => Self::Atom,
            BlobFileType::ApplicationDashXml => Self::MpegDashMpd,
            BlobFileType::ApplicationGmlXml => Self::GeographyMarkupLanguage,
            BlobFileType::ApplicationMathmlXml => Self::MathematicalMarkupLanguage,
            BlobFileType::ApplicationPdf => Self::PortableDocumentFormat,
            BlobFileType::ApplicationPgpKeys => Self::PgpPublicKeyBlock,
            BlobFileType::ApplicationPgpSignature => Self::PgpSignature,
            BlobFileType::ApplicationPostscript => Self::Postscript,
            BlobFileType::ApplicationRtf => Self::RichTextFormat,
            BlobFileType::ApplicationSoapXml => Self::SimpleObjectAccessProtocol,
            BlobFileType::ApplicationTtmlXml => Self::TimedTextMarkupLanguage,
            BlobFileType::ApplicationVndGoogleEarthKmlXml => Self::KeyholeMarkupLanguage,
            BlobFileType::ApplicationVndMsWpl => Self::WindowsMediaPlaylist,
            BlobFileType::ApplicationVndRecordareMusicxmlXml => Self::Musicxml,
            BlobFileType::ApplicationXliffXml => Self::XmlLocalizationInterchangeFileFormat,
            BlobFileType::ApplicationXsltXml => Self::ExtensibleStylesheetLanguageTransformations,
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
            BlobFileType::ModelIges => Self::InitialGraphicsExchangeSpecification,
            BlobFileType::ModelStep => Self::StandardForTheExchangeOfProductModelData,
            BlobFileType::ModelVndColladaXml => Self::CollaborativeDesignActivity,
            BlobFileType::ModelVrml => Self::VirtualRealityModelingLanguage,
            BlobFileType::ModelX3dXml => Self::Extensible3d,
            BlobFileType::TextCalendar => Self::Icalendar,
            BlobFileType::TextHtml => Self::HypertextMarkupLanguage,
            BlobFileType::TextPlain => Self::PlainText,
            BlobFileType::TextVcard => Self::Vcard,
            BlobFileType::TextVtt => Self::WebVideoTextTracks,
            BlobFileType::TextXml => Self::ExtensibleMarkupLanguage,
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
        !matches!(self, Self::Audio)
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
            BlobFileType::ApplicationAtomXml
            | BlobFileType::ApplicationDashXml
            | BlobFileType::ApplicationGmlXml
            | BlobFileType::ApplicationMathmlXml
            | BlobFileType::ApplicationPgpKeys
            | BlobFileType::ApplicationPgpSignature
            | BlobFileType::ApplicationPostscript
            | BlobFileType::ApplicationRtf
            | BlobFileType::ApplicationSoapXml
            | BlobFileType::ApplicationTtmlXml
            | BlobFileType::ApplicationVndGoogleEarthKmlXml
            | BlobFileType::ApplicationVndMsWpl
            | BlobFileType::ApplicationVndRecordareMusicxmlXml
            | BlobFileType::ApplicationXliffXml
            | BlobFileType::ApplicationXsltXml
            | BlobFileType::ModelIges
            | BlobFileType::ModelStep
            | BlobFileType::ModelVndColladaXml
            | BlobFileType::ModelVrml
            | BlobFileType::ModelX3dXml
            | BlobFileType::TextCalendar
            | BlobFileType::TextHtml
            | BlobFileType::TextPlain
            | BlobFileType::TextVcard
            | BlobFileType::TextVtt
            | BlobFileType::TextXml => Self::Text,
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
        assert_eq!(BlobKind::from(BlobFileType::ApplicationAtomXml), BlobKind::Text);
        assert_eq!(BlobKind::from(BlobFileType::AudioMpeg), BlobKind::Audio);
        assert_eq!(BlobKind::from(BlobFileType::ImageJpeg), BlobKind::Image);
        assert_eq!(BlobKind::from(BlobFileType::ModelVrml), BlobKind::Text);
        assert_eq!(BlobKind::from(BlobFileType::VideoMp4), BlobKind::Video);
    }

    #[test]
    fn blob_file_type_try_from_maps_standard_text_formats_to_their_own_types() {
        let cases: &[(&[u8], BlobFileType)] = &[
            (b"<feed", BlobFileType::ApplicationAtomXml),
            (b"<MPD", BlobFileType::ApplicationDashXml),
            (b"<gml", BlobFileType::ApplicationGmlXml),
            (b"<math", BlobFileType::ApplicationMathmlXml),
            (
                b"-----BEGIN PGP PRIVATE KEY BLOCK-----",
                BlobFileType::ApplicationPgpKeys,
            ),
            (
                b"-----BEGIN PGP PUBLIC KEY BLOCK-----",
                BlobFileType::ApplicationPgpKeys,
            ),
            (b"-----BEGIN PGP SIGNATURE-----", BlobFileType::ApplicationPgpSignature),
            (b"%!", BlobFileType::ApplicationPostscript),
            (b"{\\rtf1", BlobFileType::ApplicationRtf),
            (b"<soap", BlobFileType::ApplicationSoapXml),
            (
                b"<tt xmlns=\"http://www.w3.org/ns/ttml\"",
                BlobFileType::ApplicationTtmlXml,
            ),
            (b"<kml", BlobFileType::ApplicationVndGoogleEarthKmlXml),
            (b"<?wpl version=\"1.0\"?>", BlobFileType::ApplicationVndMsWpl),
            (b"<score-partwise", BlobFileType::ApplicationVndRecordareMusicxmlXml),
            (b"<xliff", BlobFileType::ApplicationXliffXml),
            (b"<xsl", BlobFileType::ApplicationXsltXml),
            (b"ISO-10303-21;", BlobFileType::ModelStep),
            (b"<COLLADA", BlobFileType::ModelVndColladaXml),
            (b"#VRML V2.0 utf8", BlobFileType::ModelVrml),
            (b"<X3D", BlobFileType::ModelX3dXml),
        ];

        for &(bytes, expected) in cases {
            assert_eq!(BlobFileType::try_from(&Bytes::from_static(bytes)).unwrap(), expected);
        }

        let mut iges = vec![b' '; 72];
        iges.extend_from_slice(b"S      1\n");
        assert_eq!(
            BlobFileType::try_from(&Bytes::from(iges)).unwrap(),
            BlobFileType::ModelIges
        );
    }

    #[test]
    fn blob_file_type_try_from_maps_non_standard_text_types_to_text_plain() {
        let cases: &[&[u8]] = &[
            b"#!/usr/bin/env clojure\n(println \"hello\")\n",
            b"#!/usr/bin/env python\nprint(\"hello\")\n",
            b"#!/usr/bin/env ruby\nputs \"hello\"\n",
            b"#!/bin/sh\necho hello\n",
            b"#!/usr/bin/env lua\nprint(\"hello\")\n",
            b"#!/usr/bin/env perl\nprint \"hello\\n\";\n",
            b"#!/usr/bin/env tclsh\nputs hello\n",
            b"@echo off\necho hello\n",
            b"\\documentclass{article}\n",
            b"3dmodel\n",
            b"(module\n",
            b"<ASX",
            b"d8:announce",
            b"info face=",
            b"  0\nSECTION",
            b"%!PS-Adobe-3.0 EPSF-3.0",
            b"<FictionBook",
            b"flf2a",
            b"{\n.appVersion = \"",
            b"<gpx",
            b"# Inter-Quake Export",
            b"//Maya ASCII",
            b"Microsoft Visual Studio Solution File, Format Version ",
            b"#EXTM3U",
            b"-----BEGIN CERTIFICATE-----",
            b"-----BEGIN CERTIFICATE REQUEST-----",
            b"-----BEGIN PRIVATE KEY-----",
            b"-----BEGIN PUBLIC KEY-----",
            b"-----BEGIN PGP MESSAGE-----",
            b"-----BEGIN PGP SIGNED MESSAGE-----",
            b"ply\nformat ascii",
            b"<rss",
            b"[playlist]\n",
            b"solid ",
            b"1\n00:",
            b"<map",
            b"<tileset",
            b"<TrainingCenterDatabase",
            b"#usda 1.0",
            b"<USFSubtitles",
            b"<playlist",
            b"/* XPM */",
        ];

        for &bytes in cases {
            assert_eq!(
                BlobFileType::try_from(&Bytes::from_static(bytes)).unwrap(),
                BlobFileType::TextPlain
            );
        }
    }

    #[test]
    fn blob_file_type_try_from_maps_jpeg_xl_signature() {
        let bytes = Bytes::from_static(b"\xFF\x0A");
        assert_eq!(BlobFileType::try_from(&bytes).unwrap(), BlobFileType::ImageJxl,);
    }

    #[test]
    fn blob_file_type_maps_media_types_to_direct_mime_types_and_extensions() {
        for (file_type, mime_type, extension) in [
            (BlobFileType::ApplicationAtomXml, "application/atom+xml", "atom"),
            (BlobFileType::ApplicationDashXml, "application/dash+xml", "mpd"),
            (BlobFileType::ApplicationGmlXml, "application/gml+xml", "gml"),
            (BlobFileType::ApplicationMathmlXml, "application/mathml+xml", "mathml"),
            (BlobFileType::ApplicationPgpKeys, "application/pgp-keys", "asc"),
            (
                BlobFileType::ApplicationPgpSignature,
                "application/pgp-signature",
                "asc",
            ),
            (BlobFileType::ApplicationPostscript, "application/postscript", "ps"),
            (BlobFileType::ApplicationRtf, "application/rtf", "rtf"),
            (BlobFileType::ApplicationSoapXml, "application/soap+xml", "soap"),
            (BlobFileType::ApplicationTtmlXml, "application/ttml+xml", "ttml"),
            (
                BlobFileType::ApplicationVndGoogleEarthKmlXml,
                "application/vnd.google-earth.kml+xml",
                "kml",
            ),
            (BlobFileType::ApplicationVndMsWpl, "application/vnd.ms-wpl", "wpl"),
            (
                BlobFileType::ApplicationVndRecordareMusicxmlXml,
                "application/vnd.recordare.musicxml+xml",
                "musicxml",
            ),
            (BlobFileType::ApplicationXliffXml, "application/xliff+xml", "xlf"),
            (BlobFileType::ApplicationXsltXml, "application/xslt+xml", "xsl"),
            (BlobFileType::AudioAac, "audio/aac", "aac"),
            (BlobFileType::AudioFlac, "audio/flac", "flac"),
            (BlobFileType::AudioXM4a, "audio/x-m4a", "m4a"),
            (BlobFileType::AudioMp4, "audio/mp4", "mp4"),
            (BlobFileType::AudioMpeg, "audio/mpeg", "mp3"),
            (BlobFileType::AudioOgg, "audio/ogg", "ogg"),
            (BlobFileType::AudioOpus, "audio/opus", "opus"),
            (BlobFileType::AudioVndWave, "audio/vnd.wave", "wav"),
            (BlobFileType::ImageJxl, "image/jxl", "jxl"),
            (BlobFileType::ModelIges, "model/iges", "iges"),
            (BlobFileType::ModelStep, "model/step", "step"),
            (BlobFileType::ModelVndColladaXml, "model/vnd.collada+xml", "dae"),
            (BlobFileType::ModelVrml, "model/vrml", "wrl"),
            (BlobFileType::ModelX3dXml, "model/x3d+xml", "x3d"),
            (BlobFileType::TextCalendar, "text/calendar", "ics"),
            (BlobFileType::TextHtml, "text/html", "html"),
            (BlobFileType::TextVcard, "text/vcard", "vcf"),
            (BlobFileType::TextVtt, "text/vtt", "vtt"),
            (BlobFileType::TextXml, "text/xml", "xml"),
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
            BlobFileType::TextPlain,
            BlobFileType::TextHtml,
            BlobFileType::TextXml,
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
