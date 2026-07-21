mod ast;
mod errors;
mod semantic;
mod symbol_table;

use ast::Programa;
use std::fs;
use std::path::Path;

fn main() {
    println!("--- Iniciando Analizador Semántico ---");

    // 1. INPUT: El output del analizador sintáctico en formato JSON
    let ruta_archivo = "src/ast_output.json";

    if !Path::new(ruta_archivo).exists() {
        eprintln!("Error: No se encontró el archivo '{}'.", ruta_archivo);
        eprintln!("Asegúrate de que el proyecto anterior (analizador sintáctico) haya exportado el AST a este archivo JSON.");
        return;
    }

    let contenido_json = match fs::read_to_string(ruta_archivo) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error al leer el archivo JSON: {}", e);
            return;
        }
    };

    // Deserializamos el JSON de vuelta al AST de tipo `Programa`
    let ast_programa: Programa = match serde_json::from_str(&contenido_json) {
        Ok(ast) => {
            println!("✅ Árbol Sintáctico (AST) cargado exitosamente desde '{}'.", ruta_archivo);
            ast
        },
        Err(e) => {
            eprintln!("❌ Error de formato en el JSON del AST: {}", e);
            return;
        }
    };

    // 2. PROCESO: Ejecutamos el analizador semántico
    match semantic::analizar(&ast_programa) {
        Ok(()) => println!("\n✅ Análisis semántico completado con éxito. Sin errores semánticos."),
        Err(()) => println!("\n❌ El análisis semántico falló debido a errores detectados."),
    }
          }
