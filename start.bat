@echo off
chcp 65001 > nul
setlocal
cd /d "%~dp0"

set "BIN_DIR=target\release"
set "SERVER_BIN=%BIN_DIR%\lokal-server.exe"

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

echo.
echo   Menjalankan LAN Web File Explorer (Rust Engine)...
"%SERVER_BIN%" %*
pause
