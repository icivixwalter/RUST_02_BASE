# DONE - 02_BASE

## F5 base (2026-12-12)
- Creati `base_log`, `base_config`, `base_db` (trait, senza motore), `base_catalogo`; `base_err` esisteva dalla F1. Solo libreria standard, nessuna dipendenza esterna.
- Scelte da confermare: l'ora dei log è UTC; `base_log` non cancella i file scaduti (regola 7), li elenca con `scaduti`.
