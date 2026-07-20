use std::collections::HashMap;
use crate::ast::{TipoDato, Ubicacion};

/// Información guardada sobre una variable declarada.
#[derive(Debug, Clone, PartialEq)]
pub struct Simbolo {
    pub nombre: String,
    pub tipo_dato: TipoDato,
    pub ubicacion_declaracion: Ubicacion,
    pub es_mutable: bool,
}

/// Información guardada sobre una función declarada.
#[derive(Debug, Clone, PartialEq)]
pub struct SimboloFuncion {
    pub nombre: String,
    pub tipos_parametros: Vec<TipoDato>,
    pub tipo_retorno: TipoDato,
    pub ubicacion_declaracion: Ubicacion,
}

/// Representa un único bloque de código / ámbito de ejecución.
#[derive(Debug, Clone)]
pub struct Scope {
    pub variables: HashMap<String, Simbolo>,
    pub funciones: HashMap<String, SimboloFuncion>,
}

impl Scope {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
            funciones: HashMap::new(),
        }
    }
}

/// La Pila de Ámbitos (Scope Stack) para el análisis semántico.
#[derive(Debug)]
pub struct SymbolTable {
    pila_scopes: Vec<Scope>,
    dentro_de_bucle: usize,
    dentro_de_funcion: bool,
    tipo_retorno_actual: Option<TipoDato>,
}

impl SymbolTable {
    /// Inicializa la tabla de símbolos con el Scope Global (nivel 0).
    pub fn new() -> Self {
        Self {
            pila_scopes: vec![Scope::new()],
            dentro_de_bucle: 0,
            dentro_de_funcion: false,
            tipo_retorno_actual: None,
        }
    }

    // ==========================================
    // MANEJO DE LA PILA DE ÁMBITOS (PUSH / POP)
    // ==========================================

    /// Crea un nuevo ámbito al entrar a un bloque `{`.
    pub fn push_scope(&mut self) {
        self.pila_scopes.push(Scope::new());
    }

    /// Elimina el ámbito actual al salir de un bloque `}`.
    pub fn pop_scope(&mut self) {
        if self.pila_scopes.len() > 1 {
            self.pila_scopes.pop();
        } else {
            eprintln!("Error crítico interno: Intento de eliminar el Scope Global");
        }
    }

    // ==========================================
    // MANEJO Y VALIDACIÓN DE VARIABLES
    // ==========================================

    /// Intenta registrar una variable en el ÁMBITO ACTUAL (tope de la pila).
    /// Si la variable ya fue declarada en este mismo bloque, retorna un Error con el símbolo existente.
    pub fn insertar_variable(&mut self, simbolo: Simbolo) -> Result<(), Simbolo> {
        let scope_actual = self.pila_scopes.last_mut().expect("La pila de scopes nunca debe estar vacía");

        if let Some(existente) = scope_actual.variables.get(&simbolo.nombre) {
            Err(existente.clone()) // Error: Redeclaración en el mismo scope
        } else {
            scope_actual.variables.insert(simbolo.nombre.clone(), simbolo);
            Ok(())
        }
    }

    /// Busca una variable desde el ámbito local (tope) hacia el ámbito global (base).
    /// Permite resolver variables externas y shadowing.
    pub fn buscar_variable(&self, nombre: &str) -> Option<&Simbolo> {
        for scope in self.pila_scopes.iter().rev() {
            if let Some(simbolo) = scope.variables.get(nombre) {
                return Some(simbolo);
            }
        }
        None // Error: Variable no declarada
    }

    // ==========================================
    // MANEJO Y VALIDACIÓN DE FUNCIONES
    // ==========================================

    /// Intenta registrar una función (habitualmente en el scope global o ámbito actual).
    pub fn insertar_funcion(&mut self, funcion: SimboloFuncion) -> Result<(), SimboloFuncion> {
        let scope_actual = self.pila_scopes.last_mut().expect("La pila de scopes nunca debe estar vacía");

        if let Some(existente) = scope_actual.funciones.get(&funcion.nombre) {
            Err(existente.clone()) // Error: Función redeclarada
        } else {
            scope_actual.funciones.insert(funcion.nombre.clone(), funcion);
            Ok(())
        }
    }

    /// Busca una función registrada recorriendo la pila desde el tope hacia la base.
    pub fn buscar_funcion(&self, nombre: &str) -> Option<&SimboloFuncion> {
        for scope in self.pila_scopes.iter().rev() {
            if let Some(funcion) = scope.funciones.get(nombre) {
                return Some(funcion);
            }
        }
        None
    }

    // ==========================================
    // CONTROL DE CONTEXTO (Banderas para validar bloques)
    // ==========================================

    /// Incrementa el contador de bucles al entrar a un `while` o `for`.
    pub fn entrar_bucle(&mut self) {
        self.dentro_de_bucle += 1;
    }

    /// Decrementa el contador de bucles al salir de un `while` o `for`.
    pub fn salir_bucle(&mut self) {
        if self.dentro_de_bucle > 0 {
            self.dentro_de_bucle -= 1;
        }
    }

    /// Permite validar si un `break` o `continue` está dentro de un bucle.
    pub fn esta_en_bucle(&self) -> bool {
        self.dentro_de_bucle > 0
    }

    /// Configura el estado cuando el analizador entra o sale de una función.
    pub fn entrar_funcion(&mut self, tipo_retorno: TipoDato) {
        self.dentro_de_funcion = true;
        self.tipo_retorno_actual = Some(tipo_retorno);
    }

    pub fn salir_funcion(&mut self) {
        self.dentro_de_funcion = false;
        self.tipo_retorno_actual = None;
    }

    /// Permite validar si un `return` está dentro de una función.
    pub fn esta_en_funcion(&self) -> bool {
        self.dentro_de_funcion
    }

    /// Retorna el tipo de dato que debe devolver la función actual (para validar el `return`).
    pub fn tipo_retorno_esperado(&self) -> Option<&TipoDato> {
        self.tipo_retorno_actual.as_ref()
    }
}