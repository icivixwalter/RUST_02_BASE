//! Errore comune a tutti i crate.
//!
//! Le funzioni non bloccano il programma: restituiscono `Result` e il motivo,
//! con il punto di chiamata che finisce nel log (regole R4 e R5 di MSYS).

use std::fmt;

/// Errore con il motivo e il punto di chiamata (per esempio `"casa_auto::bolli::calcola #03.02#"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Errore {
    /// Descrizione leggibile del problema.
    pub motivo: String,
    /// Punto del codice in cui l'errore e' stato rilevato.
    pub punto: String,
}

impl Errore {
    /// Crea un errore dal motivo e dal punto di chiamata.
    pub fn nuovo(punto: impl Into<String>, motivo: impl Into<String>) -> Self {
        Self {
            motivo: motivo.into(),
            punto: punto.into(),
        }
    }
}

impl fmt::Display for Errore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.punto, self.motivo)
    }
}

impl std::error::Error for Errore {}

/// Risultato standard dei crate del progetto.
pub type Risultato<T> = Result<T, Errore>;

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn il_messaggio_contiene_punto_e_motivo() {
        let e = Errore::nuovo("prova #01#", "file mancante");
        assert_eq!(e.to_string(), "[prova #01#] file mancante");
    }
}
