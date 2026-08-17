use clap::builder::styling::{AnsiColor, Styles};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

mod sort_by;
pub use sort_by::SortByArgs;

const HELP_STYLES: Styles = Styles::styled()
    .header(AnsiColor::Blue.on_default().bold())
    .usage(AnsiColor::Blue.on_default().bold())
    .literal(AnsiColor::White.on_default())
    .placeholder(AnsiColor::Green.on_default());

#[derive(Debug, Parser)]
#[command(name = "pixelart")]
#[command(about = "manipulate the pixels of an image")]
#[command(version, propagate_version = true, styles = HELP_STYLES)]
pub struct Cli<CustomArgs: Args = ()> {
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,
    #[command(subcommand)]
    command: Commands<CustomArgs>,
}

#[derive(Debug, Subcommand)]
pub enum Commands<CustomArgs: Args = ()> {
    SortBy(SortByArgs),
    Custom(CustomArgs),
}

#[derive(Args, Debug)]
pub struct FileOpt {
    /// Path to the input file.
    #[arg(short = 'f', long = "file", value_name = "FILE")]
    source: PathBuf,
    #[arg(short = 'o', long = "output", value_name = "FILE")]
    output: PathBuf,
}
