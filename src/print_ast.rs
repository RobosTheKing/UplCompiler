use crate::ast::{Accept, Assign, AstVisitor, Binary, Block, Expr, ExprStmt, Grouping, Ident, If, Literal, LiteralValue, Stmt, Unary, VisitorData};
use logos::Span;

pub struct PrintAst;

impl PrintAst {
    pub fn print_expr(expr: &Expr) {
        let mut visitor = PrintAst {};

        println!("RootNode");
        expr.accept(&mut visitor, PrintData::new(true, "".to_string()))
    }

    pub fn print_stmt(stmt: &Stmt) {
        let mut visitor = PrintAst {};

        println!("RootNode");
        stmt.accept(&mut visitor, PrintData::new(true, "".to_string()))
    }
}

struct PrintData {
    is_last: bool,
    indent: String,
    span: Option<Span>,
}

impl PrintData {
    fn new(is_last: bool, indent: String) -> Self {
        PrintData {
            is_last,
            indent,
            span: None
        }
    }
}

impl VisitorData for PrintData {
    fn set_span(&mut self, span: Span) {
        self.span = Some(span);
    }
}

impl AstVisitor<(), PrintData> for PrintAst {
    fn visit_error(&mut self, _visitor: (), data: PrintData) {
        let prefix = get_prefix(data.is_last);

        println!("{}{}{}", data.indent, prefix, "ERROR");
    }

    fn visit_binary(&mut self, visitor: &Binary, data: PrintData) {
        let prefix = get_prefix(data.is_last);

        print!("{}{}Binary op = {}", data.indent, prefix, visitor.op);
        print_span(data.span);
        let new_indent = get_new_indent(data.indent, data.is_last);

        visitor.left.accept(self, PrintData::new(false, new_indent.clone()));
        visitor.right.accept(self, PrintData::new(true, new_indent));
    }

    fn visit_grouping(&mut self, visitor: &Grouping, data: PrintData) {
        let prefix = get_prefix(data.is_last);

        print!("{}{}Grouping", data.indent, prefix);
        print_span(data.span);
        let new_indent = get_new_indent(data.indent, data.is_last);

        visitor.expression.accept(self, PrintData::new(true, new_indent));
    }

    fn visit_literal(&mut self, visitor: &Literal, data: PrintData) {
        let prefix = get_prefix(data.is_last);

        print!("{}{}Literal({})", data.indent, prefix, get_literal_rep(visitor));
        print_span(data.span);
    }

    fn visit_ident(&mut self, visitor: &Ident, data: PrintData) {
        let prefix = get_prefix(data.is_last);

        print!("{}{}Ident({})", data.indent, prefix, visitor.name);
        print_span(data.span);
    }

    fn visit_unary(&mut self, visitor: &Unary, data: PrintData) {
        let prefix = get_prefix(data.is_last);

        print!("{}{}Unary op = {}", data.indent, prefix, visitor.op);
        print_span(data.span);
        let new_indent = get_new_indent(data.indent, data.is_last);

        visitor.right.accept(self, PrintData::new(true, new_indent));
    }

    fn visit_expr_stmt(&mut self, visitor: &ExprStmt, data: PrintData) {
        let prefix = get_prefix(data.is_last);

        print!("{}{}Expression Statement", data.indent, prefix);
        print_span(data.span);
        let new_indent = get_new_indent(data.indent, data.is_last);

        visitor.expr.accept(self, PrintData::new(true, new_indent));
    }

    fn visit_block(&mut self, visitor: &Block, data: PrintData) {
        let prefix = get_prefix(data.is_last);

        print!("{}{}Block", data.indent, prefix);
        print_span(data.span);
        let new_indent = get_new_indent(data.indent, data.is_last);

        for stmt in visitor.stmts.iter() {
            stmt.accept(self, PrintData::new(false, new_indent.clone()));
        }

        let tail_indent = format!("{}{}", new_indent, get_prefix(true));

        println!("{}Tail", tail_indent.clone());

        let tail_expr_indent = get_new_indent(new_indent, true);
        match visitor.tail {
            Some(ref tail) => {
                tail.accept(self, PrintData::new(true, tail_expr_indent));
            }
            None => {
                println!("{}{}None", tail_expr_indent, get_prefix(true));
            }
        }
    }

    fn visit_assign(&mut self, visitor: &Assign, data: PrintData) {
        let prefix = get_prefix(data.is_last);

        print!("{}{}Assign op = {}", data.indent, prefix, visitor.op);
        print_span(data.span);
        let new_indent = get_new_indent(data.indent, data.is_last);

        visitor.target.accept(self, PrintData::new(false, new_indent.clone()));
        visitor.val.accept(self, PrintData::new(true, new_indent));
    }

    fn visit_if(&mut self, visitor: &If, data: PrintData) -> () {
        todo!("visit_if")
    }
}

fn get_literal_rep<'a>(literal: &Literal) -> String {
    match &literal.value {
        LiteralValue::String(str) => str.to_string(),
        LiteralValue::Number(num) => num.to_string(),
        LiteralValue::Bool(b) => b.to_string()
    }
}

fn print_span(span: Option<Span>) {
    if let Some(span) = span {
        println!("  span = {}..{}", span.start, span.end)
    } else {
        println!("  no span")
    }
}

fn get_prefix(is_last: bool) -> &'static str {
    if is_last { "└─ " } else { "├─ " }
}

fn get_new_indent(indent: String, is_last: bool) -> String {
    format!("{}{}", indent, if is_last { "   " } else { "│  " })
}