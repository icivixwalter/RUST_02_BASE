//! Accesso ai dati dietro un `trait`: i micro non sanno quale motore c'e' sotto
//! (decisione D2 del piano: SQLite o Access/ODBC, ancora aperta).
//!
//! Qui ci sono solo il contratto e due funzioni che valgono per qualsiasi motore:
//! [`con_transazione`] (la copia di lavoro al posto delle tabelle `_TMP`, TB40) e
//! [`ricollega_tutti`] (il ricollegamento tra casa e ufficio, da `Cls03_DATABASE`).
//! Le implementazioni concrete stanno nei crate che conoscono il motore.

use base_err::{Errore, Risultato};
use std::path::{Path, PathBuf};

/// Valore di un parametro o di una cella.
#[derive(Debug, Clone, PartialEq)]
pub enum Valore {
    /// Valore nullo.
    Nullo,
    /// Intero.
    Intero(i64),
    /// Numero decimale.
    Reale(f64),
    /// Testo.
    Testo(String),
    /// Si/No.
    Bool(bool),
}

/// Una riga di risultato.
pub type Riga = Vec<Valore>;

/// Tabella collegata a un file di dati esterno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collegamento {
    /// Nome della tabella nel database.
    pub tabella: String,
    /// Percorso del file che contiene i dati.
    pub percorso: PathBuf,
}

/// Contratto di un motore dati.
pub trait Database {
    /// Esegue un comando di modifica; restituisce le righe toccate.
    fn esegui(&mut self, sql: &str, parametri: &[Valore]) -> Risultato<u64>;
    /// Esegue una selezione.
    fn interroga(&mut self, sql: &str, parametri: &[Valore]) -> Risultato<Vec<Riga>>;
    /// Apre una transazione.
    fn inizia(&mut self) -> Risultato<()>;
    /// Conferma la transazione.
    fn conferma(&mut self) -> Risultato<()>;
    /// Annulla la transazione.
    fn annulla(&mut self) -> Risultato<()>;
    /// Elenco delle tabelle collegate (`ElencoCollegamenti`).
    fn collegamenti(&self) -> Risultato<Vec<Collegamento>>;
    /// Punta una tabella collegata a un nuovo file (`CollegaTabella`).
    fn ricollega(&mut self, tabella: &str, nuovo_percorso: &Path) -> Risultato<()>;
}

/// Esegue `lavoro` dentro una transazione: conferma se va bene, annulla se fallisce.
/// L'errore del lavoro viene restituito; se anche l'annullamento fallisce, i due motivi si uniscono.
pub fn con_transazione<D, T>(
    db: &mut D,
    lavoro: impl FnOnce(&mut D) -> Risultato<T>,
) -> Risultato<T>
where
    D: Database + ?Sized,
{
    db.inizia()?;
    match lavoro(db) {
        Ok(v) => {
            db.conferma()?;
            Ok(v)
        }
        Err(e) => match db.annulla() {
            Ok(()) => Err(e),
            Err(a) => Err(Errore::nuovo(
                e.punto,
                format!("{}; annullamento fallito: {}", e.motivo, a.motivo),
            )),
        },
    }
}

/// Esito di [`ricollega_tutti`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EsitoRicollegamento {
    /// Tabelle puntate al nuovo percorso.
    pub ricollegate: Vec<String>,
    /// Tabelle il cui nuovo file non esiste: lasciate come sono (regola R5).
    pub mancanti: Vec<String>,
}

/// Sposta da `vecchia_radice` a `nuova_radice` i collegamenti che iniziano con la vecchia radice.
/// Serve quando i percorsi cambiano tra casa e ufficio. Se il file di destinazione non esiste
/// il collegamento non si tocca e la tabella finisce in `mancanti`.
pub fn ricollega_tutti<D>(
    db: &mut D,
    vecchia_radice: &Path,
    nuova_radice: &Path,
) -> Risultato<EsitoRicollegamento>
where
    D: Database + ?Sized,
{
    let mut esito = EsitoRicollegamento::default();
    for c in db.collegamenti()? {
        let Ok(resto) = c.percorso.strip_prefix(vecchia_radice) else {
            continue;
        };
        let nuovo = nuova_radice.join(resto);
        if nuovo.exists() {
            db.ricollega(&c.tabella, &nuovo)?;
            esito.ricollegate.push(c.tabella);
        } else {
            esito.mancanti.push(c.tabella);
        }
    }
    Ok(esito)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::*;

    /// Motore finto: registra le chiamate.
    #[derive(Default)]
    struct Finto {
        chiamate: Vec<String>,
        collegati: Vec<Collegamento>,
        annulla_fallisce: bool,
    }

    impl Database for Finto {
        fn esegui(&mut self, sql: &str, _p: &[Valore]) -> Risultato<u64> {
            self.chiamate.push(format!("esegui {sql}"));
            Ok(1)
        }
        fn interroga(&mut self, _s: &str, _p: &[Valore]) -> Risultato<Vec<Riga>> {
            Ok(vec![vec![Valore::Intero(1)]])
        }
        fn inizia(&mut self) -> Risultato<()> {
            self.chiamate.push("inizia".into());
            Ok(())
        }
        fn conferma(&mut self) -> Risultato<()> {
            self.chiamate.push("conferma".into());
            Ok(())
        }
        fn annulla(&mut self) -> Risultato<()> {
            self.chiamate.push("annulla".into());
            if self.annulla_fallisce {
                Err(Errore::nuovo("finto #01#", "rollback rotto"))
            } else {
                Ok(())
            }
        }
        fn collegamenti(&self) -> Risultato<Vec<Collegamento>> {
            Ok(self.collegati.clone())
        }
        fn ricollega(&mut self, tabella: &str, nuovo: &Path) -> Risultato<()> {
            self.chiamate
                .push(format!("ricollega {tabella} {}", nuovo.display()));
            Ok(())
        }
    }

    #[test]
    fn transazione_conferma_se_va_bene() {
        let mut db = Finto::default();
        let r = con_transazione(&mut db, |d| d.esegui("UPDATE t", &[])).unwrap();
        assert_eq!(r, 1);
        assert_eq!(db.chiamate, ["inizia", "esegui UPDATE t", "conferma"]);
    }

    #[test]
    fn transazione_annulla_se_fallisce() {
        let mut db = Finto::default();
        let e = con_transazione(&mut db, |_| -> Risultato<()> {
            Err(Errore::nuovo("lavoro #01#", "no"))
        })
        .unwrap_err();
        assert_eq!(e.motivo, "no");
        assert_eq!(db.chiamate, ["inizia", "annulla"]);
    }

    #[test]
    fn annullamento_fallito_unisce_i_motivi() {
        let mut db = Finto {
            annulla_fallisce: true,
            ..Finto::default()
        };
        let e = con_transazione(&mut db, |_| -> Risultato<()> {
            Err(Errore::nuovo("lavoro #01#", "no"))
        })
        .unwrap_err();
        assert!(e.motivo.contains("no") && e.motivo.contains("rollback rotto"));
    }

    #[test]
    fn ricollega_solo_se_il_nuovo_file_esiste() {
        let base = std::env::temp_dir().join(format!("base_db_{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("a.mdb"), "x").unwrap();
        let vecchia = PathBuf::from("Z:/vecchia");
        let mut db = Finto {
            collegati: vec![
                Collegamento {
                    tabella: "TA".into(),
                    percorso: vecchia.join("a.mdb"),
                },
                Collegamento {
                    tabella: "TB".into(),
                    percorso: vecchia.join("b.mdb"),
                },
                Collegamento {
                    tabella: "TC".into(),
                    percorso: PathBuf::from("Y:/altro/c.mdb"),
                },
            ],
            ..Finto::default()
        };
        let esito = ricollega_tutti(&mut db, &vecchia, &base).unwrap();
        assert_eq!(esito.ricollegate, ["TA"]);
        assert_eq!(esito.mancanti, ["TB"]);
        assert_eq!(db.chiamate.len(), 1);
        let _ = std::fs::remove_dir_all(&base);
    }
}
