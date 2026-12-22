@echo off
cd /d "%~dp0"
where cargo >nul 2>nul
if %errorlevel% neq 0 (
    echo Rust no esta instalado.
    echo Instalalo desde https://rustup.rs
    pause
    exit /b 1
)
echo Compilando RustCraft...
cargo run --release
pause
