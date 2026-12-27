@echo off
rem Apre Claude nella cartella 02_BASE, in una scheda di Windows Terminal con etichetta "02_BASE" e il colore del livello.
rem La logica sta nel bat della cartella madre; colore, etichetta e cartella nel profilo "RUST 02_BASE",
rem che si aggiorna con BAT\AVVIA_CLAUDE_AGGIORNA_PROFILI_WT.ps1 (97_REGOLE\REGOLE.md, regola 2.5).
call "%~dp0..\AVVIA_CLAUDE_RUST_PROJECT.bat" 02_BASE
