//! Lettura del catalogo dei codici (`03_CODICI\CODICI.csv`, separatore `;`, UTF-8).
//!
//! Il csv e' la fonte in git; i controlli completi (cartelle, profondita) li fa
//! `BAT\GENERA_RACCORDI.ps1`. Qui si controlla quanto serve a un programma Rust:
//! colonne, (livello, codice) unico, crate unico, padre esistente.

use base_err::{Errore, Risultato};
use std::collections::HashSet;
use std::path::Path;

/// Intestazione attesa di `CODICI.csv`: nomi e ordine delle 9 colonne, separate da `;`.
const COLONNE: [&str; 9] = [
    "Codice",
    "Livello",
    "IdPadre",
    "Profondita",
    "NomeEsteso",
    "Cartella",
    "Crate",
    "DatabaseAccess",
    "Stato",
];

/// Stato di un codice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stato {
    /// In uso.
    Attivo,
    /// Proposto, non ancora confermato.
    Proposto,
    /// Da costruire.
    DaCostruire,
    /// Dismesso.
    Dismesso,
}

impl Stato {
    /// Stato dal testo della colonna `Stato` (`ATTIVO`, `PROPOSTO`, `DA_COSTRUIRE`, `DISMESSO`); `None` se sconosciuto.
    fn da_testo(t: &str) -> Option<Self> {
        match t {
            "ATTIVO" => Some(Self::Attivo),
            "PROPOSTO" => Some(Self::Proposto),
            "DA_COSTRUIRE" => Some(Self::DaCostruire),
            "DISMESSO" => Some(Self::Dismesso),
            _ => None,
        }
    }
}

/// Una riga del catalogo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Codice {
    /// Codice del macro o del micro (3 o 4 lettere; 3-6 ai livelli 96-99).
    pub codice: String,
    /// Livello a due cifre.
    pub livello: String,
    /// Codice del padre; `None` per i macro.
    pub id_padre: Option<String>,
    /// 1 macro, 2 micro, 3 sotto-micro...
    pub profondita: u8,
    /// Nome per esteso.
    pub nome_esteso: String,
    /// Cartella relativa alla radice, con `\`.
    pub cartella: String,
    /// Nome del crate.
    pub crate_nome: String,
    /// File `.mdb` del micro, se c'e'.
    pub database_access: Option<String>,
    /// Stato.
    pub stato: Stato,
}

/// Catalogo letto e controllato.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalogo {
    /// Righe nell'ordine del file.
    pub righe: Vec<Codice>,
}

impl Catalogo {
    /// Legge il catalogo da un file.
    pub fn carica(percorso: &Path) -> Risultato<Self> {
        let testo = std::fs::read_to_string(percorso).map_err(|e| {
            Errore::nuovo(
                "base_catalogo::Catalogo::carica #01#",
                format!("file {percorso:?} non letto: {e}"),
            )
        })?;
        Self::da_testo(&testo)
    }

    /// Legge il catalogo da un testo. Raccoglie tutti i problemi in un solo errore.
    pub fn da_testo(testo: &str) -> Risultato<Self> {
        const QUI: &str = "base_catalogo::Catalogo::da_testo #01#";
        let mut linee = testo.trim_start_matches('\u{feff}').lines();
        let intestazione: Vec<&str> = linee.next().unwrap_or("").trim().split(';').collect();
        if intestazione != COLONNE {
            return Err(Errore::nuovo(
                QUI,
                format!(
                    "intestazione diversa da quella attesa: {}",
                    COLONNE.join(";")
                ),
            ));
        }
        let mut righe = Vec::new();
        let mut problemi = Vec::new();
        for (n, linea) in linee.enumerate().map(|(n, l)| (n + 2, l.trim())) {
            if linea.is_empty() {
                continue;
            }
            match leggi_riga(linea) {
                Ok(r) => righe.push(r),
                Err(m) => problemi.push(format!("riga {n}: {m}")),
            }
        }
        problemi.extend(controlla(&righe));
        if problemi.is_empty() {
            Ok(Self { righe })
        } else {
            Err(Errore::nuovo(QUI, problemi.join("; ")))
        }
    }

    /// Cerca per (livello, codice).
    pub fn trova(&self, livello: &str, codice: &str) -> Option<&Codice> {
        self.righe
            .iter()
            .find(|r| r.livello == livello && r.codice == codice)
    }

    /// Figli diretti di un padre.
    pub fn figli<'a>(
        &'a self,
        livello: &'a str,
        padre: &'a str,
    ) -> impl Iterator<Item = &'a Codice> {
        self.righe
            .iter()
            .filter(move |r| r.livello == livello && r.id_padre.as_deref() == Some(padre))
    }

    /// I macroprogetti (profondita 1).
    pub fn macro_progetti(&self) -> impl Iterator<Item = &Codice> {
        self.righe.iter().filter(|r| r.id_padre.is_none())
    }
}

/// Legge una riga del catalogo e controlla i campi: numero di colonne, codice (3 o 4 caratteri maiuscoli o cifre,
/// da 3 a 6 per i livelli di servizio 96-99), livello a 2 cifre, profondità numerica, stato conosciuto.
/// In caso di errore restituisce il motivo, senza il numero di riga (lo aggiunge il chiamante).
fn leggi_riga(linea: &str) -> Result<Codice, String> {
    let c: Vec<&str> = linea.split(';').map(str::trim).collect();
    if c.len() != COLONNE.len() {
        return Err(format!("{} colonne invece di {}", c.len(), COLONNE.len()));
    }
    let servizio = c[1].parse::<u8>().is_ok_and(|l| l >= 96);
    let lunghezza_ok = if servizio {
        (3..=6).contains(&c[0].len())
    } else {
        // 3 o 4 caratteri (decisione dell'utente, 2026-12-13: un po' di flessibilita', per esempio IMU)
        (3..=4).contains(&c[0].len())
    };
    if !lunghezza_ok
        || !c[0]
            .chars()
            .all(|x| x.is_ascii_uppercase() || x.is_ascii_digit())
    {
        return Err(format!("codice '{}' non valido", c[0]));
    }
    if c[1].len() != 2 || !c[1].chars().all(|x| x.is_ascii_digit()) {
        return Err(format!("livello '{}' non valido", c[1]));
    }
    let profondita = c[3]
        .parse()
        .map_err(|_| format!("profondita '{}' non valida", c[3]))?;
    let stato = Stato::da_testo(c[8]).ok_or_else(|| format!("stato '{}' sconosciuto", c[8]))?;
    let opz = |t: &str| (!t.is_empty()).then(|| t.to_string());
    Ok(Codice {
        codice: c[0].into(),
        livello: c[1].into(),
        id_padre: opz(c[2]),
        profondita,
        nome_esteso: c[4].into(),
        cartella: c[5].into(),
        crate_nome: c[6].into(),
        database_access: opz(c[7]),
        stato,
    })
}

/// Controlli sull'insieme delle righe: (livello, codice) unico, crate unico, padre esistente nello stesso livello.
/// Restituisce l'elenco dei problemi trovati (vuoto se il catalogo è in ordine).
fn controlla(righe: &[Codice]) -> Vec<String> {
    let mut problemi = Vec::new();
    let mut chiavi = HashSet::new();
    let mut crate_visti = HashSet::new();
    for r in righe {
        if !chiavi.insert((&r.livello, &r.codice)) {
            problemi.push(format!("duplicato {}/{}", r.livello, r.codice));
        }
        if !crate_visti.insert(&r.crate_nome) {
            problemi.push(format!("crate duplicato {}", r.crate_nome));
        }
    }
    for r in righe {
        if let Some(p) = &r.id_padre
            && !chiavi.contains(&(&r.livello, p))
        {
            problemi.push(format!("{}/{}: padre {p} inesistente", r.livello, r.codice));
        }
    }
    problemi
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::*;

    const INTESTAZIONE: &str =
        "Codice;Livello;IdPadre;Profondita;NomeEsteso;Cartella;Crate;DatabaseAccess;Stato\n";

    fn con(righe: &str) -> String {
        format!("\u{feff}{INTESTAZIONE}{righe}")
    }

    const BUONE: &str = "CASA;04;;1;Spese di casa;04_CASA;casa;;ATTIVO\n\
        TARI;04;CASA;2;Gestione TARI;04_CASA\\04_TARI;casa_tari;;ATTIVO\n\
        ASSI;04;CASA;2;Assicurazioni;04_CASA\\04_ASSI;casa_assi;04_ASSI_X.mdb;PROPOSTO\n\
        LIB;96;;1;Librerie;96_LIB;lib;;PROPOSTO\n";

    #[test]
    fn legge_e_cerca() {
        let c = Catalogo::da_testo(&con(BUONE)).unwrap();
        assert_eq!(c.righe.len(), 4);
        assert_eq!(c.trova("04", "TARI").unwrap().crate_nome, "casa_tari");
        assert_eq!(c.figli("04", "CASA").count(), 2);
        assert_eq!(c.macro_progetti().count(), 2);
        assert_eq!(
            c.trova("04", "ASSI").unwrap().database_access.as_deref(),
            Some("04_ASSI_X.mdb")
        );
    }

    /// Un codice di 3 lettere (per esempio IMU) e' ammesso come uno di 4.
    #[test]
    fn codice_di_tre_lettere_ammesso() {
        let t = con("CASA;04;;1;x;04_CASA;casa;;ATTIVO\n\
             IMU;04;CASA;2;x;04_CASA\\04_IMU;casa_imu;;PROPOSTO\n");
        let c = Catalogo::da_testo(&t).expect("IMU deve essere ammesso");
        assert!(c.trova("04", "IMU").is_some());
    }

    #[test]
    fn intestazione_sbagliata() {
        assert!(Catalogo::da_testo("a;b\n").is_err());
    }

    #[test]
    fn segnala_tutti_i_problemi() {
        let t = con("CASA;04;;1;x;04_CASA;casa;;ATTIVO\n\
             CASA;04;;1;x;04_CASA;casa;;ATTIVO\n\
             AB;04;;1;x;04_AB;ab;;ATTIVO\n\
             FIGL;04;NONE;2;x;04_CASA\\04_FIGL;casa_figl;;ATTIVO\n\
             STAT;04;;1;x;04_STAT;stat;;BOH\n");
        let m = Catalogo::da_testo(&t).unwrap_err().motivo;
        for atteso in [
            "duplicato 04/CASA",
            "crate duplicato casa",
            "codice 'AB'",
            "padre NONE",
            "stato 'BOH'",
        ] {
            assert!(m.contains(atteso), "manca '{atteso}' in: {m}");
        }
    }

    #[test]
    fn stesso_codice_in_livelli_diversi_e_ammesso() {
        let t = con("CASA;04;;1;x;04_CASA;casa;;ATTIVO\n\
             DF01;04;CASA;2;x;04_CASA\\04_DF01;casa_df01;;ATTIVO\n\
             COND;05;;1;x;05_COND;cond;;ATTIVO\n\
             DF01;05;COND;2;x;05_COND\\05_DF01;cond_df01;;ATTIVO\n");
        assert!(Catalogo::da_testo(&t).is_ok());
    }
}
