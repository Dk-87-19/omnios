use core::fmt;
use lazy_static::lazy_static;
use spin::Mutex;
use uart_16550::SerialPort;

lazy_static! {
    static ref SERIAL1: Mutex<SerialPort> = {
        let mut serial_port = unsafe { SerialPort::new(0x3F8) };
        serial_port.init();
        Mutex::new(serial_port)
    };
}

/// Logger dual que escreve tanto na serial quanto na VGA
pub struct DualLogger;

impl DualLogger {
    /// Inicializa o logger
    pub fn init() {
        // Configura a serial
        let mut serial = SERIAL1.lock();
        serial.init();
        serial.set_speed(115200);
        drop(serial);
        
        // Log inicial
        self::serial_println!("🔧 OmniOS Logger inicializado");
        self::serial_println!("📡 Serial: COM1 (0x3F8) configurado");
        self::serial_println!("🖥️  VGA: Buffer de texto ativo");
    }
}

/// Escreve na serial
pub fn serial_print(args: fmt::Arguments) {
    use core::fmt::Write;
    SERIAL1.lock().write_fmt(args).expect("Printing to serial failed");
}

/// Escreve na serial com nova linha
pub fn serial_println(args: fmt::Arguments) {
    serial_print(args);
    serial_print(core::format_args!("\n"));
}

/// Macro para print na serial
#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {
        $crate::logger::serial_print(core::format_args!($($arg)*));
    };
}

/// Macro para println na serial
#[macro_export]
macro_rules! serial_println {
    () => ($crate::logger::serial_println(core::format_args!("\n")));
    ($($arg:tt)*) => {
        $crate::logger::serial_println(core::format_args!($($arg)*));
    };
}

/// Inicializa o logger
pub fn init() {
    DualLogger::init();
}

/// Logger que implementa Write para ser usado com format!
pub struct SerialLogger;

impl fmt::Write for SerialLogger {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        serial_print(core::format_args!("{}", s));
        Ok(())
    }
}

/// Logger que implementa Write para VGA
pub struct VgaLogger;

impl fmt::Write for VgaLogger {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        // Usa o VGA buffer do módulo vga_buffer
        use crate::vga_buffer::WRITER;
        WRITER.lock().write_str(s).unwrap();
        Ok(())
    }
}

/// Função para log simultâneo em serial e VGA
pub fn log_dual(args: fmt::Arguments) {
    // Log na serial
    serial_print(args);
    
    // Log na VGA
    use crate::vga_buffer::WRITER;
    WRITER.lock().write_fmt(args).unwrap();
}

/// Macro para log dual
#[macro_export]
macro_rules! log_dual {
    ($($arg:tt)*) => {
        $crate::logger::log_dual(core::format_args!($($arg)*));
    };
}
