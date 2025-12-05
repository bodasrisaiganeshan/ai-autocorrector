use anyhow::{Context, Result};
use std::path::Path;

/// Pre-validation checks before AST parsing
pub fn read_and_validate(path: &Path) -> Result<String> {
    // Read file
    let code = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    // Quick validation checks
    validate_basic_syntax(&code)?;

    Ok(code)
}

/// Performs lightweight syntax checks
pub fn validate_basic_syntax(code: &str) -> Result<()> {
    // Check for unmatched quotes
    let mut in_string = false;
    let mut in_char = false;
    let mut escape_next = false;

    for ch in code.chars() {
        if escape_next {
            escape_next = false;
            continue;
        }

        match ch {
            '\\' => escape_next = true,
            '"' if !in_char => in_string = !in_string,
            '\'' if !in_string => in_char = !in_char,
            _ => {}
        }
    }

    if in_string {
        anyhow::bail!("Unmatched double quote in source code");
    }
    if in_char {
        anyhow::bail!("Unmatched single quote in source code");
    }

    // Check for balanced braces
    check_balanced_braces(code)?;

    Ok(())
}

/// Check if braces, brackets, and parentheses are balanced
fn check_balanced_braces(code: &str) -> Result<()> {
    let mut stack = Vec::new();
    let mut in_string = false;
    let mut in_char = false;
    let mut escape_next = false;

    for ch in code.chars() {
        if escape_next {
            escape_next = false;
            continue;
        }

        if ch == '\\' {
            escape_next = true;
            continue;
        }

        // Skip content inside strings
        if ch == '"' && !in_char {
            in_string = !in_string;
            continue;
        }
        if ch == '\'' && !in_string {
            in_char = !in_char;
            continue;
        }

        if in_string || in_char {
            continue;
        }

        match ch {
            '{' | '[' | '(' => stack.push(ch),
            '}' => {
                if stack.pop() != Some('{') {
                    anyhow::bail!("Unmatched closing brace '}}'");
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    anyhow::bail!("Unmatched closing bracket ']'");
                }
            }
            ')' => {
                if stack.pop() != Some('(') {
                    anyhow::bail!("Unmatched closing parenthesis ')'");
                }
            }
            _ => {}
        }
    }

    if !stack.is_empty() {
        anyhow::bail!("Unclosed braces/brackets/parentheses detected");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_code() {
        let code = r#"
            int main() {
                printf("Hello, World!\n");
                return 0;
            }
        "#;
        assert!(validate_basic_syntax(code).is_ok());
    }

    #[test]
    fn test_unmatched_quote() {
        let code = r#"
            int main() {
                printf("Hello, World!);
                return 0;
            }
        "#;
        assert!(validate_basic_syntax(code).is_err());
    }

    #[test]
    fn test_unmatched_brace() {
        let code = r#"
            int main() {
                printf("Hello, World!\n");
                return 0;
        "#;
        assert!(validate_basic_syntax(code).is_err());
    }
}
