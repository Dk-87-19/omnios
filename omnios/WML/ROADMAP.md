# Roadmap de Desenvolvimento - OmniOS

## 🗺️ Visão Geral

Este roadmap define os marcos de desenvolvimento do OmniOS, organizados em milestones incrementais que constroem funcionalidade de forma sistemática.

## 🎯 Milestone M0: Boot e Print (ATUAL)

**Status**: 🟡 Em Desenvolvimento  
**Prazo**: Dezembro 2024  
**Objetivo**: Sistema básico que boota e exibe mensagens

### ✅ Funcionalidades Implementadas
- [x] Estrutura básica do projeto
- [x] Configuração do Dev Container
- [x] Kernel com `no_std` e `no_main`
- [x] Sistema de logging dual (Serial + VGA)
- [x] GDT básica e IDT inicial
- [x] Bootloader funcional

### 🔄 Em Progresso
- [ ] Banner do sistema no boot
- [ ] Loop principal com HLT
- [ ] Tratamento básico de interrupções
- [ ] Gerenciamento de memória inicial

### 📋 Tarefas Pendentes
- [ ] Testes de boot no QEMU
- [ ] Documentação de uso
- [ ] Scripts de automação
- [ ] CI/CD básico

### 🧪 Critérios de Aceitação
- [ ] Kernel compila sem erros
- [ ] Imagem bootável é gerada
- [ ] Sistema inicia no QEMU
- [ ] Banner "OmniOS" é exibido
- [ ] Sistema entra em loop HLT

---

## 🚀 Milestone M1: Interrupts e Teclado

**Status**: ⏳ Planejado  
**Prazo**: Janeiro 2025  
**Objetivo**: Sistema de interrupções funcional e input de teclado

### 🎯 Funcionalidades Planejadas
- [ ] Sistema completo de interrupções
- [ ] Handler de teclado funcional
- [ ] Timer (PIT) configurado
- [ ] Tratamento de exceções
- [ ] Sistema de logging aprimorado

### 🔧 Componentes Técnicos
- [ ] PIC 8259 configurado
- [ ] IDT completa com handlers
- [ ] Keyboard driver (pc-keyboard)
- [ ] Timer driver (PIT)
- [ ] Exception handlers

### 📊 Métricas de Sucesso
- [ ] Interrupções respondem corretamente
- [ ] Teclado aceita input
- [ ] Timer funciona em intervalos regulares
- [ ] Sistema estável com interrupções

---

## 💾 Milestone M2: Heap e Alloc

**Status**: ⏳ Planejado  
**Prazo**: Fevereiro 2025  
**Objetivo**: Sistema de memória robusto com heap dinâmico

### 🎯 Funcionalidades Planejadas
- [ ] Frame allocator otimizado
- [ ] Heap global funcional
- [ ] Gerenciamento de páginas
- [ ] Memory mapping avançado
- [ ] Garbage collection básico

### 🔧 Componentes Técnicos
- [ ] Frame allocator com bitmap
- [ ] Heap com linked_list_allocator
- [ ] Page table management
- [ ] Memory protection
- [ ] Memory defragmentation

### 📊 Métricas de Sucesso
- [ ] Alocação de memória funciona
- [ ] Heap cresce dinamicamente
- [ ] Memory leaks são prevenidos
- [ ] Performance de alocação aceitável

---

## 📁 Milestone M3: VFS Stub

**Status**: ⏳ Planejado  
**Prazo**: Março 2025  
**Objetivo**: Sistema de arquivos virtual básico

### 🎯 Funcionalidades Planejadas
- [ ] VFS interface definida
- [ ] Sistema de arquivos em memória
- [ ] Operações básicas de arquivo
- [ ] Mount/unmount de sistemas
- [ ] Path resolution

### 🔧 Componentes Técnicos
- [ ] VFS abstraction layer
- [ ] In-memory filesystem
- [ ] File operations (open, read, write, close)
- [ ] Directory operations
- [ ] File descriptors

### 📊 Métricas de Sucesso
- [ ] Arquivos podem ser criados/abertos
- [ ] Operações de I/O funcionam
- [ ] Sistema de diretórios funciona
- [ ] Performance de I/O aceitável

---

## 🎯 Milestone M4: ELF Loader e Userland

**Status**: ⏳ Planejado  
**Prazo**: Abril 2025  
**Objetivo**: Carregamento de executáveis e ambiente de usuário

### 🎯 Funcionalidades Planejadas
- [ ] ELF loader funcional
- [ ] Process creation
- [ ] Basic userland
- [ ] System calls
- [ ] Process isolation

### 🔧 Componentes Técnicos
- [ ] ELF parser e loader
- [ ] Process management
- [ ] User space memory
- [ ] System call interface
- [ ] Process scheduler

### 📊 Métricas de Sucesso
- [ ] Executáveis ELF são carregados
- [ ] Processos são criados
- [ ] System calls funcionam
- [ ] Userland é funcional

---

## 🔄 Milestone M5: Pipes e IPC

**Status**: ⏳ Planejado  
**Prazo**: Maio 2025  
**Objetivo**: Comunicação entre processos e sistema de mensagens

### 🎯 Funcionalidades Planejadas
- [ ] Named pipes
- [ ] Message passing
- [ ] Shared memory
- [ ] Process communication
- [ ] IPC primitives

### 🔧 Componentes Técnicos
- [ ] Pipe implementation
- [ ] Message queue system
- [ ] Shared memory management
- [ ] IPC protocols
- [ ] Process synchronization

### 📊 Métricas de Sucesso
- [ ] Pipes funcionam entre processos
- [ ] Mensagens são trocadas
- [ ] Memória compartilhada funciona
- [ ] Sistema de IPC é estável

---

## 🎨 Milestone M6: Interface Gráfica Básica

**Status**: ⏳ Planejado  
**Prazo**: Junho 2025  
**Objetivo**: Interface gráfica mínima funcional

### 🎯 Funcionalidades Planejadas
- [ ] Framebuffer driver
- [ ] Basic windowing system
- [ ] Simple GUI elements
- [ ] Input handling
- [ ] Graphics primitives

### 🔧 Componentes Técnicos
- [ ] Framebuffer management
- [ ] Window manager
- [ ] Graphics library
- [ ] Event system
- [ ] Drawing primitives

### 📊 Métricas de Sucesso
- [ ] Interface gráfica é exibida
- [ ] Elementos básicos funcionam
- [ ] Input é processado
- [ ] Performance gráfica aceitável

---

## 🌐 Milestone M7: Rede e Conectividade

**Status**: ⏳ Planejado  
**Prazo**: Julho 2025  
**Objetivo**: Funcionalidades básicas de rede

### 🎯 Funcionalidades Planejadas
- [ ] TCP/IP stack
- [ ] Network drivers
- [ ] Socket API
- [ ] Basic networking tools
- [ ] Network configuration

### 🔧 Componentes Técnicos
- [ ] Network protocol stack
- [ ] Ethernet drivers
- [ ] Socket implementation
- [ ] Network utilities
- [ ] Network management

### 📊 Métricas de Sucesso
- [ ] Conexões de rede funcionam
- [ ] Protocolos TCP/IP funcionam
- [ ] Sockets são funcionais
- [ ] Ferramentas de rede funcionam

---

## 🚀 Milestone M8: Sistema Completo

**Status**: ⏳ Planejado  
**Prazo**: Agosto 2025  
**Objetivo**: Sistema operacional funcional e estável

### 🎯 Funcionalidades Planejadas
- [ ] Sistema completo integrado
- [ ] Aplicações básicas
- [ ] Documentação completa
- [ ] Testes abrangentes
- [ ] Release candidate

### 🔧 Componentes Técnicos
- [ ] System integration
- [ ] Application ecosystem
- [ ] Comprehensive testing
- [ ] Performance optimization
- [ ] Security hardening

### 📊 Métricas de Sucesso
- [ ] Sistema é estável
- [ ] Aplicações funcionam
- [ ] Performance é aceitável
- [ ] Segurança é robusta

---

## 🔮 Visão de Longo Prazo (M9+)

### **2026-2027**
- [ ] Suporte a múltiplas arquiteturas
- [ ] Sistema de pacotes avançado
- [ ] Virtualização integrada
- [ ] Cloud-native features
- [ ] Machine learning integration

### **2028-2030**
- [ ] Sistema distribuído
- [ ] Edge computing support
- [ ] Quantum computing integration
- [ ] AI-powered optimization
- [ ] Universal compatibility

---

## 📊 Métricas de Progresso

### **Progresso Geral**: 15%
- **M0**: 75% (Em desenvolvimento)
- **M1**: 0% (Planejado)
- **M2**: 0% (Planejado)
- **M3**: 0% (Planejado)
- **M4**: 0% (Planejado)
- **M5**: 0% (Planejado)
- **M6**: 0% (Planejado)
- **M7**: 0% (Planejado)
- **M8**: 0% (Planejado)

### **Indicadores de Qualidade**
- **Cobertura de Testes**: 0%
- **Documentação**: 40%
- **Performance**: N/A
- **Estabilidade**: N/A

---

## 🤝 Contribuição

### **Como Contribuir**
1. **Escolha um milestone** que te interessa
2. **Fork o projeto** e crie uma branch
3. **Implemente as funcionalidades** planejadas
4. **Escreva testes** para suas mudanças
5. **Documente** suas contribuições
6. **Abra um Pull Request**

### **Áreas de Foco**
- **Kernel Development**: Core do sistema
- **Driver Development**: Suporte a hardware
- **Userland**: Aplicações e ferramentas
- **Documentation**: Docs e tutoriais
- **Testing**: Testes e qualidade

---

*Este roadmap é um documento vivo que evolui com o projeto e feedback da comunidade.*
