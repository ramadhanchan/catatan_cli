mod model;
mod store;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use std::io::{IsTerminal, Read};
use std::path::PathBuf;

const TEMPLATE_BANTUAN: &str = "{about-with-newline}
Penggunaan: {usage}

{all-args}{after-help}
";

#[derive(Parser)]
#[command(
    name = "catat",
    version,
    about = "Simpan dan cari catatan cepat dari terminal",
    help_template = TEMPLATE_BANTUAN,
    disable_help_subcommand = true,
    disable_help_flag = true,
    disable_version_flag = true
)]
struct Cli {
    /// Gunakan file store tertentu
    #[arg(long, global = true, value_name = "PATH")]
    file: Option<PathBuf>,

    /// Tampilkan bantuan
    #[arg(short = 'h', long = "help", global = true, action = clap::ArgAction::Help)]
    bantuan: Option<bool>,

    /// Tampilkan versi
    #[arg(short = 'V', long = "version", global = true)]
    versi: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Simpan catatan baru
    Add {
        /// Judul catatan
        judul: String,
        /// Isi catatan; gunakan - atau kosongkan untuk membaca dari stdin
        isi: Vec<String>,
    },
    /// Tampilkan daftar catatan
    List,
    /// Cari catatan berdasarkan kata kunci
    Search {
        /// Kata kunci pencarian
        kata: String,
    },
}

fn main() {
    if let Err(err) = jalankan() {
        eprintln!("Kesalahan: {err:#}");
        std::process::exit(1);
    }
}

fn jalankan() -> Result<()> {
    let cli = Cli::parse();
    if cli.versi {
        println!("catat {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let command = cli.command.ok_or_else(|| {
        anyhow::anyhow!("Perintah tidak diberikan. Gunakan --help untuk melihat cara pakai.")
    })?;
    let path = store::resolve_store_path(cli.file.as_deref())?;

    match command {
        Commands::Add { judul, isi } => cmd_add(&path, &judul, &isi),
        Commands::List => cmd_list(&path),
        Commands::Search { kata } => cmd_search(&path, &kata),
    }
}

fn cmd_add(path: &std::path::Path, judul: &str, isi: &[String]) -> Result<()> {
    let judul = judul.trim();
    if judul.is_empty() {
        bail!("Judul catatan tidak boleh kosong.");
    }

    let isi = baca_isi(isi)?;
    let isi = isi.trim();
    if isi.is_empty() {
        bail!("Isi catatan tidak boleh kosong.");
    }

    let tanggal = store::tanggal_hari_ini();
    let entri = model::Entri::baru(judul.to_string(), tanggal, isi.to_string());
    store::tambah_entri(path, &entri)?;
    println!("Catatan tersimpan: {}", entri.judul);
    Ok(())
}

fn baca_isi(isi: &[String]) -> Result<String> {
    if isi.is_empty() || (isi.len() == 1 && isi[0] == "-") {
        let mut stdin = std::io::stdin();
        if isi.is_empty() && stdin.is_terminal() {
            bail!(
                "Isi catatan tidak diberikan. Berikan isi sebagai argumen atau kirim lewat stdin, contoh: catat add \"judul\" \"isi\" atau echo \"isi\" | catat add \"judul\""
            );
        }
        let mut buf = String::new();
        stdin.read_to_string(&mut buf)?;
        return Ok(buf);
    }
    Ok(isi.join(" "))
}

fn cmd_list(path: &std::path::Path) -> Result<()> {
    let entri = store::muat_entri(path)?;
    if entri.is_empty() {
        println!("Belum ada catatan.");
        return Ok(());
    }
    for e in entri.iter().rev() {
        println!("{} | {}", e.tanggal, e.judul);
    }
    Ok(())
}

fn cmd_search(path: &std::path::Path, kata: &str) -> Result<()> {
    let kata = kata.trim();
    if kata.is_empty() {
        bail!("Kata kunci pencarian tidak boleh kosong.");
    }

    let entri = store::muat_entri(path)?;
    let needle = kata.to_lowercase();
    let cocok: Vec<_> = entri
        .into_iter()
        .filter(|e| {
            e.judul.to_lowercase().contains(&needle) || e.isi.to_lowercase().contains(&needle)
        })
        .collect();

    if cocok.is_empty() {
        println!("Tidak ada catatan yang cocok.");
        return Ok(());
    }

    for (i, e) in cocok.iter().enumerate() {
        if i > 0 {
            println!();
        }
        print!("{}", e.ke_markdown());
    }
    Ok(())
}
