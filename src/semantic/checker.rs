use crate::ast::{Expr, Statement};
use crate::semantic::errors::SemanticError;
use crate::semantic::symbol_table::{Symbol, SymbolTable};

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

    pub fn check_program(&mut self, statements: &[Statement]) {
        for stmt in statements {
            self.check_statement(stmt);
        }
    }

    pub fn check_statement(&mut self, stmt: &Statement) {
        match stmt {
            Statement::VarDecl { name, data_type, value } => {
                if let Some(expr) = value {
                    self.check_expression(expr);
                }

                let symbol = Symbol {
                    name: name.clone(),
                    data_type: data_type.clone(),
                };

                if let Err(_) = self.symbol_table.insert(name.clone(), symbol) {
                    self.errors.push(SemanticError::RedeclaredVariable {
                        name: name.clone(),
                    });
                }
            }

            Statement::Block(inner_statements) => {
                self.symbol_table.enter_scope();
                for inner_stmt in inner_statements {
                    self.check_statement(inner_stmt);
                }
                self.symbol_table.exit_scope();
            }

            Statement::Expression(expr) => {
                self.check_expression(expr);
            }

            Statement::Assignment { name, value } => {
                if self.symbol_table.lookup(name).is_none() {
                    self.errors.push(SemanticError::UndeclaredVariable {
                        name: name.clone(),
                    });
                }
                self.check_expression(value);
            }
        }
    }

    pub fn check_expression(&mut self, expr: &Expr) {
        match expr {
            Expr::Variable(name) => {
                if self.symbol_table.lookup(name).is_none() {
                    self.errors.push(SemanticError::UndeclaredVariable {
                        name: name.clone(),
                    });
                }
            }

            Expr::BinaryOp { left, right, .. } => {
                self.check_expression(left);
                self.check_expression(right);
            }

            _ => {}
        }
    }
}