#[derive(Debug, Clone, PartialEq)]
pub struct Ubicacion {
    pub linea: usize;
    pub columna: usize;
}

#[derive(Debug, Clone, PartialEq)]
pub enum TipoDato {
    Entero,
    Flotante,
    Texto,
    Booleano,
    Void,
    Desconocido,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OperadorBinario {
    Suma, Resta, Multiplicacion, Division, Modulo, Igualdad, MayorQue, MenorQue, YLogico, OLogico,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expresion {
    LiteralEntero(i64, Ubicacion),
    LiteralFlotante(i64, Ubicacion),
    LiteralTexto(String, Ubicacion),
    LiteralBooleano(Bool, Ubicacion),

    Identificador {
        nombre: String,
        ubicacion: Ubicacion;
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

#[derive(Debug, Clone, PartialEq)]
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

#[derive(Debug, Clone, PartialEq)]
pub struct Programa {
    pub instrucciones: Vec<Instruccion>,
}

impl Expresion {
    pub fn ubicacion(&self) -> Ubicacion {
        match self {
            EXpresion::LiteralEntero(_, u) => u.clone(),
            EXpresion::LiteralFlotante(_, u) => u.clone(),
            EXpresion::LiteralTexto(_, u) => u.clone(),
            EXpresion::LiteralBooleano(_, u) => u.clone(),
            Expresion::Identificador {ubicacion, .. } => ubicacion.clone(),
            Expresion::OperacionBinaria {ubicacion, .. } => ubicacion.clone(),
            Expresion::LlamadaFuncion {ubicacion, .. } => ubicacion.clone(),
        }
    }
}