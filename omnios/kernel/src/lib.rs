pub mod gdt;
pub mod interrupts;
pub mod memory;
pub mod logger;
pub mod vga_buffer;

use bootloader::BootInfo;
use core::panic::PanicInfo;

/// Inicializa o kernel
pub fn init(boot_info: &'static BootInfo) {
    // Inicializa o logger primeiro
    logger::init();
    
    // Inicializa GDT
    gdt::init();
    
    // Inicializa sistema de memória
    memory::init(boot_info);
    
    // Inicializa interrupções
    interrupts::init();
}

/// Loop principal do kernel usando HLT
pub fn hlt_loop() -> ! {
    loop {
        x86_64::instructions::hlt();
    }
}

/// Função para sair do QEMU
pub fn exit_qemu(exit_code: QemuExitCode) {
    use x86_64::instructions::port::Port;

    unsafe {
        let mut port = Port::new(0xf4);
        port.write(exit_code as u32);
    }
}

/// Códigos de saída do QEMU
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum QemuExitCode {
    Success = 0x10,
    Failed = 0x11,
}

/// Handler de pânico para testes
pub fn test_panic_handler(info: &PanicInfo) -> ! {
    println!("❌ PANIC: {}", info);
    
    // Log no serial também
    if let Some(args) = info.message() {
        if let Some(s) = args.as_str() {
            logger::serial_println!("PANIC: {}", s);
        }
    }
    
    // Trava o sistema
    hlt_loop();
}

/// Runner de testes
pub fn test_runner(tests: &[&dyn Fn()]) {
    println!("🧪 Executando {} testes", tests.len());
    
    for test in tests {
        test();
    }
    
    println!("✅ Todos os testes passaram!");
    
    // Sai do QEMU após testes
    exit_qemu(QemuExitCode::Success);
}

/// Funções de print para o kernel
pub fn print(args: core::fmt::Arguments) {
    vga_buffer::WRITER.lock().write_fmt(args).unwrap();
}

pub fn println(args: core::fmt::Arguments) {
    print(args);
    print(core::format_args!("\n"));
}

/// Macros de print
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::print(core::format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print(core::format_args!("\n")));
    ($($arg:tt)*) => ($crate::print(core::format_args!($($arg)*)));
}
