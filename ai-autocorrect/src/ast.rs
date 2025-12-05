use anyhow::Result;
use tree_sitter::{Parser, Tree};

/// Build AST from C source code
pub fn build_ast(code: &str) -> Result<Tree> {
    let mut parser = Parser::new();
    parser
        .set_language(tree_sitter_c::language())
        .expect("Error loading C grammar");

    let tree = parser
        .parse(code, None)
        .ok_or_else(|| anyhow::anyhow!("Failed to parse C code"))?;

    Ok(tree)
}

/// Build incremental AST (updates existing tree with changes)
#[allow(dead_code)]
pub fn build_incremental_ast(
    code: &str,
    old_tree: Option<&Tree>,
) -> Result<Tree> {
    let mut parser = Parser::new();
    parser
        .set_language(tree_sitter_c::language())
        .expect("Error loading C grammar");

    let tree = parser
        .parse(code, old_tree)
        .ok_or_else(|| anyhow::anyhow!("Failed to parse C code incrementally"))?;

    Ok(tree)
}

/// Extract key AST information for diagnostic purposes
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AstInfo {
    pub functions: Vec<FunctionInfo>,
    pub variables: Vec<VariableInfo>,
    pub has_errors: bool,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct FunctionInfo {
    pub name: String,
    pub start_line: usize,
    pub end_line: usize,
    pub return_type: String,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct VariableInfo {
    pub name: String,
    pub var_type: String,
    pub line: usize,
    pub is_pointer: bool,
}

/// Extract structured information from AST
#[allow(dead_code)]
pub fn extract_ast_info(tree: &Tree, source: &str) -> AstInfo {
    let root = tree.root_node();
    let mut info = AstInfo {
        functions: Vec::new(),
        variables: Vec::new(),
        has_errors: root.has_error(),
    };

    // Walk the tree to find function and variable declarations
    let mut cursor = root.walk();
    
    for child in root.children(&mut cursor) {
        match child.kind() {
            "function_definition" => {
                if let Some(func_info) = extract_function_info(&child, source) {
                    info.functions.push(func_info);
                }
            }
            "declaration" => {
                if let Some(var_info) = extract_variable_info(&child, source) {
                    info.variables.push(var_info);
                }
            }
            _ => {}
        }
    }

    info
}

fn extract_function_info(node: &tree_sitter::Node, source: &str) -> Option<FunctionInfo> {
    let mut cursor = node.walk();
    let mut name = String::new();
    let mut return_type = String::new();

    for child in node.children(&mut cursor) {
        match child.kind() {
            "function_declarator" => {
                if let Some(declarator_child) = child.child_by_field_name("declarator") {
                    name = declarator_child.utf8_text(source.as_bytes()).ok()?.to_string();
                }
            }
            "primitive_type" | "type_identifier" => {
                return_type = child.utf8_text(source.as_bytes()).ok()?.to_string();
            }
            _ => {}
        }
    }

    if !name.is_empty() {
        Some(FunctionInfo {
            name,
            start_line: node.start_position().row + 1,
            end_line: node.end_position().row + 1,
            return_type,
        })
    } else {
        None
    }
}

fn extract_variable_info(node: &tree_sitter::Node, source: &str) -> Option<VariableInfo> {
    let mut cursor = node.walk();
    let mut name = String::new();
    let mut var_type = String::new();
    let mut is_pointer = false;

    for child in node.children(&mut cursor) {
        match child.kind() {
            "primitive_type" | "type_identifier" => {
                var_type = child.utf8_text(source.as_bytes()).ok()?.to_string();
            }
            "pointer_declarator" => {
                is_pointer = true;
                if let Some(declarator) = child.child_by_field_name("declarator") {
                    name = declarator.utf8_text(source.as_bytes()).ok()?.to_string();
                }
            }
            "init_declarator" => {
                if let Some(declarator) = child.child_by_field_name("declarator") {
                    name = declarator.utf8_text(source.as_bytes()).ok()?.to_string();
                }
            }
            _ => {}
        }
    }

    if !name.is_empty() {
        Some(VariableInfo {
            name,
            var_type,
            line: node.start_position().row + 1,
            is_pointer,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_function() {
        let code = r#"
            int main() {
                return 0;
            }
        "#;
        let tree = build_ast(code).unwrap();
        assert!(!tree.root_node().has_error());
    }

    #[test]
    fn test_extract_function_info() {
        let code = r#"
            int add(int a, int b) {
                return a + b;
            }
        "#;
        let tree = build_ast(code).unwrap();
        let info = extract_ast_info(&tree, code);
        
        assert_eq!(info.functions.len(), 1);
        assert_eq!(info.functions[0].name, "add");
        assert_eq!(info.functions[0].return_type, "int");
    }
}
