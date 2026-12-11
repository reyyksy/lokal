@echo off
chcp 65001 > nul
setlocal
cd /d "%~dp0"

set "BIN_DIR=target\release"
set "SERVER_BIN=%BIN_DIR%\lokal-server.exe"
set "MANAGE_BIN=%BIN_DIR%\manage-account.exe"

if not exist "%SERVER_BIN%" (
    where cargo >nul 2>&1
    if %errorlevel% neq 0 (
        echo.
        echo   [X] Rust / Cargo belum terpasang!
        echo       Install Rust dari https://rustup.rs/
        echo.
        pause
        exit /b 1
    )
    echo.
    echo   [*] Mengompilasi LAN File Explorer (mode release^)...
    cargo build --release
    if %errorlevel% neq 0 exit /b 1
)

if not exist "shared" mkdir "shared"

:MENU
cls
echo.
echo   ========================================================
echo       LAN FILE EXPLORER (Rust Edition) - Management
echo   ========================================================
echo.
echo   1) Jalankan Server (port 3000)
echo   2) Kelola Akun, Hak Akses & Traffic Log
echo   3) Build Ulang Binary (cargo build --release)
echo   4) Keluar
echo.
set /p pilihan="  Pilihan [1-4]: "

if "%pilihan%"=="1" (
    "%SERVER_BIN%"
    pause
    goto :MENU
)
if "%pilihan%"=="2" (
    "%MANAGE_BIN%"
    goto :MENU
)
if "%pilihan%"=="3" (
    cargo build --release
    pause
    goto :MENU
)
if "%pilihan%"=="4" exit /b 0
goto :MENU
