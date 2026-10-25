use bofe_core::commands;
use bofe_core::models::FileApplication;
use clap::Subcommand;
use uuid::Uuid;

#[derive(Subcommand)]
pub enum FileApplicationSubcommands {
    Create {
        #[arg(short, long)]
        params: String,
    },
    Update {
        #[arg(short, long)]
        id: Uuid,
        #[arg(short, long)]
        params: String,
    },
    List,
    Delete {
        #[arg(short, long)]
        id: Uuid,
    },
}

pub fn print_file_application(file_application: &FileApplication<'_>) {
    println!(
        "ID: {}\nName: {}\nURL: {}\nFile types: {}\n Can create: {}\nCan update: {}\nDeprecated: {}\nEnvironment variables:\nFILE_APP_ID={}\nFILE_APP_JWE_SECRET={}\nFILE_APP_JWT_SECRET={}\n",
        file_application.id,
        file_application.name,
        file_application.url(),
        file_application
            .accepted_files
            .iter()
            .map(|accepted_file| serde_json::to_string(accepted_file).expect("Could not serialize accepted file"))
            .collect::<Vec<_>>()
            .join(", "),
        file_application.can_create,
        file_application.can_update,
        file_application.is_deprecated(),
        file_application.id,
        file_application.jwe_secret_base64(),
        file_application.jwt_secret_base64(),
    );
}

pub async fn handle_file_application_subcommand(subcommand: &FileApplicationSubcommands) {
    match subcommand {
        FileApplicationSubcommands::Create { params } => {
            let params = serde_json::from_str(params).expect("Could not deserialize params");

            let file_application = commands::insert_file_application(params)
                .await
                .expect("Could not create file application");

            println!("File application created successfully.\n");
            print_file_application(&file_application);
        }
        FileApplicationSubcommands::Update { id, params } => {
            let file_application = commands::get_file_application_by_id(*id)
                .await
                .expect("Could not get file application");
            let params = serde_json::from_str(params).expect("Could not deserialize params");

            let updated_file_application = commands::update_file_application(&file_application, params)
                .await
                .expect("Could not update file application");

            println!("File application updated successfully.\n");
            print_file_application(&updated_file_application);
        }
        FileApplicationSubcommands::List => {
            let file_applications = commands::get_file_applications(None, None, None)
                .await
                .expect("Could not get file applications");

            let file_applications_len = file_applications.len();

            println!(
                "{} file application{} found.\n",
                file_applications_len,
                if file_applications_len != 1 { "s" } else { "" }
            );

            for file_application in file_applications {
                print_file_application(&file_application);
            }
        }
        FileApplicationSubcommands::Delete { id } => {
            let file_application = commands::get_file_application_by_id(*id)
                .await
                .expect("Could not get file application");

            commands::delete_file_application(&file_application)
                .await
                .expect("Could not delete file application");

            println!("File application deleted successfully.");
        }
    }
}
