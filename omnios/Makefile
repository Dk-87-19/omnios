# OmniOS Makefile
# Sistema operacional hobby em Rust

# Configurações
IMAGE = target/omnios/OmniOS.img
KERNEL = omnios-kernel
CARGO = cargo

# Targets principais
.PHONY: all build run run-headless fmt clean docker-build docker-run run-kvm

all: build

# Build do kernel e imagem bootável
build:
	@echo "🔨 Compilando OmniOS kernel..."
	$(CARGO) build -p $(KERNEL)
	@echo "✅ Kernel compilado com sucesso!"
	@echo "📁 Imagem gerada em: $(IMAGE)"
	@ls -lh $(IMAGE) 2>/dev/null || echo "⚠️  Imagem ainda não foi gerada pelo build.rs"

# Executa no QEMU com interface gráfica
run: build
	@echo "🚀 Iniciando OmniOS no QEMU..."
	@if [ -f "$(IMAGE)" ]; then \
		qemu-system-x86_64 -drive format=raw,file=$(IMAGE) \
			-serial stdio \
			-display default,show-cursor=on \
			-smp 2 -m 256M \
			-name "OmniOS v0.1.0"; \
	else \
		echo "❌ Imagem não encontrada. Execute 'make build' primeiro."; \
		exit 1; \
	fi

# Executa no QEMU sem GUI (modo headless)
run-headless: build
	@echo "🚀 Iniciando OmniOS no QEMU (headless)..."
	@if [ -f "$(IMAGE)" ]; then \
		qemu-system-x86_64 -nographic \
			-serial mon:stdio \
			-drive format=raw,file=$(IMAGE) \
			-smp 2 -m 256M \
			-name "OmniOS v0.1.0 (Headless)"; \
	else \
		echo "❌ Imagem não encontrada. Execute 'make build' primeiro."; \
		exit 1; \
	fi

# Executa no QEMU com aceleração KVM (Linux)
run-kvm: build
	@echo "🚀 Iniciando OmniOS no QEMU com KVM..."
	@if [ -f "$(IMAGE)" ]; then \
		qemu-system-x86_64 -drive format=raw,file=$(IMAGE) \
			-serial stdio \
			-display default,show-cursor=on \
			-smp 2 -m 256M \
			-accel kvm \
			-name "OmniOS v0.1.0 (KVM)"; \
	else \
		echo "❌ Imagem não encontrada. Execute 'make build' primeiro."; \
		exit 1; \
	fi

# Formata o código
fmt:
	@echo "🎨 Formatando código..."
	$(CARGO) fmt --all || true
	@echo "✅ Formatação concluída!"

# Limpa arquivos de build
clean:
	@echo "🧹 Limpando arquivos de build..."
	$(CARGO) clean
	@rm -rf target/omnios/
	@echo "✅ Limpeza concluída!"

# Build da imagem Docker
docker-build:
	@echo "🐳 Construindo imagem Docker..."
	docker build -t omnios-dev .devcontainer
	@echo "✅ Imagem Docker construída!"

# Executa container Docker
docker-run:
	@echo "🐳 Executando container Docker..."
	docker run --rm -it \
		-v "$(PWD):/work" \
		-w /work \
		--device /dev/kvm \
		--cap-add=SYS_ADMIN \
		omnios-dev bash
	@echo "✅ Container finalizado!"

# Verifica dependências
check-deps:
	@echo "🔍 Verificando dependências..."
	@command -v qemu-system-x86_64 >/dev/null 2>&1 || \
		{ echo "❌ QEMU não encontrado. Instale qemu-system-x86"; exit 1; }
	@command -v cargo >/dev/null 2>&1 || \
		{ echo "❌ Cargo não encontrado. Instale Rust"; exit 1; }
	@echo "✅ Todas as dependências estão instaladas!"

# Testa o kernel
test: build
	@echo "🧪 Executando testes..."
	$(CARGO) test -p $(KERNEL)
	@echo "✅ Testes concluídos!"

# Ajuda
help:
	@echo "OmniOS - Sistema Operacional Hobby em Rust"
	@echo ""
	@echo "Comandos disponíveis:"
	@echo "  build         - Compila o kernel e gera imagem bootável"
	@echo "  run           - Executa no QEMU com interface gráfica"
	@echo "  run-headless  - Executa no QEMU sem GUI (serial)"
	@echo "  run-kvm       - Executa no QEMU com aceleração KVM"
	@echo "  fmt           - Formata o código"
	@echo "  clean         - Limpa arquivos de build"
	@echo "  test          - Executa testes"
	@echo "  docker-build  - Constrói imagem Docker"
	@echo "  docker-run    - Executa container Docker"
	@echo "  check-deps    - Verifica dependências"
	@echo "  help          - Mostra esta ajuda"
	@echo ""
	@echo "Exemplo: make run"

# Target padrão
.DEFAULT_GOAL := help
