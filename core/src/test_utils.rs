use std::net::IpAddr;
use std::str::FromStr;

use bytes::Bytes;
use fake::faker::internet::en::{FreeEmail, IP, Password, Username};
use fake::faker::name::en::Name;
use fake::faker::time::en::DateTimeBefore;
use fake::uuid::UUIDv4;
use fake::{Dummy, Fake, Faker};
use rand::seq::IteratorRandom;
use strum::IntoEnumIterator;
use time::{Date, OffsetDateTime};
use url::Url;
use uuid::Uuid;

use crate::commands;
use crate::enums::{BlobFileType, ConfirmationAction, CountryCode, FileNodeVisibility, LanguageCode};
use crate::models::{Application, Blob, Confirmation, Favorite, FileApplication, FileNode, Label, Session, User};
use crate::params::*;
use crate::types::ColorCode;

pub fn fake_birthdate() -> Date {
    DateTimeBefore(OffsetDateTime::now_utc())
        .fake::<OffsetDateTime>()
        .date()
}

pub fn fake_confirmation_action() -> ConfirmationAction {
    ConfirmationAction::iter().choose(&mut rand::rng()).unwrap()
}

pub fn fake_country_code() -> CountryCode {
    CountryCode::iter().choose(&mut rand::rng()).unwrap()
}

pub fn fake_email() -> String {
    let email: String = FreeEmail().fake_with_rng(&mut rand::rng());

    format!("{}{}", commands::random_numeric_string(2), email)
}

pub fn fake_text_bytes() -> Bytes {
    Bytes::from(fake_name())
}

pub fn fake_mp4_bytes(handler: &[u8; 4]) -> Bytes {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"\0\0\0\x0Cftypisom");
    bytes.extend_from_slice(b"\0\0\0\x14hdlr");
    bytes.extend_from_slice(&[0; 8]);
    bytes.extend_from_slice(handler);
    Bytes::from(bytes)
}

pub fn fake_ogg_bytes(codec: &[u8]) -> Bytes {
    let mut bytes = vec![0; 28];
    bytes[..4].copy_from_slice(b"OggS");
    bytes.extend_from_slice(codec);
    Bytes::from(bytes)
}

pub fn fake_png_bytes() -> Bytes {
    let image = image::DynamicImage::ImageRgb8(image::RgbImage::new(1, 1));
    let mut content = std::io::Cursor::new(Vec::new());

    image
        .write_to(&mut content, image::ImageFormat::Png)
        .expect("Could not encode test image");

    Bytes::from(content.into_inner())
}

pub fn fake_file_node_visibility() -> FileNodeVisibility {
    FileNodeVisibility::iter().choose(&mut rand::rng()).unwrap()
}

pub fn fake_ip_addr() -> IpAddr {
    IP().fake_with_rng(&mut rand::rng())
}

pub fn fake_language_code() -> LanguageCode {
    LanguageCode::iter().choose(&mut rand::rng()).unwrap()
}

pub fn fake_name() -> String {
    let mut name: String = Name().fake_with_rng(&mut rand::rng());

    name.truncate(255);

    name
}

pub fn fake_password() -> String {
    Password(6..255).fake_with_rng(&mut rand::rng())
}

pub fn fake_username() -> String {
    let mut username: String = Username().fake_with_rng(&mut rand::rng());
    let suffix = commands::random_numeric_string(2);

    username.truncate(16 - suffix.len());

    username + &suffix
}

pub fn fake_url() -> Url {
    Url::dummy_with_rng(&Faker, &mut rand::rng())
}

pub fn fake_uuid() -> Uuid {
    UUIDv4.fake_with_rng(&mut rand::rng())
}

pub async fn insert_test_application<'a>() -> Application<'a> {
    let name = fake_name();

    commands::insert_application(ApplicationParams { name, deprecate: false })
        .await
        .expect("Could not insert application")
}

pub async fn insert_test_blob<'a>() -> Blob<'a> {
    let content = fake_text_bytes();

    commands::get_or_insert_blob(&content)
        .await
        .expect("Could not insert blob")
}

pub async fn insert_test_image_blob<'a>() -> Blob<'a> {
    let content = fake_png_bytes();

    commands::get_or_insert_blob(&content)
        .await
        .expect("Could not insert test image blob")
}

pub async fn insert_test_confirmation<'a>(action: Option<ConfirmationAction>) -> Confirmation<'a> {
    let user = insert_test_user(None).await;

    let action = if let Some(action) = action {
        action
    } else {
        fake_confirmation_action()
    };

    commands::insert_confirmation(&user, action)
        .await
        .expect("Could not insert confirmation")
}

pub async fn insert_test_file_application<'a>() -> FileApplication<'a> {
    let name = fake_name();
    let url = fake_url();

    commands::insert_file_application(FileApplicationParams {
        name,
        url,
        accepted_files: vec![FileApplicationAcceptedFileParams {
            extensions: vec!["jpg".to_owned(), "jpeg".to_owned()],
            file_type: BlobFileType::ImageJpeg,
        }],
        can_create: false,
        can_update: false,
        deprecate: false,
    })
    .await
    .expect("Could not insert file application")
}

pub async fn insert_test_favorite(user: Option<&User<'_>>) -> Favorite {
    let user = if let Some(user) = user {
        user
    } else {
        &insert_test_user(None).await
    };
    let file_node = insert_test_file(Some(user)).await;

    commands::insert_favorite(user, &file_node)
        .await
        .expect("Could not insert favorite")
}

pub async fn insert_test_favorites(user: Option<&User<'_>>, count: usize) -> Vec<Favorite> {
    futures::future::join_all((0..count).map(|_| insert_test_favorite(user))).await
}

pub async fn insert_test_label<'a>(user: Option<&User<'_>>) -> Label<'a> {
    let user = if let Some(user) = user {
        user
    } else {
        &insert_test_user(None).await
    };
    let name = fake_name();

    commands::insert_label(
        user,
        LabelParams {
            name,
            color_code: ColorCode::from_str("#999").unwrap(),
        },
    )
    .await
    .expect("Could not insert label")
}

pub async fn insert_test_labels<'a>(user: Option<&User<'_>>, count: usize) -> Vec<Label<'a>> {
    futures::future::join_all((0..count).map(|_| insert_test_label(user))).await
}

pub async fn insert_test_file<'a>(user: Option<&User<'_>>) -> FileNode<'a> {
    let user = if let Some(user) = user {
        user
    } else {
        &insert_test_user(None).await
    };
    let blob = insert_test_blob().await;
    let name = fake_name();

    commands::insert_file(user, None, &blob, &name)
        .await
        .expect("Could not insert file")
}

pub async fn insert_test_files<'a>(user: Option<&User<'_>>, count: usize) -> Vec<FileNode<'a>> {
    futures::future::join_all((0..count).map(|_| insert_test_file(user))).await
}

pub async fn insert_test_folder<'a>(user: Option<&User<'_>>, parent: Option<&FileNode<'_>>) -> FileNode<'a> {
    let (user, parent_id, visibility) = if let Some(user) = user
        && let Some(parent) = parent
    {
        (user, Some(parent.id), parent.visibility)
    } else if let Some(user) = user {
        (user, None, fake_file_node_visibility())
    } else if let Some(parent) = parent {
        (&parent.user().await.unwrap(), Some(parent.id), parent.visibility)
    } else {
        (&insert_test_user(None).await, None, fake_file_node_visibility())
    };

    let name = fake_name();

    commands::insert_folder(
        user,
        FolderParams {
            parent_id,
            name,
            visibility,
            label_ids: vec![],
        },
    )
    .await
    .expect("Could not insert folder")
}

pub async fn insert_test_folders<'a>(
    user: Option<&User<'_>>,
    parent: Option<&FileNode<'_>>,
    count: usize,
) -> Vec<FileNode<'a>> {
    futures::future::join_all((0..count).map(|_| insert_test_folder(user, parent))).await
}

pub async fn insert_test_session<'a>() -> Session<'a> {
    let application = insert_test_application().await;
    let ip_address = fake_ip_addr();
    let password = fake_password();
    let user = insert_test_user(Some(&password)).await;

    commands::insert_session(
        &application,
        &ip_address,
        SessionParams {
            username_or_email: user.username.to_string(),
            password,
        },
    )
    .await
    .expect("Could not insert session")
}

pub async fn insert_test_user<'a>(password: Option<&str>) -> User<'a> {
    let username = fake_username();
    let email = fake_email();
    let full_name = fake_name();
    let birthdate = fake_birthdate();
    let language_code = fake_language_code();
    let country_code = fake_country_code();

    let password = if let Some(password) = password {
        password.to_owned()
    } else {
        fake_password()
    };

    commands::insert_user(UserParams {
        username,
        email,
        password,
        full_name,
        birthdate,
        language_code,
        country_code,
    })
    .await
    .expect("Could not insert user")
}
