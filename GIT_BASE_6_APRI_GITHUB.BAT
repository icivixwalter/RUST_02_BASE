@echo off
REM GIT_BASE_6_APRI_GITHUB.BAT - RUST_02_BASE (02_BASE): apre nel browser la pagina GitHub della cartella.
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\REGOLE.md, regola 2.1 Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\BAT\GIT_REPOSITORY.ps1" -Azione GitHub -Cartella "02_BASE"
if not defined NAVIGATORE_RUST pause
