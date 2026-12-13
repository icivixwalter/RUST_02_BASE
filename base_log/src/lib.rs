//! Log del progetto (da `Cls01_LOG` di TB12).
//!
//! Un file per tipo e per giorno: `<cartella>\<TIPO>_<AAAA_MM_GG>.log`, una riga per messaggio
//! con il punto di chiamata. L'ora e' UTC (la libreria standard non conosce il fuso).
//! I file vecchi non si cancellano (regola 7): [`Log::scaduti`] li elenca, li si manda nel cestino a mano.
//! Un messaggio va a video solo se l'opzione [`Log::con_avvisi_a_video`] e' accesa.

use base_err::{Errore, Risultato};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Secondi in un giorno: servono a contare i giorni dall'epoca Unix (1/1/1970).
const SECONDI_GIORNO: u64 = 86_400;

/// Tipo di messaggio; decide il file di destinazione.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    /// Informazione di servizio.
    Info,
    /// Avviso: operazione annullata o non pronta (regola R5).
    Avviso,
    /// Errore.
    Errore,
}

impl Tipo {
    /// Nome usato nel file e nella riga.
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Info => "INFO",
            Tipo::Avviso => "AVVISO",
            Tipo::Errore => "ERRORE",
        }
    }
}

/// Data e ora (UTC) con precisione al secondo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Istante {
    /// Anno.
    pub anno: i64,
    /// Mese 1-12.
    pub mese: u32,
    /// Giorno 1-31.
    pub giorno: u32,
    /// Ora 0-23.
    pub ora: u32,
    /// Minuto 0-59.
    pub minuto: u32,
    /// Secondo 0-59.
    pub secondo: u32,
}

impl Istante {
    /// Istante a partire dai secondi trascorsi dal 1970-01-01 UTC.
    pub fn da_secondi_unix(secondi: u64) -> Self {
        let giorni = (secondi / SECONDI_GIORNO) as i64;
        let resto = (secondi % SECONDI_GIORNO) as u32;
        // Algoritmo di Howard Hinnant (civil_from_days).
        let z = giorni + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let giorno = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let mese = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let anno = yoe + era * 400 + i64::from(mese <= 2);
        Self {
            anno,
            mese,
            giorno,
            ora: resto / 3_600,
            minuto: resto % 3_600 / 60,
            secondo: resto % 60,
        }
    }

    /// Istante attuale. Se l'orologio e' prima del 1970 restituisce il 1970-01-01.
    pub fn adesso() -> Self {
        let s = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self::da_secondi_unix(s)
    }

    /// Numero del giorno dal 1970-01-01 (serve a confrontare le date).
    pub fn giorni_da_epoca(anno: i64, mese: u32, giorno: u32) -> i64 {
        let a = anno - i64::from(mese <= 2);
        let era = a.div_euclid(400);
        let yoe = a.rem_euclid(400);
        let m = i64::from(mese);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(giorno) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Data per il nome del file di log: `AAAA_MM_GG`.
    fn data_file(&self) -> String {
        format!("{:04}_{:02}_{:02}", self.anno, self.mese, self.giorno)
    }

    /// Data e ora per l'inizio di ogni riga del log: `AAAA-MM-GG hh:mm:ss`.
    fn data_ora(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.anno, self.mese, self.giorno, self.ora, self.minuto, self.secondo
        )
    }
}

/// Log su file in una cartella (di norma `<cartella del programma>\Logs`).
#[derive(Debug, Clone)]
pub struct Log {
    /// Cartella dei file di log; si crea al primo messaggio.
    cartella: PathBuf,
    /// Se `true`, avvisi ed errori si scrivono anche a video (standard error), oltre che nel file.
    avvisi_a_video: bool,
}

impl Log {
    /// Log che scrive nella cartella indicata (si crea al primo messaggio).
    pub fn nuovo(cartella: impl Into<PathBuf>) -> Self {
        Self {
            cartella: cartella.into(),
            avvisi_a_video: false,
        }
    }

    /// Accende o spegne la copia a video (stderr) di avvisi ed errori (opzione `MostraAvvisi`).
    pub fn con_avvisi_a_video(mut self, acceso: bool) -> Self {
        self.avvisi_a_video = acceso;
        self
    }

    /// Cartella dei file di log.
    pub fn cartella(&self) -> &Path {
        &self.cartella
    }

    /// Percorso del file di un tipo in un giorno.
    pub fn file_del(&self, tipo: Tipo, quando: &Istante) -> PathBuf {
        self.cartella
            .join(format!("{}_{}.log", tipo.nome(), quando.data_file()))
    }

    /// Scrive un messaggio con l'ora attuale; restituisce il file usato.
    pub fn scrivi(&self, tipo: Tipo, punto: &str, messaggio: &str) -> Risultato<PathBuf> {
        self.scrivi_a(&Istante::adesso(), tipo, punto, messaggio)
    }

    /// Scrive un messaggio con un istante dato (usato dai test).
    pub fn scrivi_a(
        &self,
        quando: &Istante,
        tipo: Tipo,
        punto: &str,
        messaggio: &str,
    ) -> Risultato<PathBuf> {
        const QUI: &str = "base_log::Log::scrivi_a #01#";
        fs::create_dir_all(&self.cartella).map_err(|e| {
            Errore::nuovo(QUI, format!("cartella {:?} non creata: {e}", self.cartella))
        })?;
        let file = self.file_del(tipo, quando);
        let riga = format!(
            "{} [{}] {}",
            quando.data_ora(),
            punto,
            messaggio.replace(['\r', '\n'], " ")
        );
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&file)
            .map_err(|e| Errore::nuovo(QUI, format!("file {file:?} non aperto: {e}")))?;
        writeln!(f, "{riga}")
            .map_err(|e| Errore::nuovo(QUI, format!("file {file:?} non scritto: {e}")))?;
        if self.avvisi_a_video && tipo != Tipo::Info {
            eprintln!("{} {riga}", tipo.nome());
        }
        Ok(file)
    }

    /// Scrive un messaggio informativo.
    pub fn info(&self, punto: &str, messaggio: &str) -> Risultato<PathBuf> {
        self.scrivi(Tipo::Info, punto, messaggio)
    }

    /// Scrive un avviso.
    pub fn avviso(&self, punto: &str, messaggio: &str) -> Risultato<PathBuf> {
        self.scrivi(Tipo::Avviso, punto, messaggio)
    }

    /// Scrive un [`Errore`] (punto e motivo vengono dall'errore stesso).
    pub fn errore(&self, e: &Errore) -> Risultato<PathBuf> {
        self.scrivi(Tipo::Errore, &e.punto, &e.motivo)
    }

    /// File di log piu' vecchi di `giorni` giorni rispetto a `oggi`. Non li cancella (regola 7).
    pub fn scaduti_al(&self, oggi: &Istante, giorni: u32) -> Risultato<Vec<PathBuf>> {
        const QUI: &str = "base_log::Log::scaduti_al #01#";
        if !self.cartella.exists() {
            return Ok(Vec::new());
        }
        let limite =
            Istante::giorni_da_epoca(oggi.anno, oggi.mese, oggi.giorno) - i64::from(giorni);
        let voci = fs::read_dir(&self.cartella).map_err(|e| {
            Errore::nuovo(
                QUI,
                format!("cartella {:?} illeggibile: {e}", self.cartella),
            )
        })?;
        let mut elenco: Vec<PathBuf> = voci
            .filter_map(|v| v.ok().map(|v| v.path()))
            .filter(|p| data_del_file(p).is_some_and(|g| g < limite))
            .collect();
        elenco.sort();
        Ok(elenco)
    }

    /// Come [`Log::scaduti_al`] con la data di oggi.
    pub fn scaduti(&self, giorni: u32) -> Risultato<Vec<PathBuf>> {
        self.scaduti_al(&Istante::adesso(), giorni)
    }
}

/// Giorno dall'epoca ricavato dal nome `<TIPO>_<AAAA_MM_GG>.log`, `None` se il nome non e' di un log.
fn data_del_file(p: &Path) -> Option<i64> {
    let nome = p.file_name()?.to_str()?.strip_suffix(".log")?;
    let mut parti = nome.rsplit('_');
    let giorno: u32 = parti.next()?.parse().ok()?;
    let mese: u32 = parti.next()?.parse().ok()?;
    let anno: i64 = parti.next()?.parse().ok()?;
    parti.next()?; // il tipo deve esserci
    ((1..=12).contains(&mese) && (1..=31).contains(&giorno))
        .then(|| Istante::giorni_da_epoca(anno, mese, giorno))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod test {
    use super::*;

    fn cartella_prova(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("base_log_{nome}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        p
    }

    #[test]
    fn istante_da_secondi_noti() {
        assert_eq!(
            Istante::da_secondi_unix(0).data_ora(),
            "1970-01-01 00:00:00"
        );
        // 2000-02-29 12:34:56 UTC (anno bisestile)
        assert_eq!(
            Istante::da_secondi_unix(951_827_696).data_ora(),
            "2000-02-29 12:34:56"
        );
        // 2026-12-12 00:00:00 UTC
        assert_eq!(
            Istante::da_secondi_unix(1_797_033_600).data_ora(),
            "2026-12-12 00:00:00"
        );
    }

    #[test]
    fn giorni_da_epoca_coerente() {
        assert_eq!(Istante::giorni_da_epoca(1970, 1, 1), 0);
        assert_eq!(
            Istante::giorni_da_epoca(2000, 3, 1) - Istante::giorni_da_epoca(2000, 2, 28),
            2
        );
    }

    #[test]
    fn scrive_una_riga_per_tipo_e_giorno() {
        let c = cartella_prova("scrive");
        let log = Log::nuovo(&c);
        let t = Istante::da_secondi_unix(1_797_033_600);
        let f = log
            .scrivi_a(&t, Tipo::Errore, "prova #01#", "riga1\nriga2")
            .unwrap();
        assert!(f.ends_with("ERRORE_2026_12_12.log"));
        log.scrivi_a(&t, Tipo::Errore, "prova #02#", "altro")
            .unwrap();
        let testo = fs::read_to_string(&f).unwrap();
        assert_eq!(
            testo,
            "2026-12-12 00:00:00 [prova #01#] riga1 riga2\n2026-12-12 00:00:00 [prova #02#] altro\n"
        );
        let _ = fs::remove_dir_all(&c);
    }

    #[test]
    fn errore_scrive_punto_e_motivo() {
        let c = cartella_prova("errore");
        let log = Log::nuovo(&c);
        let f = log.errore(&Errore::nuovo("x #01#", "guasto")).unwrap();
        assert!(fs::read_to_string(f).unwrap().contains("[x #01#] guasto"));
        let _ = fs::remove_dir_all(&c);
    }

    #[test]
    fn elenca_i_scaduti_senza_cancellarli() {
        let c = cartella_prova("scaduti");
        let log = Log::nuovo(&c);
        let vecchio = Istante::da_secondi_unix(1_797_033_600 - 40 * SECONDI_GIORNO);
        let recente = Istante::da_secondi_unix(1_797_033_600 - 5 * SECONDI_GIORNO);
        let f1 = log.scrivi_a(&vecchio, Tipo::Info, "p", "m").unwrap();
        let f2 = log.scrivi_a(&recente, Tipo::Info, "p", "m").unwrap();
        fs::write(c.join("note.txt"), "x").unwrap();
        let oggi = Istante::da_secondi_unix(1_797_033_600);
        assert_eq!(log.scaduti_al(&oggi, 30).unwrap(), vec![f1.clone()]);
        assert!(f1.exists() && f2.exists());
        let _ = fs::remove_dir_all(&c);
    }

    #[test]
    fn cartella_assente_non_e_un_errore() {
        let log = Log::nuovo(cartella_prova("assente"));
        assert!(log.scaduti(30).unwrap().is_empty());
    }
}
