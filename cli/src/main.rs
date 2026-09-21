use chrono::NaiveDate;
use clap::{Parser, Subcommand};

use bofe_core::commands;
use bofe_core::graphql::{GraphqlSchema, GraphqlSchemaExt};
use bofe_core::models::{Application, User};
use bofe_core::params::ApplicationParams;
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
        #[arg(short, long, value_delimiter = ',', num_args = 1..)]
        scopes: Option<Vec<String>>,
        #[arg(short, long)]
        expires_at: Option<NaiveDate>,
    },

    Update {
        #[arg(short, long)]
        id: Uuid,
        #[arg(short, long)]
        name: Option<String>,
        #[arg(short, long, value_delimiter = ',', num_args = 1..)]
        scopes: Option<Vec<String>>,
        #[arg(short, long)]
        expires_at: Option<NaiveDate>,
    },
    List,
    Deprecate {
        #[arg(short, long)]
        id: Uuid,
    },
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

fn print_application(application: &Application) {
    println!(
        r#"{{ "record": {}, "full_token": "{}" }}"#,
        serde_json::to_string_pretty(application).unwrap(),
        application.full_token()
    );
}

fn print_user(user: &User) {
    println!("{}", serde_json::to_string_pretty(user).unwrap());
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match &cli.command {
        CliCommand::Applications {
            command:
                ApplicationsCommand::Create {
                    name,
                    scopes,
                    expires_at,
                },
        } => {
            let application = commands::insert_application(ApplicationParams {
                name: name.clone(),
                scopes: scopes
                    .as_ref()
                    .map(|scopes| scopes.iter().map(|scope| scope.into()).collect())
                    .unwrap_or_default(),
                expires_at: *expires_at,
            })
            .await
            .expect("Could not create application");

            println!("Application created successfully.");
            print_application(&application);
        }
        CliCommand::Applications {
            command:
                ApplicationsCommand::Update {
                    id,
                    name,
                    scopes,
                    expires_at,
                },
        } => {
            let application = commands::get_application_by_id(*id)
                .await
                .expect("Could not get application");

            let name = name.clone().unwrap_or_else(|| application.name.to_string());
            let scopes = scopes
                .as_ref()
                .map(|scopes| scopes.iter().map(|scope| scope.into()).collect())
                .unwrap_or_else(|| application.scopes.clone());
            let expires_at = Some(expires_at.unwrap_or_else(|| application.expires_at.date_naive()));

            let updated_application = commands::update_application(
                &application,
                ApplicationParams {
                    name,
                    scopes,
                    expires_at,
                },
            )
            .await
            .expect("Could not update application");

            println!("Application updated successfully.");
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
                "{} application{} found.",
                applications_len,
                if applications_len != 1 { "s" } else { "" }
            );

            for application in applications {
                print_application(&application);
            }
        }
        CliCommand::Applications {
            command: ApplicationsCommand::Deprecate { id },
        } => {
            let application = commands::get_application_by_id(*id)
                .await
                .expect("Could not get application");

            let deprecated_application = commands::deprecate_application(&application)
                .await
                .expect("Could not deprecate application");

            println!("Application deprecated successfully.");
            print_application(&deprecated_application);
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

            print_user(&user);
        }
        CliCommand::Users {
            command: UsersCommand::Disable { id },
        } => {
            let user = commands::get_user_by_id(*id).await.expect("Could not get user");

            let disabled_user = commands::disable_user(&user).await.expect("Could not disable user");

            println!("User disabled successfully.");
            print_user(&disabled_user);
        }
    }
}
