@echo off
REM GIT_BASE_1_STATO.BAT - RUST_02_BASE (02_BASE): stato git della cartella e dei micro che ha sotto (sola lettura).
REM Generato da BAT\GENERA_BAT_GIT.ps1: non modificare a mano. La logica e' in BAT\GIT_REPOSITORY.ps1 (97_REGOLE\PROCESSO.md, sezione Git).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0..\BAT\GIT_REPOSITORY.ps1" -Azione Stato -Cartella "02_BASE"
if not defined NAVIGATORE_RUST pause
