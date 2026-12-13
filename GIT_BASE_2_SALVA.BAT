@echo off
REM GIT_BASE_2_SALVA.BAT - RUST_02_BASE (02_BASE): commit (chiede il messaggio) e push con SI, anche dei micro che ha sotto.
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\PROCESSO.md, sezione Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\BAT\GIT_REPOSITORY.ps1" -Azione Salva -Chiedi -Cartella "02_BASE"
if not defined NAVIGATORE_RUST pause
