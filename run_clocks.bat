@echo off
setlocal
set "SC=%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\lib\self-contained"
set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin;%PATH%"
cd /d "%~dp0"

if exist "Clocks.exe" (
    echo Launching Clocks.exe...
    start "" "Clocks.exe"
    exit /b 0
)

if not exist "target\libunwind.a" (
    if not exist "target" mkdir "target"
    copy /Y "%SC%\libgcc_eh.a" "target\libunwind.a" >nul
)

set "RUSTFLAGS=-C linker=rust-lld -C linker-flavor=ld.lld -L %SC% -L %~dp0target"
echo Building and starting Clocks...
cargo rustc --release --target x86_64-pc-windows-gnullvm -- -C "link-arg=%SC%\crt2.o"
if errorlevel 1 (
    echo.
    echo Failed to build Clocks. See the error above.
    pause
    exit /b 1
)

copy /Y "target\x86_64-pc-windows-gnullvm\release\clocks.exe" "Clocks.exe" >nul
start "" "Clocks.exe"
