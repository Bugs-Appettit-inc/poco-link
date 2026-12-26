@echo off
rem Compila o poco-link.exe no Windows (precisa do Rust: https://rustup.rs)
cargo build --release
if errorlevel 1 exit /b 1
echo.
echo Pronto: target\release\poco-link.exe
echo Copie o poco-link.exe pra pasta do scrcpy (junto do scrcpy.exe e adb.exe)
echo e rode:  poco-link doctor   depois   poco-link run desktop
