# Boot do OmniOS

Este diretório contém documentação sobre o processo de boot do OmniOS.

## 🔄 Processo de Boot

### 1. Inicialização do Hardware
- **BIOS/UEFI** carrega o bootloader
- **Bootloader** localiza e carrega o kernel
- **Kernel** assume controle do sistema

### 2. Sequência de Inicialização
```
BIOS/UEFI → Bootloader → Kernel → Sistema
```

### 3. Componentes do Boot

#### Bootloader
- Usa o crate `bootloader` versão 0.10+
- Suporte a BIOS e UEFI
- Gera imagem bootável em `target/omnios/OmniOS.img`

#### Kernel
- Compilado com `no_std` e `no_main`
- Target: `x86_64-unknown-none`
- Usa `build-std` para compilar core e alloc

### 4. Configuração de Build

#### .cargo/config.toml
```toml
[build]
target = "x86_64-unknown-none"

[unstable]
build-std = ["core", "compiler_builtins", "alloc"]
```

#### build.rs
- Gera imagem bootável usando bootloader
- Configura parâmetros do kernel
- Output: `target/omnios/OmniOS.img`

## 🚀 Execução

### Via Makefile
```bash
make build    # Compila kernel e gera imagem
make run      # Executa no QEMU
```

### Via Scripts
```bash
./tools/run-qemu.sh        # Linux/macOS
./tools/run-qemu.bat       # Windows
```

### Parâmetros QEMU
```bash
qemu-system-x86_64 \
  -drive format=raw,file=target/omnios/OmniOS.img \
  -serial stdio \
  -display default,show-cursor=on \
  -smp 2 -m 256M
```

## 🔧 Troubleshooting

### Imagem não encontrada
```bash
make clean && make build
```

### Erro de compilação
```bash
cargo clean
cargo build -p omnios-kernel
```

### QEMU não inicia
```bash
# Verifica se a imagem existe
ls -la target/omnios/

# Verifica permissões (Linux)
chmod +x tools/run-qemu.sh
```

## 📁 Estrutura de Arquivos

```
boot/
├── README.md              # Esta documentação
└── (futuros arquivos de boot)

target/omnios/
└── OmniOS.img            # Imagem bootável gerada
```

## 🔍 Debug

### Logs de Boot
- **Serial**: COM1 (0x3F8) - 115200 baud
- **VGA**: Buffer de texto em memória
- **QEMU**: `-serial stdio` para output no terminal

### Informações de Debug
```bash
# Executa em modo headless para ver logs
make run-headless

# Verifica tamanho da imagem
ls -lh target/omnios/OmniOS.img
```

## 🚧 Desenvolvimento Futuro

- [ ] Suporte a múltiplas arquiteturas
- [ ] Bootloader customizado
- [ ] Configuração de boot via arquivo
- [ ] Suporte a boot de rede
- [ ] Verificação de integridade da imagem
