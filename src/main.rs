#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "genoffice-md", about = "SigmaOS GenOffice Markdown editor")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("genoffice-md: no entries configured."),
        Commands::Status => println!("genoffice-md: ready."),
    }
}
