#!/usr/bin/env bash

# Script para executar OmniOS no QEMU
# Uso: ./run-qemu.sh [imagem]

set -euo pipefail

# Configurações padrão
DEFAULT_IMG="target/omnios/OmniOS.img"
IMG="${1:-$DEFAULT_IMG}"

# Cores para output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Função para log colorido
log() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

# Verifica se a imagem existe
if [ ! -f "$IMG" ]; then
    warn "Imagem não encontrada: $IMG"
    log "Executando make build..."
    
    if command -v make >/dev/null 2>&1; then
        make build
    else
        error "Make não encontrado. Execute 'cargo build' manualmente."
        exit 1
    fi
    
    # Verifica novamente
    if [ ! -f "$IMG" ]; then
        error "Falha ao gerar imagem: $IMG"
        exit 1
    fi
fi

# Verifica se QEMU está instalado
if ! command -v qemu-system-x86_64 >/dev/null 2>&1; then
    error "QEMU não encontrado. Instale qemu-system-x86"
    exit 1
fi

# Verifica se a imagem é válida
if [ ! -s "$IMG" ]; then
    error "Imagem vazia ou corrompida: $IMG"
    exit 1
fi

# Informações da imagem
IMG_SIZE=$(du -h "$IMG" | cut -f1)
log "Iniciando OmniOS com imagem: $IMG ($IMG_SIZE)"

# Executa QEMU
log "Iniciando QEMU..."
log "Pressione Ctrl+C para parar"

exec qemu-system-x86_64 \
    -drive format=raw,file="$IMG" \
    -serial stdio \
    -display default,show-cursor=on \
    -smp 2 \
    -m 256M \
    -name "OmniOS v0.1.0" \
    -vga std \
    -soundhw all \
    -rtc base=utc \
    -boot d \
    -enable-kvm \
    -cpu host \
    -machine type=pc,accel=kvm
