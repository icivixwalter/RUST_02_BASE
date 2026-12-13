//! Configurazione `chiave = valore` con sezioni `[nome]`, senza dipendenze esterne.
//!
//! Righe vuote e righe che iniziano con `#` o `;` sono ignorate. Le chiavi non distinguono
//! maiuscole e minuscole; una chiave in una sezione si chiede come `sezione.chiave`.

use base_err::{Errore, Risultato};
use std::collections::BTreeMap;
use std::path::Path;
use std::str::FromStr;

/// Insieme di valori letti da un file di configurazione.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    /// Valori per chiave, in ordine alfabetico; la chiave di una sezione è `sezione.chiave`.
    valori: BTreeMap<String, String>,
}

impl Config {
    /// Legge la configurazione da un file (UTF-8, anche con BOM).
    pub fn carica(percorso: &Path) -> Risultato<Self> {
        let testo = std::fs::read_to_string(percorso).map_err(|e| {
            Errore::nuovo(
                "base_config::Config::carica #01#",
                format!("file {percorso:?} non letto: {e}"),
            )
        })?;
        Self::da_testo(&testo)
    }

    /// Legge la configurazione da un testo.
    pub fn da_testo(testo: &str) -> Risultato<Self> {
        const QUI: &str = "base_config::Config::da_testo #01#";
        let mut valori = BTreeMap::new();
        let mut sezione = String::new();
        for (n, riga) in testo.trim_start_matches('\u{feff}').lines().enumerate() {
            let riga = riga.trim();
            if riga.is_empty() || riga.starts_with('#') || riga.starts_with(';') {
                continue;
            }
            if let Some(nome) = riga.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                sezione = nome.trim().to_lowercase();
                continue;
            }
            let (chiave, valore) = riga
                .split_once('=')
                .ok_or_else(|| Errore::nuovo(QUI, format!("riga {}: manca il segno '='", n + 1)))?;
            let chiave = chiave.trim().to_lowercase();
            if chiave.is_empty() {
                return Err(Errore::nuovo(QUI, format!("riga {}: chiave vuota", n + 1)));
            }
            let completa = if sezione.is_empty() {
                chiave
            } else {
                format!("{sezione}.{chiave}")
            };
            valori.insert(completa, valore.trim().to_string());
        }
        Ok(Self { valori })
    }

    /// Valore di una chiave, se presente.
    pub fn ottieni(&self, chiave: &str) -> Option<&str> {
        self.valori.get(&chiave.to_lowercase()).map(String::as_str)
    }

    /// Valore di una chiave o il predefinito.
    pub fn ottieni_o<'a>(&'a self, chiave: &str, predefinito: &'a str) -> &'a str {
        self.ottieni(chiave).unwrap_or(predefinito)
    }

    /// Valore numerico: `None` se manca la chiave, errore se il testo non e' un numero.
    pub fn numero<T: FromStr>(&self, chiave: &str) -> Risultato<Option<T>> {
        match self.ottieni(chiave) {
            None => Ok(None),
            Some(t) => t.parse().map(Some).map_err(|_| {
                Errore::nuovo(
                    "base_config::Config::numero #01#",
                    format!("chiave '{chiave}': '{t}' non e' un numero"),
                )
            }),
        }
    }

    /// Valore si/no (`si`, `no`, `true`, `false`, `1`, `0`): `None` se manca la chiave.
    pub fn vero_falso(&self, chiave: &str) -> Risultato<Option<bool>> {
        match self.ottieni(chiave).map(str::to_lowercase).as_deref() {
            None => Ok(None),
            Some("si" | "sì" | "true" | "1") => Ok(Some(true)),
            Some("no" | "false" | "0") => Ok(Some(false)),
            Some(altro) => Err(Errore::nuovo(
                "base_config::Config::vero_falso #01#",
                format!("chiave '{chiave}': '{altro}' non e' si/no"),
            )),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::*;

    const TESTO: &str =
        "\u{feff}# commento\nlingua = it\n\n[Log]\nGiorni = 30\nvideo = Si\n; altro\n";

    #[test]
    fn legge_chiavi_e_sezioni() {
        let c = Config::da_testo(TESTO).unwrap();
        assert_eq!(c.ottieni("lingua"), Some("it"));
        assert_eq!(c.ottieni("LOG.giorni"), Some("30"));
        assert_eq!(c.ottieni_o("log.manca", "x"), "x");
    }

    #[test]
    fn numeri_e_si_no() {
        let c = Config::da_testo(TESTO).unwrap();
        assert_eq!(c.numero::<u32>("log.giorni").unwrap(), Some(30));
        assert_eq!(c.numero::<u32>("log.manca").unwrap(), None);
        assert!(c.numero::<u32>("lingua").is_err());
        assert_eq!(c.vero_falso("log.video").unwrap(), Some(true));
        assert!(c.vero_falso("lingua").is_err());
    }

    #[test]
    fn riga_senza_uguale_e_errore_con_numero_di_riga() {
        let e = Config::da_testo("a=1\nsbagliata\n").unwrap_err();
        assert!(e.motivo.contains("riga 2"));
    }

    #[test]
    fn file_mancante_e_errore() {
        assert!(Config::carica(Path::new("non_esiste.cfg")).is_err());
    }
}
