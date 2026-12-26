@echo off
setlocal
chcp 65001 >nul

where link.exe >nul 2>&1
if errorlevel 1 (
    if exist "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" (
        call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul
    ) else if exist "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" (
        call "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
    ) else if exist "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" (
        call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
    )
)

cargo build --release --target x86_64-pc-windows-msvc
if errorlevel 1 exit /b %errorlevel%

if not exist "build" mkdir "build"
copy /y "target\x86_64-pc-windows-msvc\release\DesktopIcons_x64.exe" "build\DesktopIcons_x64.exe" >nul
if errorlevel 1 exit /b %errorlevel%

echo Build succeeded: build\DesktopIcons_x64.exe
endlocal
