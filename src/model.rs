#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entri {
    pub judul: String,
    pub tanggal: String,
    pub isi: String,
}

impl Entri {
    pub fn baru(judul: String, tanggal: String, isi: String) -> Self {
        Self {
            judul,
            tanggal,
            isi,
        }
    }

    pub fn ke_markdown(&self) -> String {
        format!(
            "## {}\nTanggal: {}\n\n{}\n",
            self.judul, self.tanggal, self.isi
        )
    }
}
