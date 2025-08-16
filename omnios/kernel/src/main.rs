#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(omnios_kernel::test_runner)]
#![reexport_test_harness_main = "test_main"]

extern crate alloc;

use bootloader::{BootInfo, entry_point};
use core::panic::PanicInfo;
use omnios_kernel::{println, print, hlt_loop};

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    // Inicializa o kernel
    omnios_kernel::init(boot_info);
    
    // Banner do sistema
    println!();
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                        OmniOS :: kernel 0.1.0               ║");
    println!("║              WML fusion: NT-style services | POSIX-like     ║");
    println!("║                    userland | Mach-like messaging           ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!();
    
    // Status de inicialização
    println!("✅ GDT inicializado");
    println!("✅ IDT inicializado");
    println!("✅ PIC inicializado");
    println!("✅ Timer inicializado");
    println!("✅ Teclado inicializado");
    println!("✅ Gerenciador de memória inicializado");
    println!("✅ Logger dual (Serial + VGA) inicializado");
    println!();
    println!("🚀 boot OK - entering idle loop...");
    println!();
    
    // Loop principal do kernel
    hlt_loop();
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    omnios_kernel::test_panic_handler(info)
}

#[cfg(test)]
fn test_main() {
    // Executa testes do kernel
    test_main();
    omnios_kernel::exit_qemu(omnios_kernel::QemuExitCode::Success);
}
