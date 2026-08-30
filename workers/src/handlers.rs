use apalis::prelude::BoxDynError;

use bofe_core::commands;
use bofe_core::jobs::NewUserJob;

use crate::mailer::{self, admin_mailer};

pub async fn new_user(job: NewUserJob) -> Result<(), BoxDynError> {
    let user = commands::get_user_by_id(job.user_id).await?;

    let _ = admin_mailer::send_new_user_email(&user).await;

    mailer::send_welcome_email(&user).await?;

    Ok(())
}
