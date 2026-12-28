use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use url::Url;
use uuid::Uuid;

use crate::enums::{BlobKind, FileNodeVisibility};
use crate::{commands, enums::BlobFileType};

use super::{Blob, Label, User};

#[derive(Deserialize, Serialize)]
pub struct FileNode<'a> {
    pub id: Uuid,
    pub user_id: Uuid,
    pub parent_id: Option<Uuid>,
    pub blob_id: Option<Uuid>,
    pub name: Cow<'a, str>,
    pub label_ids: Vec<Uuid>,
    pub visibility: FileNodeVisibility,
    pub is_file: bool,
    pub is_folder: bool,
    pub trashed_at: Option<OffsetDateTime>,
    pub created_at: OffsetDateTime,
    pub updated_at: Option<OffsetDateTime>,
}

impl FileNode<'_> {
    pub async fn user(&self) -> sqlx::Result<User<'_>> {
        commands::get_user_by_id(self.user_id).await
    }

    pub async fn parent(&self) -> sqlx::Result<Option<FileNode<'_>>> {
        Ok(if let Some(parent_id) = self.parent_id {
            Some(commands::get_folder_by_id(parent_id).await?)
        } else {
            None
        })
    }

    pub async fn blob(&self) -> sqlx::Result<Option<Blob<'_>>> {
        Ok(if let Some(blob_id) = self.blob_id {
            Some(commands::get_blob_by_id(blob_id).await?)
        } else {
            None
        })
    }

    pub async fn blob_file_type(&self) -> sqlx::Result<Option<BlobFileType>> {
        Ok(self.blob().await?.map(|blob| blob.file_type))
    }

    pub async fn blob_kind(&self) -> sqlx::Result<Option<BlobKind>> {
        Ok(self.blob().await?.map(|blob| blob.file_type.kind()))
    }

    pub async fn labels(&self) -> sqlx::Result<Vec<Label<'_>>> {
        if self.label_ids.is_empty() {
            return Ok(vec![]);
        }

        let user = self.user().await?;
        let labels = commands::get_labels(&user).await?;

        Ok(labels
            .into_iter()
            .filter(|label| self.label_ids.contains(&label.id))
            .collect())
    }

    async fn splitted_name(&self) -> sqlx::Result<(&str, Option<String>)> {
        Ok(match self.name.split_once('.') {
            Some((_, "")) | None => (&self.name, None),
            Some((name, extension)) => (name, Some(extension.to_owned())),
        })
    }

    pub async fn name_without_extension(&self) -> sqlx::Result<&str> {
        Ok(self.splitted_name().await?.0)
    }

    pub async fn extension(&self) -> sqlx::Result<Option<String>> {
        Ok(self.splitted_name().await?.1)
    }

    pub async fn url(&self) -> anyhow::Result<Option<Url>> {
        commands::get_file_url(self).await
    }

    pub async fn thumbnail_url(&self, width: u16, height: u16) -> anyhow::Result<Option<Url>> {
        commands::get_file_thumbnail_url(self, width, height).await
    }

    pub async fn is_trashed(&self) -> sqlx::Result<bool> {
        commands::file_node_is_trashed(self).await
    }

    pub fn is_visible_to(&self, user: Option<&User<'_>>) -> bool {
        match self.visibility {
            FileNodeVisibility::Public => true,
            FileNodeVisibility::Users => user.is_some(),
            FileNodeVisibility::Private => user.map(|u| u.id) == Some(self.user_id),
        }
    }

    pub fn with_user(self, user: &User<'_>) -> sqlx::Result<Self> {
        if self.user_id != user.id {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(self)
    }

    pub fn with_parent(self, parent: Option<&FileNode<'_>>) -> sqlx::Result<Self> {
        if self.parent_id != parent.map(|p| p.id) {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(self)
    }

    pub fn with_visibility_to(self, user: Option<&User<'_>>) -> sqlx::Result<Self> {
        if !self.is_visible_to(user) {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(self)
    }
}
