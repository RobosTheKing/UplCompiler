use crate::ast::{Expr, LiteralValue, Literal, Binary};
use crate::operations::BinOp;
use crate::print_ast::PrintAst;

mod ast;
mod operations;
mod print_ast;

fn main() {
    let expr =
        Expr::Binary(
            Binary {
                left: Box::new(
                    Expr::Literal(
                        Literal {
                            value: LiteralValue::Number(10.0)
                        }
                    )
                ),
                op: BinOp::Add,
                right: Box::new(
                    Expr::Literal(
                        Literal {
                            value: LiteralValue::Number(20.0)
                        }
                    )
                ),
            }
        );

    PrintAst::print(&expr);
}