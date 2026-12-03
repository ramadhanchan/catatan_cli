use crate::model::Entri;
use anyhow::{Context, Result, bail};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn resolve_store_path(flag_file: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = flag_file {
        return expand_tilde(p);
    }
    if let Some(p) = std::env::var_os("CATAT_FILE")
        && !p.is_empty()
    {
        return expand_tilde(Path::new(&p));
    }
    let home = std::env::var_os("HOME").context("Tidak dapat menentukan direktori HOME.")?;
    Ok(PathBuf::from(home)
        .join(".local")
        .join("share")
        .join("catat")
        .join("catatan.md"))
}

fn expand_tilde(path: &Path) -> Result<PathBuf> {
    let s = path.to_string_lossy();
    if s == "~" {
        let home = std::env::var_os("HOME").context("Tidak dapat menentukan direktori HOME.")?;
        return Ok(PathBuf::from(home));
    }
    if let Some(rest) = s.strip_prefix("~/") {
        let home = std::env::var_os("HOME").context("Tidak dapat menentukan direktori HOME.")?;
        return Ok(PathBuf::from(home).join(rest));
    }
    Ok(path.to_path_buf())
}

pub fn tanggal_hari_ini() -> String {
    if let Ok(t) = std::env::var("CATAT_TANGGAL") {
        let t = t.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

pub fn muat_entri(path: &Path) -> Result<Vec<Entri>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let isi = fs::read_to_string(path)
        .with_context(|| format!("Tidak dapat membaca store: {}", path.display()))?;
    parse_entri(&isi)
}

pub fn tambah_entri(path: &Path, entri: &Entri) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("Tidak dapat membuat direktori store: {}", parent.display())
        })?;
    }

    let pemisah = if path.exists() {
        let lama = fs::read_to_string(path)
            .with_context(|| format!("Tidak dapat membaca store: {}", path.display()))?;
        if lama.is_empty() || lama.ends_with("\n\n") {
            ""
        } else if lama.ends_with('\n') {
            "\n"
        } else {
            "\n\n"
        }
    } else {
        ""
    };

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("Tidak dapat membuka store: {}", path.display()))?;

    if !pemisah.is_empty() {
        file.write_all(pemisah.as_bytes())?;
    }
    file.write_all(entri.ke_markdown().as_bytes())
        .with_context(|| format!("Tidak dapat menulis ke store: {}", path.display()))?;
    Ok(())
}

pub fn parse_entri(isi: &str) -> Result<Vec<Entri>> {
    let mut entri = Vec::new();
    let mut lines = isi.lines().peekable();

    while let Some(line) = lines.next() {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(judul) = line.strip_prefix("## ") {
            let judul = judul.trim();
            if judul.is_empty() {
                bail!("Format store tidak valid: judul entri kosong.");
            }

            let tanggal_line = lines
                .next()
                .context("Format store tidak valid: baris tanggal tidak ditemukan.")?;
            let tanggal = tanggal_line
                .strip_prefix("Tanggal: ")
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .context("Format store tidak valid: baris tanggal tidak valid.")?;

            // Lewati satu baris kosong pemisah setelah tanggal (jika ada)
            if let Some(next) = lines.peek()
                && next.trim().is_empty()
            {
                lines.next();
            }

            let mut isi_lines: Vec<&str> = Vec::new();
            while let Some(next) = lines.peek() {
                if next.starts_with("## ") {
                    break;
                }
                isi_lines.push(lines.next().unwrap());
            }

            while isi_lines.last().is_some_and(|l| l.trim().is_empty()) {
                isi_lines.pop();
            }

            let isi = isi_lines.join("\n");
            if isi.trim().is_empty() {
                bail!("Format store tidak valid: isi entri kosong.");
            }

            entri.push(Entri::baru(judul.to_string(), tanggal.to_string(), isi));
        } else {
            bail!("Format store tidak valid: baris di luar entri: {line}");
        }
    }

    Ok(entri)
}
