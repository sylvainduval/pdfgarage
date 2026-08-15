use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "pdfgarage", version, about = "Boîte à outils pour manipuler des fichiers PDF")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Fusionne tous les PDF d'un dossier en un seul fichier
    Merge {
        /// Dossier contenant les PDF à fusionner
        dir: PathBuf,

        /// Chemin du fichier de sortie
        #[arg(short, long, default_value = "merged.pdf")]
        output: PathBuf,
    },
    // Les prochaines commandes viendront ici, ex :
    // Split { file: PathBuf, #[arg(short, long)] out_dir: PathBuf },
    // Rotate { file: PathBuf, #[arg(short, long)] degrees: i32 },
}