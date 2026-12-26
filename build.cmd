@echo off
setlocal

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

rem Optional Authenticode signing via local Windows Certificate Store (never store certs in repo)
where signtool.exe >nul 2>&1
if not errorlevel 1 (
    if defined CODESIGN_THUMBPRINT (
        signtool.exe sign /fd SHA256 /sha1 "%CODESIGN_THUMBPRINT%" /tr http://timestamp.digicert.com /td SHA256 /d "DesktopIcons_x64" "build\DesktopIcons_x64.exe"
    ) else (
        signtool.exe sign /fd SHA256 /n "DesktopIcons_x64 (self-signed)" /tr http://timestamp.digicert.com /td SHA256 /d "DesktopIcons_x64" "build\DesktopIcons_x64.exe" >nul 2>&1
    )
)

rem Generate SHA-256 checksum file via certutil
set "EXE_SHA256="
for /f "skip=1 tokens=1" %%H in ('certutil -hashfile "build\DesktopIcons_x64.exe" SHA256 ^| findstr /v /i "CertUtil"') do (
    if not defined EXE_SHA256 set "EXE_SHA256=%%H"
)
> "build\DesktopIcons_x64.exe.sha256" echo %EXE_SHA256% *DesktopIcons_x64.exe

echo Build succeeded: build\DesktopIcons_x64.exe
echo SHA-256: %EXE_SHA256%
endlocal
