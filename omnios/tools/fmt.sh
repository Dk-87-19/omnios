#!/usr/bin/env bash

# Script para formatação de código OmniOS
# Uso: ./fmt.sh

set -euo pipefail

# Cores para output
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

success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

echo "🎨 Formatando código OmniOS..."
echo

# Verifica se Rust está instalado
if ! command -v cargo >/dev/null 2>&1; then
    warn "Cargo não encontrado. Verifique se Rust está instalado."
    exit 1
fi

# Verifica se rustfmt está instalado
if ! cargo fmt --version >/dev/null 2>&1; then
    log "Instalando rustfmt..."
    rustup component add rustfmt
fi

# Formata o código
log "Formatando código Rust..."
if cargo fmt --all; then
    success "Formatação Rust concluída!"
else
    warn "Alguns arquivos não puderam ser formatados"
fi

# Verifica se clippy está disponível
if cargo clippy --version >/dev/null 2>&1; then
    log "Executando clippy para verificar código..."
    if cargo clippy --all-targets --all-features -- -D warnings; then
        success "Clippy passou sem problemas!"
    else
        warn "Clippy encontrou alguns problemas"
    fi
else
    log "Instalando clippy..."
    rustup component add clippy
    log "Executando clippy..."
    cargo clippy --all-targets --all-features -- -D warnings || true
fi

# Verifica se make está disponível
if command -v make >/dev/null 2>&1; then
    log "Executando make fmt..."
    make fmt || true
fi

echo
success "Formatação concluída!"
echo
echo "Arquivos formatados:"
find . -name "*.rs" -type f -exec echo "  {}" \;
echo
echo "Para verificar mudanças: git diff"
