// >>> CAMBIO: Se adaptaron los imports para usar las variantes en español definidas en ast.rs
use crate::ast::{Expresion, Instruccion, Programa};
use crate::errors::SemanticError;
use crate::symbol_table::{Simbolo, SymbolTable};
// <<< FIN CAMBIO

pub struct SemanticChecker {
    pub symbol_table: SymbolTable,
    pub errors: Vec<SemanticError>,
}

impl SemanticChecker {
    pub fn new() -> Self {
        Self {
            symbol_table: SymbolTable::new(),
            errors: Vec::new(),
        }
    }

    // >>> CAMBIO: Ahora recibe la referencia al objeto `Programa`
    pub fn check_program(&mut self, programa: &Programa) {
        for inst in &programa.instrucciones {
            self.check_statement(inst);
        }
    }
    // <<< FIN CAMBIO

    // >>> CAMBIO: Reescritura del destructuring para hacer match exacto con el enum `Instruccion` de ast.rs
    pub fn check_statement(&mut self, inst: &Instruccion) {
        match inst {
            Instruccion::DeclaracionVariable {
                nombre,
                tipodato,
                valor_inicial,
                ubicacion,
            } => {
                if let Some(expr) = valor_inicial {
                    self.check_expression(expr);
                }

                let simbolo = Simbolo {
                    nombre: nombre.clone(),
                    tipo_dato: tipodato.clone(),
                    ubicacion_declaracion: ubicacion.clone(),
                    es_mutable: true,
                };

                // Uso del método en español `insertar_variable` de SymbolTable
                if let Err(_) = self.symbol_table.insertar_variable(simbolo) {
                    self.errors.push(SemanticError::RedeclaredVariable {
                        name: nombre.clone(),
                    });
                }
            }

            Instruccion::Asignacion { nombre, valor, .. } => {
                // Uso del método en español `buscar_variable`
                if self.symbol_table.buscar_variable(nombre).is_none() {
                    self.errors.push(SemanticError::UndeclaredVariable {
                        name: nombre.clone(),
                    });
                }
                self.check_expression(valor);
            }

            Instruccion::Bloque { instrucciones, .. } => {
                // Métodos ajustados a `push_scope` y `pop_scope`
                self.symbol_table.push_scope();
                for inner_stmt in instrucciones {
                    self.check_statement(inner_stmt);
                }
                self.symbol_table.pop_scope();
            }

            Instruccion::EstructuraIf {
                condicion,
                cuerpo_then,
                cuerpo_else,
                ..
            } => {
                self.check_expression(condicion);
                self.check_statement(cuerpo_then);
                if let Some(else_stmt) = cuerpo_else {
                    self.check_statement(else_stmt);
                }
            }

            Instruccion::BucleWhile { condicion, cuerpo, .. } => {
                self.symbol_table.entrar_bucle();
                self.check_expression(condicion);
                self.check_statement(cuerpo);
                self.symbol_table.salir_bucle();
            }

            Instruccion::DeclaracionFuncion { .. } => {
                // Reservado para análisis de funciones
            }
        }
    }
    // <<< FIN CAMBIO

    // >>> CAMBIO: Reescritura del destructuring para hacer match exacto con `Expresion` de ast.rs
    pub fn check_expression(&mut self, expr: &Expresion) {
        match expr {
            Expresion::Identificador { nombre, .. } => {
                if self.symbol_table.buscar_variable(nombre).is_none() {
                    self.errors.push(SemanticError::UndeclaredVariable {
                        name: nombre.clone(),
                    });
                }
            }

            Expresion::OperacionBinaria {
                izquierda, derecha, ..
            } => {
                self.check_expression(izquierda);
                self.check_expression(derecha);
            }

            Expresion::LlamadaFuncion { argumentos, .. } => {
                for arg in argumentos {
                    self.check_expression(arg);
                }
            }

            _ => {}
        }
    }
    // <<< FIN CAMBIO
}

// >>> CAMBIO: Función pública puente agregada para resolver la llamada `semantic::analizar(&ast_programa)` del main.rs
pub fn analizar(programa: &Programa) -> Result<(), ()> {
    let mut checker = SemanticChecker::new();
    checker.check_program(programa);

    if checker.errors.is_empty() {
        Ok(())
    } else {
        for error in checker.errors {
            eprintln!("{}", error);
        }
        Err(())
    }
}
// <<< FIN CAMBIO
