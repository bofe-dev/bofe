use clap::{Parser, Subcommand};

use bofe_core::graphql::{GraphqlSchema, GraphqlSchemaExt};

#[derive(Parser)]
#[command(version)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: CLICommand,
}

#[derive(Subcommand)]
enum CLICommand {
    GraphqlSchema,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match &cli.command {
        CLICommand::GraphqlSchema => {
            let graphql_schema = GraphqlSchema::builder().finish();

            println!("{}", graphql_schema.sdl());
        }
    }
}
