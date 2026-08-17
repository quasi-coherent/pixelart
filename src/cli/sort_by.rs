use clap::Args;

use crate::cli::FileOpt;

#[derive(Debug, Args)]
pub struct SortByArgs {
    #[clap(flatten)]
    fileopt: FileOpt,
}
