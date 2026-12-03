use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

fn catat_cmd() -> Command {
    let mut cmd = Command::cargo_bin("catat").expect("binary catat harus ada");
    cmd.env_remove("CATAT_FILE");
    cmd.env_remove("CATAT_TANGGAL");
    cmd
}

#[test]
fn add_menyimpan_entri_ke_store_baru() {
    let dir = tempdir().expect("tempdir");
    let store = dir.path().join("catatan.md");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .env("CATAT_TANGGAL", "2026-12-03")
        .args(["add", "grep", "grep -i pola file.txt"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Catatan tersimpan"));

    let isi = fs::read_to_string(&store).expect("store harus ada");
    assert_eq!(
        isi,
        "## grep\nTanggal: 2026-12-03\n\ngrep -i pola file.txt\n"
    );
}

#[test]
fn add_membaca_dari_stdin_dan_membuat_parent_dir() {
    let dir = tempdir().expect("tempdir");
    let store = dir.path().join("nested").join("catatan.md");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .env("CATAT_TANGGAL", "2026-12-03")
        .args(["add", "multi"])
        .write_stdin("baris1\nbaris2\n")
        .assert()
        .success();

    let isi = fs::read_to_string(&store).expect("store harus ada");
    assert_eq!(isi, "## multi\nTanggal: 2026-12-03\n\nbaris1\nbaris2\n");
}

#[test]
fn add_menolak_judul_atau_isi_kosong() {
    let dir = tempdir().expect("tempdir");
    let store = dir.path().join("catatan.md");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["add", " ", "isi"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Judul catatan tidak boleh kosong"));

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["add", "judul", "   "])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Isi catatan tidak boleh kosong"));
}

#[test]
fn add_mengizinkan_judul_duplikat_dan_append() {
    let dir = tempdir().expect("tempdir");
    let store = dir.path().join("catatan.md");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .env("CATAT_TANGGAL", "2026-12-01")
        .args(["add", "grep", "isi pertama"])
        .assert()
        .success();

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .env("CATAT_TANGGAL", "2026-12-02")
        .args(["add", "grep", "isi kedua"])
        .assert()
        .success();

    let isi = fs::read_to_string(&store).expect("store");
    assert_eq!(
        isi,
        "## grep\nTanggal: 2026-12-01\n\nisi pertama\n\n## grep\nTanggal: 2026-12-02\n\nisi kedua\n"
    );
}

#[test]
fn list_menampilkan_ringkasan_terbaru_dulu_dan_kosong_ramah() {
    let dir = tempdir().expect("tempdir");
    let store = dir.path().join("catatan.md");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Belum ada catatan."));

    fs::write(
        &store,
        "## satu\nTanggal: 2026-12-01\n\nisi satu\n\n## dua\nTanggal: 2026-12-02\n\nisi dua\n",
    )
    .expect("write");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["list"])
        .assert()
        .success()
        .stdout("2026-12-02 | dua\n2026-12-01 | satu\n");
}

#[test]
fn search_case_insensitive_judul_isi_dan_kondisi_kosong() {
    let dir = tempdir().expect("tempdir");
    let store = dir.path().join("catatan.md");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["search", "grep"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Tidak ada catatan yang cocok."));

    fs::write(
        &store,
        "## Grep\nTanggal: 2026-12-01\n\nCari pola\n\n## lain\nTanggal: 2026-12-02\n\npakai GREP juga\n",
    )
    .expect("write");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["search", "grep"])
        .assert()
        .success()
        .stdout(predicate::str::contains("## Grep"))
        .stdout(predicate::str::contains("## lain"));

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["search", "tidakada"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Tidak ada catatan yang cocok."));

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["search", " "])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Kata kunci pencarian tidak boleh kosong",
        ));
}

#[test]
fn resolusi_path_file_menang_atas_env_dan_env_atas_default() {
    let dir = tempdir().expect("tempdir");
    let file_flag = dir.path().join("dari-flag.md");
    let file_env = dir.path().join("dari-env.md");

    catat_cmd()
        .env("CATAT_FILE", &file_env)
        .args(["--file"])
        .arg(&file_flag)
        .env("CATAT_TANGGAL", "2026-12-03")
        .args(["add", "a", "b"])
        .assert()
        .success();

    assert!(file_flag.exists());
    assert!(!file_env.exists());

    catat_cmd()
        .env("CATAT_FILE", &file_env)
        .env("CATAT_TANGGAL", "2026-12-04")
        .args(["add", "c", "d"])
        .assert()
        .success();

    assert!(file_env.exists());
}

#[test]
fn add_dengan_tanda_strip_membaca_stdin() {
    let dir = tempdir().expect("tempdir");
    let store = dir.path().join("catatan.md");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .env("CATAT_TANGGAL", "2026-12-03")
        .args(["add", "judul", "-"])
        .write_stdin("dari stdin")
        .assert()
        .success();

    let isi = fs::read_to_string(&store).expect("store");
    assert!(isi.contains("dari stdin"));
}

#[test]
fn search_menampilkan_entri_cocok_dengan_jelas() {
    let dir = tempdir().expect("tempdir");
    let store = dir.path().join("catatan.md");
    fs::write(
        &store,
        "## satu\nTanggal: 2026-12-01\n\nisi alpha\n\n## dua\nTanggal: 2026-12-02\n\nisi beta\n",
    )
    .expect("write");

    catat_cmd()
        .args(["--file"])
        .arg(&store)
        .args(["search", "beta"])
        .assert()
        .success()
        .stdout("## dua\nTanggal: 2026-12-02\n\nisi beta\n");
}
