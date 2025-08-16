@echo off
REM Script para executar OmniOS no QEMU (Windows)
REM Uso: run-qemu.bat [imagem]

setlocal enabledelayedexpansion

REM Configurações padrão
set "DEFAULT_IMG=target\omnios\OmniOS.img"
set "IMG=%1"
if "%IMG%"=="" set "IMG=%DEFAULT_IMG%"

REM Cores para output (Windows 10+)
color 0B

echo [INFO] Script de execução OmniOS para Windows
echo.

REM Verifica se a imagem existe
if not exist "%IMG%" (
    echo [WARN] Imagem não encontrada: %IMG%
    echo [INFO] Executando make build...
    
    if exist "make" (
        make build
    ) else if exist "cargo.exe" (
        cargo build -p omnios-kernel
    ) else (
        echo [ERROR] Make ou Cargo não encontrado. Execute 'cargo build' manualmente.
        pause
        exit /b 1
    )
    
    REM Verifica novamente
    if not exist "%IMG%" (
        echo [ERROR] Falha ao gerar imagem: %IMG%
        pause
        exit /b 1
    )
)

REM Verifica se QEMU está instalado
where qemu-system-x86_64.exe >nul 2>&1
if %errorlevel% neq 0 (
    echo [ERROR] QEMU não encontrado. Instale qemu-system-x86
    echo [INFO] Baixe em: https://www.qemu.org/download/#windows
    pause
    exit /b 1
)

REM Verifica se a imagem é válida
for %%A in ("%IMG%") do set "IMG_SIZE=%%~zA"
if %IMG_SIZE%==0 (
    echo [ERROR] Imagem vazia ou corrompida: %IMG%
    pause
    exit /b 1
)

REM Informações da imagem
echo [INFO] Iniciando OmniOS com imagem: %IMG%
echo [INFO] Tamanho: %IMG_SIZE% bytes
echo.

REM Executa QEMU
echo [INFO] Iniciando QEMU...
echo [INFO] Pressione Ctrl+C para parar
echo.

qemu-system-x86_64.exe ^
    -drive format=raw,file="%IMG%" ^
    -serial stdio ^
    -display gtk ^
    -smp 2 ^
    -m 256M ^
    -name "OmniOS v0.1.0" ^
    -vga std ^
    -soundhw all ^
    -rtc base=utc ^
    -boot d

echo.
echo [INFO] QEMU finalizado
pause
