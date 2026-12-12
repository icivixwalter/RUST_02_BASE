# @COD@ - @NOME@

Regole generali: vedi la radice (`CLAUDE.md` e `97_REGOLE\`). Qui solo le differenze.
Master plan (la pagina di questo micro): `@BASEPATH@01_MASTER_PLAN/MASTER_PLAN.html#@CARTELLA_URL@` (si genera con `python 01_MASTER_PLAN\genera_master_plan.py`).
Salvataggi, bat e log: vedi `CLAUDE.md` della radice (cartelle libere `SALVATAGGI`, `BAT`, `LOG`).

## Scopo
(2 righe)

## Crate
- nome: `@CRATE@` (livello `@LIV@`, cartella `@CARTELLA@`, padre: @PADRE@)
- dipende solo da: `base_err` e dalle librerie di `02_BASE` (regola R2: mai da un altro progetto)
- tabelle possedute: nessuna per ora (prefisso oggetti Access `P@LIV@_@COD@_`)

## Comandi
- `cargo test -p @CRATE@`
- `cargo clippy -p @CRATE@ -- -D warnings`

## Eccezioni alle regole generali
(nessuna)
