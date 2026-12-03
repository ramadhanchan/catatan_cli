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

const TEMPLATE_SUBCOMMAND: &str = "{about-with-newline}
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
    disable_version_flag = true,
    subcommand_help_heading = "Perintah",
    next_help_heading = "Opsi"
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
    #[command(help_template = TEMPLATE_SUBCOMMAND, next_help_heading = "Opsi")]
    Add {
        /// Judul catatan
        #[arg(help_heading = "Argumen", display_order = 1)]
        judul: String,
        /// Isi catatan; gunakan - atau kosongkan untuk membaca dari stdin
        #[arg(help_heading = "Argumen", display_order = 2)]
        isi: Vec<String>,
    },
    /// Tampilkan daftar catatan
    #[command(help_template = TEMPLATE_SUBCOMMAND, next_help_heading = "Opsi")]
    List,
    /// Cari catatan berdasarkan kata kunci
    #[command(help_template = TEMPLATE_SUBCOMMAND, next_help_heading = "Opsi")]
    Search {
        /// Kata kunci pencarian
        #[arg(help_heading = "Argumen")]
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
    let cli = parse_cli()?;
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

fn parse_cli() -> Result<Cli> {
    use clap::error::ErrorKind;
    match Cli::try_parse() {
        Ok(cli) => Ok(cli),
        Err(err) => match err.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                print!("{err}");
                std::process::exit(0);
            }
            _ => {
                eprint!("{}", terjemahkan_error_clap(&err));
                std::process::exit(2);
            }
        },
    }
}

fn terjemahkan_error_clap(err: &clap::Error) -> String {
    let msg = err.to_string();
    if msg.contains("unrecognized subcommand") {
        let nama = ambil_nilai_antara(&msg, "'", "'").unwrap_or("<tidak diketahui>");
        return format!(
            "Kesalahan: subperintah tidak dikenal '{nama}'.\n\nPerintah yang tersedia:\n  add     Simpan catatan baru\n  list    Tampilkan daftar catatan\n  search  Cari catatan berdasarkan kata kunci\n\nGunakan --help untuk informasi lebih lanjut.\n"
        );
    }
    if msg.contains("the following required arguments were not provided") {
        let bagian_atas = msg.split("Usage:").next().unwrap_or(&msg);
        let args = ambil_semua_nilai_antara(bagian_atas, "<", ">");
        let mut unik = Vec::new();
        for a in args {
            if !unik.contains(&a) {
                unik.push(a);
            }
        }
        let daftar = if unik.is_empty() {
            "<tidak diketahui>".to_string()
        } else {
            unik.iter()
                .map(|a| format!("<{}>", a))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut out = format!("Kesalahan: argumen wajib belum diberikan: {daftar}.\n");
        if let Some(usage) = ambil_baris_usage(&msg) {
            out.push('\n');
            out.push_str(&usage);
            out.push('\n');
        }
        out.push_str("\nGunakan --help untuk informasi lebih lanjut.\n");
        return out;
    }
    if msg.contains("unexpected argument") {
        let nama = ambil_nilai_antara(&msg, "'", "'").unwrap_or("<tidak diketahui>");
        return format!(
            "Kesalahan: argumen tidak dikenali '{nama}'.\n\nGunakan --help untuk informasi lebih lanjut.\n"
        );
    }
    format!("Kesalahan: {}\n", msg.trim().replace("error: ", ""))
}

fn ambil_nilai_antara<'a>(teks: &'a str, awal: &str, akhir: &str) -> Option<&'a str> {
    let start = teks.find(awal)? + awal.len();
    let rest = &teks[start..];
    let end = rest.find(akhir)?;
    Some(&rest[..end])
}

fn ambil_semua_nilai_antara(teks: &str, awal: &str, akhir: &str) -> Vec<String> {
    let mut hasil = Vec::new();
    let mut sisa = teks;
    while let Some(start) = sisa.find(awal) {
        let after = &sisa[start + awal.len()..];
        if let Some(end) = after.find(akhir) {
            hasil.push(after[..end].to_string());
            sisa = &after[end + akhir.len()..];
        } else {
            break;
        }
    }
    hasil
}

fn ambil_baris_usage(msg: &str) -> Option<String> {
    msg.lines()
        .find(|l| l.starts_with("Usage:"))
        .map(|l| l.replace("Usage:", "Penggunaan:"))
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
