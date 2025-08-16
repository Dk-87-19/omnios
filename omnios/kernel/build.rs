use std::env;
use std::path::PathBuf;

fn main() {
    // Configuração do bootloader
    let kernel = PathBuf::from(env::var("CARGO_BIN_FILE_KERNEL_omnios_kernel").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    
    // Cria o diretório de saída se não existir
    let output_dir = PathBuf::from("target/omnios");
    std::fs::create_dir_all(&output_dir).unwrap();
    
    // Gera a imagem bootável
    let bootloader = bootloader::BootloaderBuilder::new()
        .kernel_path(&kernel)
        .kernel_command_line("console=ttyS0")
        .build(&output_dir)
        .unwrap();
    
    // Copia a imagem para o local final
    let final_image = output_dir.join("OmniOS.img");
    std::fs::copy(bootloader, &final_image).unwrap();
    
    // Imprime o caminho da imagem gerada
    println!("cargo:warning=Imagem bootável gerada: {}", final_image.display());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/");
}
