use bofe_core::models::{Application, FileApplication};
use clap::{Parser, Subcommand};

use bofe_core::commands;
use bofe_core::graphql::{GraphqlSchema, GraphqlSchemaExt};
use bofe_core::params::{ApplicationParams, FileApplicationAcceptedFileParams, FileApplicationParams};
use uuid::Uuid;

#[derive(Parser)]
#[command(version)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: CliCommand,
}

#[derive(Subcommand)]
enum CliCommand {
    Applications {
        #[command(subcommand)]
        command: ApplicationsCommand,
    },
    FileApplications {
        #[command(subcommand)]
        command: FileApplicationsCommand,
    },
    GraphqlSchema,
    Users {
        #[command(subcommand)]
        command: UsersCommand,
    },
}

#[derive(Subcommand)]
enum ApplicationsCommand {
    Create {
        #[arg(short, long)]
        name: String,
    },

    Update {
        #[arg(short, long)]
        id: Uuid,
        #[arg(short, long)]
        name: Option<String>,
        #[arg(short, long)]
        deprecate: Option<bool>,
    },
    List,
    Delete {
        #[arg(short, long)]
        id: Uuid,
    },
}

#[derive(Subcommand)]
enum FileApplicationsCommand {
    Create {
        #[arg(short, long)]
        name: String,
        #[arg(short, long, value_delimiter = ',')]
        accepted_files: Vec<String>,
        #[arg(short, long, default_value = "false")]
        can_write: bool,
    },

    Update {
        #[arg(short, long)]
        id: Uuid,
        #[arg(short, long)]
        name: Option<String>,
        #[arg(short, long, value_delimiter = ',')]
        accepted_files: Option<Vec<String>>,
        #[arg(short, long)]
        can_write: Option<bool>,
        #[arg(short, long)]
        deprecate: Option<bool>,
    },
    List,
    Delete {
        #[arg(short, long)]
        id: Uuid,
    },
}

#[derive(Subcommand)]
enum UsersCommand {
    Get {
        #[arg(short, long)]
        username: String,
    },
    Disable {
        #[arg(short, long)]
        id: Uuid,
    },
}

fn print_application(application: &Application<'_>) {
    println!(
        "ID: {}\nName: {}\nDeprecated: {}\nEnvironment variables:\nAPP_ID={}\nAPP_JWE_SECRET={}\nAPP_JWT_SECRET={}\n",
        application.id,
        application.name,
        application.is_deprecated(),
        application.id,
        application.jwe_secret_base64(),
        application.jwt_secret_base64(),
    );
}

fn print_file_application(file_application: &FileApplication<'_>) {
    println!(
        "ID: {}\nName: {}\nFile types: {}\nCan write: {}\nDeprecated: {}
Environment variables:\nFILE_APP_ID={}\nFILE_APP_JWE_SECRET={}\nFILE_APP_JWT_SECRET={}\n",
        file_application.id,
        file_application.name,
        file_application
            .accepted_files
            .iter()
            .map(|accepted_file| serde_json::to_string(accepted_file).expect("Could not serialize accepted file"))
            .collect::<Vec<_>>()
            .join(", "),
        file_application.can_write,
        file_application.is_deprecated(),
        file_application.id,
        file_application.jwe_secret_base64(),
        file_application.jwt_secret_base64(),
    );
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match &cli.command {
        CliCommand::Applications {
            command: ApplicationsCommand::Create { name },
        } => {
            let application = commands::insert_application(ApplicationParams {
                name: name.clone(),
                deprecate: false,
            })
            .await
            .expect("Could not create application");

            println!("Application created successfully.\n");
            print_application(&application);
        }
        CliCommand::Applications {
            command: ApplicationsCommand::Update { id, name, deprecate },
        } => {
            let application = commands::get_application_by_id(*id)
                .await
                .expect("Could not get application");

            let name = name.clone().unwrap_or_else(|| application.name.to_string());
            let deprecate = deprecate.unwrap_or_else(|| application.is_deprecated());

            let updated_application = commands::update_application(&application, ApplicationParams { name, deprecate })
                .await
                .expect("Could not update application");

            println!("Application updated successfully.\n");
            print_application(&updated_application);
        }
        CliCommand::Applications {
            command: ApplicationsCommand::List,
        } => {
            let applications = commands::get_all_applications()
                .await
                .expect("Could not get applications");

            let applications_len = applications.len();

            println!(
                "{} application{} found.\n",
                applications_len,
                if applications_len != 1 { "s" } else { "" }
            );

            for application in applications {
                print_application(&application);
            }
        }
        CliCommand::Applications {
            command: ApplicationsCommand::Delete { id },
        } => {
            let application = commands::get_application_by_id(*id)
                .await
                .expect("Could not get application");

            commands::delete_application(&application)
                .await
                .expect("Could not delete application");

            println!("Application deleted successfully.");
        }
        CliCommand::FileApplications {
            command:
                FileApplicationsCommand::Create {
                    name,
                    accepted_files,
                    can_write,
                },
        } => {
            let accepted_files = accepted_files
                .iter()
                .map(|accepted_file| serde_json::from_str(accepted_file).expect("Could not deserialize accepted file"))
                .collect::<Vec<_>>();

            let file_application = commands::insert_file_application(FileApplicationParams {
                name: name.clone(),
                accepted_files,
                can_write: *can_write,
                deprecate: false,
            })
            .await
            .expect("Could not create file application");

            println!("File application created successfully.\n");
            print_file_application(&file_application);
        }
        CliCommand::FileApplications {
            command:
                FileApplicationsCommand::Update {
                    id,
                    name,
                    accepted_files,
                    can_write,
                    deprecate,
                },
        } => {
            let file_application = commands::get_file_application_by_id(*id)
                .await
                .expect("Could not get file application");

            let name = name.clone().unwrap_or_else(|| file_application.name.to_string());

            let accepted_files = accepted_files.as_ref().map_or_else(
                || {
                    file_application
                        .accepted_files
                        .iter()
                        .map(|accepted_file| FileApplicationAcceptedFileParams {
                            file_type: accepted_file.file_type,
                            extensions: accepted_file.extensions.to_vec(),
                        })
                        .collect::<Vec<_>>()
                },
                |af| {
                    af.iter()
                        .map(|accepted_file| {
                            serde_json::from_str(accepted_file).expect("Could not deserialize accepted file")
                        })
                        .collect::<Vec<_>>()
                },
            );

            let can_write = can_write.unwrap_or_else(|| file_application.can_write);
            let deprecate = deprecate.unwrap_or_else(|| file_application.is_deprecated());

            let updated_file_application = commands::update_file_application(
                &file_application,
                FileApplicationParams {
                    name,
                    accepted_files,
                    can_write,
                    deprecate,
                },
            )
            .await
            .expect("Could not update file application");

            println!("File application updated successfully.\n");
            print_file_application(&updated_file_application);
        }
        CliCommand::FileApplications {
            command: FileApplicationsCommand::List,
        } => {
            let file_applications = commands::get_all_file_applications()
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
        CliCommand::FileApplications {
            command: FileApplicationsCommand::Delete { id },
        } => {
            let file_application = commands::get_file_application_by_id(*id)
                .await
                .expect("Could not get file application");

            commands::delete_file_application(&file_application)
                .await
                .expect("Could not delete file application");

            println!("File application deleted successfully.");
        }
        CliCommand::GraphqlSchema => {
            let graphql_schema = GraphqlSchema::builder().finish();

            println!("{}", graphql_schema.sdl());
        }
        CliCommand::Users {
            command: UsersCommand::Get { username },
        } => {
            let user = commands::get_user_by_username(username)
                .await
                .expect("Could not get user");

            println!("{}", serde_json::to_string_pretty(&user).unwrap());
        }
        CliCommand::Users {
            command: UsersCommand::Disable { id },
        } => {
            let user = commands::get_user_by_id(*id).await.expect("Could not get user");

            let disabled_user = commands::disable_user(&user).await.expect("Could not disable user");

            println!("User disabled successfully.");
            println!("{}", serde_json::to_string_pretty(&disabled_user).unwrap());
        }
    }
}
