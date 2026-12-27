@echo off
setlocal
chcp 65001 >nul
pushd "%~dp0" || exit /b 1
set "APP=.\rhythm-market.exe"
if exist "%APP%" goto ready
if not exist Cargo.toml goto missing
where cargo >nul 2>nul
if errorlevel 1 goto missing
cargo build --release --locked
if errorlevel 1 goto done
set "APP=.\target\release\rhythm-market.exe"
:ready
if "%~1"=="" goto picker
"%APP%" launch iphone "%~1"
goto done
:picker
"%APP%" launch iphone
goto done
:missing
echo 请完整解压 Windows 使用包。源码版需要安装 Rust 工具链并在项目目录编译。
:done
popd
pause
