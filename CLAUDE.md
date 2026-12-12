# 02_BASE - regole del livello (differenze rispetto alla radice)

Librerie comuni `base_<nome>`. Regole di dipendenza in `97_REGOLE\DIPENDENZE.md` (R4): `base_err` non dipende da niente; `base_log` solo da `base_err`; gli altri `base_*` solo da `base_err` e `base_log`. Nessun `base_*` dipende da un macro o da un micro.

| Crate | Cosa fa |
|---|---|
| `base_err` | `Errore` (motivo + punto di chiamata) e `Risultato<T>` |
| `base_log` | log su file per tipo e per giorno (da `Cls01_LOG`); i file vecchi si elencano, non si cancellano |
| `base_config` | configurazione `chiave = valore` con sezioni |
| `base_db` | trait `Database`, `con_transazione`, `ricollega_tutti`; nessun motore dentro (decisione D2) |
| `base_catalogo` | lettura e controllo di `03_CODICI\CODICI.csv` |

`TEMPLATE_MICRO` è il modello dei micro (non è un crate del workspace).
