// >>> CAMBIO: Importación de traits de serde para deserializar el JSON del AST
use serde::{Deserialize, Serialize};
// <<< FIN CAMBIO

// >>> CAMBIO: Se agrega Serialize y Deserialize a todas las estructuras y enums
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ubicacion {
    pub linea: usize,
    pub columna: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TipoDato {
    Entero,
    Flotante,
    Texto,
    Booleano,
    Void,
    Desconocido,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OperadorBinario {
    Suma,
    Resta,
    Multiplicacion,
    Division,
    Modulo,
    Igualdad,
    MayorQue,
    MenorQue,
    YLogico,
    OLogico,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expresion {
    // >>> CAMBIO: Corregido el tipo flotante de i64 a f64
    LiteralEntero(i64, Ubicacion),
    LiteralFlotante(f64, Ubicacion),
    LiteralTexto(String, Ubicacion),
    LiteralBooleano(bool, Ubicacion),
    // <<< FIN CAMBIO

    Identificador {
        nombre: String,
        ubicacion: Ubicacion,
    },

    OperacionBinaria {
        izquierda: Box<Expresion>,
        operador: OperadorBinario,
        derecha: Box<Expresion>,
        ubicacion: Ubicacion,
    },

    LlamadaFuncion {
        nombre: String,
        argumentos: Vec<Expresion>,
        ubicacion: Ubicacion,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Instruccion {
    DeclaracionVariable {
        nombre: String,
        tipodato: TipoDato,
        valor_inicial: Option<Expresion>,
        ubicacion: Ubicacion,
    },

    Asignacion {
        nombre: String,
        valor: Expresion,
        ubicacion: Ubicacion,
    },

    Bloque {
        instrucciones: Vec<Instruccion>,
        ubicacion: Ubicacion,
    },

    EstructuraIf {
        condicion: Expresion,
        cuerpo_then: Box<Instruccion>,
        cuerpo_else: Option<Box<Instruccion>>,
        ubicacion: Ubicacion,
    },

    BucleWhile {
        condicion: Expresion,
        cuerpo: Box<Instruccion>,
        ubicacion: Ubicacion,
    },

    DeclaracionFuncion {
        nombre: String,
        parametros: Vec<(String, TipoDato)>,
        tipo_retorno: TipoDato,
        ubicacion: Ubicacion,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Programa {
    pub instrucciones: Vec<Instruccion>,
}
// <<< FIN CAMBIO DE DERIVES EN AST

impl Expresion {
    pub fn ubicacion(&self) -> Ubicacion {
        match self {
            // >>> CAMBIO: Corregido Typo "EXpresion" por "Expresion"
            Expresion::LiteralEntero(_, u) => u.clone(),
            Expresion::LiteralFlotante(_, u) => u.clone(),
            Expresion::LiteralTexto(_, u) => u.clone(),
            Expresion::LiteralBooleano(_, u) => u.clone(),
            Expresion::Identificador { ubicacion, .. } => ubicacion.clone(),
            Expresion::OperacionBinaria { ubicacion, .. } => ubicacion.clone(),
            Expresion::LlamadaFuncion { ubicacion, .. } => ubicacion.clone(),
            // <<< FIN CAMBIO
        }
    }
    }
