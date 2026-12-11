use crate::ast::{_Accept, AstVisitor, Binary, Expr, Grouping, Literal, LiteralValue, Unary, Let, Ident};

pub struct PrintAst;

impl PrintAst {
    pub fn print(expr: &Expr) -> bool {
        let mut visitor = PrintAst {};

        println!("RootNode");
        expr.accept(&mut visitor, WalkerData::new(true, "".to_string()))
    }
}

struct WalkerData {
    is_last: bool,
    indent: String,
}

impl WalkerData {
    fn new(is_last: bool, indent: String) -> Self {
        WalkerData {
            is_last,
            indent
        }
    }
}

impl AstVisitor<bool, WalkerData> for PrintAst {
    fn visit_error(&mut self, visitor: (), data: WalkerData) -> bool {
        let prefix = get_prefix(data.is_last);

        println!("{}{}{}", data.indent, prefix, "ERROR");
        
        true
    }

    fn visit_binary(&mut self, visitor: &Binary, data: WalkerData) -> bool {
        let prefix = get_prefix(data.is_last);

        println!("{}{}{}", data.indent, prefix, format!("Binary op = {}", visitor.op));
        let new_indent = get_new_indent(data.indent, data.is_last);

        visitor.left.accept(self, WalkerData::new(false, new_indent.clone()));
        visitor.right.accept(self, WalkerData::new(true, new_indent));
        true
    }

    fn visit_grouping(&mut self, visitor: &Grouping, data: WalkerData) -> bool {
        let prefix = get_prefix(data.is_last);

        println!("{}{}{}", data.indent, prefix, "Grouping".to_string());
        let new_indent = get_new_indent(data.indent, data.is_last);

        visitor.expression.accept(self, WalkerData::new(true, new_indent))
    }

    fn visit_literal(&mut self, visitor: &Literal, data: WalkerData) -> bool {
        let prefix = get_prefix(data.is_last);

        println!("{}{}{}", data.indent, prefix, "Literal".to_string());
        let new_indent = get_new_indent(data.indent, data.is_last);

        print_literal(visitor, new_indent);
        true
    }

    fn visit_ident(&mut self, visitor: &Ident, data: WalkerData) -> bool {
        let prefix = get_prefix(data.is_last);

        println!("{}{}{}", data.indent, prefix, "Literal".to_string());
        let new_indent = get_new_indent(data.indent, data.is_last);
        println!("{}{}", new_indent, visitor.name);
        
        true
    }

    fn visit_unary(&mut self, visitor: &Unary, data: WalkerData) -> bool {
        let prefix = get_prefix(data.is_last);

        println!("{}{}{}", data.indent, prefix, format!("Unary op = {}", visitor.op));
        let new_indent = get_new_indent(data.indent, data.is_last);

        visitor.right.accept(self, WalkerData::new(true, new_indent))
    }

    fn visit_let(&mut self, visitor: &Let, data: WalkerData) -> bool {
        let prefix = get_prefix(data.is_last);

        println!("{}{}{}", data.indent, prefix, format!("Let name = {}", visitor.name));
        let new_indent = get_new_indent(data.indent, data.is_last);
        
        visitor.val.accept(self, WalkerData::new(true, new_indent))
    }
}

fn print_literal(literal: &Literal, indent: String) {
    match &literal.value {
        LiteralValue::String(str) => {
            print!("{}", indent);
            print!("{}", get_prefix(true));
            println!("{}", str);
        }
        LiteralValue::Number(num) => {
            print!("{}", indent);
            print!("{}", get_prefix(true));
            println!("{}", num);
        }
        LiteralValue::Nil => {
            print!("{}", indent);
            print!("{}", get_prefix(true));
            println!("Nil");
        }
    }
}

fn get_prefix(is_last: bool) -> &'static str {
    if is_last { "└─ " } else { "├─ " }
}

fn get_new_indent(indent: String, is_last: bool) -> String {
    format!("{}{}", indent, if is_last { "   " } else { "│  " })
}