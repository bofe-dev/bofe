mod subcommands;

use bofe_core::commands;
use bofe_core::graphql::{GraphqlSchema, GraphqlSchemaExt};
use bofe_core::models::Application;
use bofe_core::params::ApplicationParams;
use clap::{Parser, Subcommand};
use uuid::Uuid;

use crate::subcommands::{FileApplicationSubcommands, handle_file_application_subcommand};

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
        command: FileApplicationSubcommands,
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
        CliCommand::FileApplications { command: subcommand } => {
            handle_file_application_subcommand(subcommand).await;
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
