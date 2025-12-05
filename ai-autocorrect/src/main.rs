mod analyzers;
mod ast;
mod cli;
mod config;
mod diagnostic;
mod encoder;
mod fixer;
mod mcp;
mod prevalidation;
mod report;
mod server;
mod tutor;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use colored::*;
use log::{info, LevelFilter};
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logger
    env_logger::Builder::new()
        .filter_level(LevelFilter::Info)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze { 
            file, 
            output, 
            fix, 
            fix_preview, 
            min_confidence,
            interactive,
            category,
            tutor,
            json,
        } => {
            analyze_file(&file, output, fix, fix_preview, min_confidence, interactive, category, tutor, json).await?;
        }
        Commands::Watch { path } => {
            watch_directory(&path).await?;
        }
        Commands::Version => {
            print_version();
        }
        Commands::Server { port } => {
            start_server(port).await?;
        }
        Commands::Tutor { command } => {
            handle_tutor_command(command)?;
        }
    }

    Ok(())
}

async fn analyze_file(
    file: &PathBuf, 
    output: Option<PathBuf>,
    fix: bool,
    fix_preview: bool,
    min_confidence: u8,
    interactive: bool,
    category: Option<String>,
    tutor: bool,
    json: bool,
) -> Result<()> {
    info!("Analyzing file: {}", file.display());

    // Step 1: Pre-validation
    let code = match prevalidation::read_and_validate(file) {
        Ok(code) => {
            if !json {
                println!("{}", "✓ Pre-validation passed".green());
            }
            code
        }
        Err(e) => {
            // Output parse error as a diagnostic in JSON mode
            if json {
                output_parse_error_json(file, &e.to_string())?;
                return Ok(());
            }
            return Err(e);
        }
    };

    // Step 2: Build AST
    let ast_tree = ast::build_ast(&code)?;
    println!("{}", "✓ AST constructed".green());

    // Step 3: Encode delta (for now, encode full tree)
    let delta = encoder::encode_ast_delta(&ast_tree, None)?;
    println!(
        "{} {} bytes",
        "✓ Binary delta encoded:".green(),
        delta.len()
    );

    // Step 4: Query analyzers (MCP + Real tools)
    let diagnostics = query_all_analyzers(&delta, file).await?;
    println!(
        "{} {} issues found",
        "✓ Analysis complete:".green(),
        diagnostics.len()
    );

    // Step 5: Decode diagnostics
    let decoded = diagnostic::decode_diagnostics(&diagnostics, &code)?;
    
    // Step 5.5: Show tutor explanations if enabled
    if tutor && !decoded.is_empty() {
        println!("\n{}", "=== 📚 Educational Explanations ===".bold().cyan());
        show_tutor_explanations(&decoded)?;
    }

    // Step 6: Auto-fix (if requested)
    if fix || fix_preview {
        println!("\n{}", "=== Auto-Fix Analysis ===".bold().cyan());
        
        // Create auto-fixer
        let mut auto_fixer = fixer::AutoFixer::new()
            .with_min_confidence(min_confidence);
        
        if fix_preview {
            auto_fixer = auto_fixer.dry_run();
        }
        
        if interactive {
            auto_fixer = auto_fixer.interactive();
        }
        
        // Filter by category if specified
        if let Some(cat_str) = category {
            let categories = parse_categories(&cat_str)?;
            auto_fixer = auto_fixer.with_categories(categories);
        }
        
        // Generate fixes
        let fixes = auto_fixer.generate_fixes(&decoded, &code);
        
        if fixes.is_empty() {
            println!("{}", "No auto-fixable issues found (confidence ≥90%)".yellow());
        } else {
            // Apply or preview fixes
            let fix_report = auto_fixer.apply_fixes(file, &fixes)?;
            fix_report.print_summary();
            
            if fix && fix_report.fixes_applied > 0 {
                println!("\n{}", "✓ Fixes applied! Re-run analysis to verify.".green().bold());
            }
        }
    }
    
    // Step 7: Generate report
    if json {
        // Output JSON format for VS Code extension
        output_json(&decoded, file)?;
    } else {
        let report = report::generate_report(&decoded, file, &code)?;

        if let Some(output_path) = output {
            report::write_report(&report, &output_path)?;
            println!(
                "{} {}",
                "✓ Report saved to:".green(),
                output_path.display()
            );
        } else {
            println!("\n{}", "=== Analysis Report ===".bold().cyan());
            println!("{}", report);
        }
    }

    Ok(())
}

/// Parse category string to FixCategory enum
fn parse_categories(cat_str: &str) -> Result<Vec<fixer::FixCategory>> {
    let mut categories = Vec::new();
    
    for part in cat_str.split(',') {
        let category = match part.trim().to_lowercase().as_str() {
            "security" => fixer::FixCategory::Security,
            "memory" => fixer::FixCategory::MemorySafety,
            "syntax" => fixer::FixCategory::Syntax,
            "formatting" => fixer::FixCategory::Formatting,
            _ => anyhow::bail!("Unknown category: {}. Valid: security, memory, syntax, formatting", part),
        };
        categories.push(category);
    }
    
    Ok(categories)
}

async fn watch_directory(path: &PathBuf) -> Result<()> {
    println!(
        "{} {}",
        "Watching directory:".cyan(),
        path.display()
    );
    println!("{}", "(Press Ctrl+C to stop)".dimmed());

    // TODO: Implement file watcher
    anyhow::bail!("Watch mode not yet implemented");
}

fn print_version() {
    println!("ai-autocorrect v{}", env!("CARGO_PKG_VERSION"));
    println!("MCP-Powered C Language Error Detection System");
}

async fn start_server(port: u16) -> Result<()> {
    println!("{}", "Starting AI-Autocorrect Dashboard Server...".cyan().bold());
    server::start_server(port).await;
    Ok(())
}

fn show_tutor_explanations(diagnostics: &[diagnostic::DecodedDiagnostic]) -> Result<()> {
    use std::collections::HashSet;
    
    // Get unique rule IDs
    let mut rules_shown = HashSet::new();
    
    for diag in diagnostics {
        if rules_shown.contains(&diag.rule_id) {
            continue;
        }
        
        if let Some(explanation) = tutor::explanations::get_tutor_explanation(&diag.rule_id) {
            let formatted = tutor::format_tutor_explanation(&explanation);
            println!("{}", formatted);
            rules_shown.insert(diag.rule_id.clone());
            
            // Only show first 2 explanations to avoid overwhelming
            if rules_shown.len() >= 2 {
                println!("\n{}", "💡 Tip: Use 'cargo run -- tutor learn RULE-ID' for more explanations".yellow());
                break;
            }
        }
    }
    
    Ok(())
}

fn handle_tutor_command(command: cli::TutorCommands) -> Result<()> {
    use cli::TutorCommands;
    
    match command {
        TutorCommands::Progress => {
            let progress = tutor::progress::UserProgress::load()?;
            progress.display_summary();
        }
        
        TutorCommands::Achievements => {
            let _progress = tutor::progress::UserProgress::load()?;
            let achievements = tutor::achievements::get_all_achievements();
            
            println!("\n{}", "═".repeat(80));
            println!("  {}", "Your Achievements".cyan().bold());
            println!("{}", "═".repeat(80));
            println!();
            
            let mut unlocked_count = 0;
            let total_points: u32 = achievements.iter()
                .filter(|a| a.unlocked)
                .map(|a| a.points)
                .sum();
            
            for achievement in &achievements {
                if achievement.unlocked {
                    unlocked_count += 1;
                    println!("  {} {}  {} ({} pts)",
                        "✅".green(),
                        achievement.icon,
                        achievement.name.green().bold(),
                        achievement.points
                    );
                    println!("     {}", achievement.description);
                } else {
                    println!("  {} {}  {}",
                        "⬜".dimmed(),
                        achievement.icon,
                        achievement.name.dimmed()
                    );
                    println!("     {}", achievement.description.dimmed());
                }
                println!();
            }
            
            println!("{}", "═".repeat(80));
            println!("  Unlocked: {}/{} achievements", unlocked_count, achievements.len());
            println!("  Total Points: {}", total_points);
            println!("{}", "═".repeat(80));
            println!();
        }
        
        TutorCommands::Learn { rule_id } => {
            if let Some(explanation) = tutor::explanations::get_tutor_explanation(&rule_id) {
                let formatted = tutor::format_tutor_explanation(&explanation);
                println!("{}", formatted);
                
                // Record that user learned this rule
                let mut progress = tutor::progress::UserProgress::load()?;
                progress.learn_rule(rule_id.clone());
                progress.add_points(10); // 10 points for learning
                progress.save()?;
                
                println!("{}", "✓ Progress saved! +10 points".green());
            } else {
                println!("{}", format!("No explanation found for rule: {}", rule_id).red());
                println!("\nAvailable rules: STR31-C, EXP34-C, MEM31-C, Rule 9.1");
            }
        }
    }
    
    Ok(())
}

/// Query all available analyzers (mock MCP + real tools)
async fn query_all_analyzers(delta: &[u8], file: &PathBuf) -> Result<Vec<mcp::RawDiagnostic>> {
    use analyzers::Analyzer;
    use std::collections::HashSet;
    
    let mut all_diagnostics = Vec::new();
    let mut mcp_cppcheck_success = false;
    
    // Read source code for real analyzers
    let source_code = std::fs::read_to_string(file)?;
    let file_path = file.to_str().unwrap_or("");
    
    // Try MCP server first (cppcheck via MCP)
    let mcp_server_path = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|parent| parent.join("mcp-server-cppcheck.exe")))
        .and_then(|p| p.to_str().map(String::from));
    
    if let Some(ref server_path) = mcp_server_path {
        match mcp::query_cppcheck_mcp(file_path, Some(server_path)) {
            Ok(mcp_diagnostics) if !mcp_diagnostics.is_empty() => {
                println!("  {} Found {} issues", "✓ MCP Server (cppcheck):".green(), mcp_diagnostics.len());
                mcp_cppcheck_success = true;
                
                // Convert MCP diagnostics to RawDiagnostic
                for diag in mcp_diagnostics {
                    let severity = match diag.severity.as_str() {
                        "critical" => mcp::Severity::Critical,
                        "warning" => mcp::Severity::Warning,
                        _ => mcp::Severity::Info,
                    };
                    
                    all_diagnostics.push(mcp::RawDiagnostic {
                        line: diag.line as u16,
                        column: diag.column as u16,
                        error_code: 0, // We'll use the rule name instead
                        severity,
                        confidence: 95, // MCP server provides high confidence
                        source: format!("mcp-cppcheck:{}", diag.rule),
                        suggestion: if diag.suggestion.is_empty() { None } else { Some(diag.suggestion) },
                    });
                }
            }
            Ok(_) => {
                mcp_cppcheck_success = true; // MCP worked, just no issues
                println!("  {} No issues found", "✓ MCP Server (cppcheck):".green());
            }
            Err(e) => {
                println!("  {} {}", "⚠ MCP Server:".yellow(), e);
            }
        }
    }
    
    // clang-tidy disabled - produces too much noise from header files
    // TODO: Re-enable when we have better filtering
    // let clang_tidy = analyzers::clang_tidy::ClangTidy::new();
    // if clang_tidy.is_available() {
    //     match clang_tidy.analyze(&source_code, file_path).await {
    //         Ok(mut diags) => {
    //             println!("  {} Found {} issues", "✓ clang-tidy:".green(), diags.len());
    //             all_diagnostics.append(&mut diags);
    //         }
    //         Err(e) => {
    //             println!("  {} {}", "⚠ clang-tidy:".yellow(), e);
    //         }
    //     }
    // } else {
    //     println!("  {} Not installed (optional)", "○ clang-tidy:".dimmed());
    // }
    
    // Always run direct cppcheck (deduplication will remove duplicates)
    let cppcheck = analyzers::cppcheck::Cppcheck::new();
    if cppcheck.is_available() {
        match cppcheck.analyze(&source_code, file_path).await {
            Ok(mut diags) => {
                println!("  {} Found {} issues", "✓ cppcheck:".green(), diags.len());
                all_diagnostics.append(&mut diags);
            }
            Err(e) => {
                println!("  {} {}", "⚠ cppcheck:".yellow(), e);
            }
        }
    } else {
        println!("  {} Not installed (optional)", "○ cppcheck:".dimmed());
    }
    
    // No fallback to mock - only real analyzer results should be shown
    // If no issues found, that's a valid result (clean code!)
    
    // Deduplicate: Remove issues with same line and similar message
    let mut seen: HashSet<(u16, String)> = HashSet::new();
    all_diagnostics.retain(|d| {
        let key = (d.line, d.source.clone());
        if seen.contains(&key) {
            false
        } else {
            seen.insert(key);
            true
        }
    });
    
    Ok(all_diagnostics)
}

/// Output results in JSON format for VS Code extension
fn output_json(diagnostics: &[diagnostic::DecodedDiagnostic], file: &PathBuf) -> Result<()> {
    use serde_json::json;
    
    // Map diagnostics to JSON format
    let issues: Vec<_> = diagnostics.iter().map(|d| {
        json!({
            "line": d.line,
            "column": d.column,
            "severity": match &d.severity {
                mcp::Severity::Critical => "critical",
                mcp::Severity::Warning => "warning",
                mcp::Severity::Unsafe => "warning",
                mcp::Severity::Info => "info",
            },
            "rule": d.rule_id,
            "message": d.message,
            "suggestion": d.fix_suggestion.as_ref().unwrap_or(&String::new()),
            "confidence": d.confidence
        })
    }).collect();
    
    // Count by severity
    let critical = diagnostics.iter().filter(|d| matches!(d.severity, mcp::Severity::Critical)).count();
    let warnings = diagnostics.iter().filter(|d| matches!(d.severity, mcp::Severity::Warning | mcp::Severity::Unsafe)).count();
    let info = diagnostics.len() - critical - warnings;
    
    let output = json!({
        "file": file.to_string_lossy(),
        "issues": issues,
        "summary": {
            "total": diagnostics.len(),
            "critical": critical,
            "warnings": warnings,
            "info": info
        }
    });
    
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}

/// Output parse error as a JSON diagnostic for VS Code extension
fn output_parse_error_json(file: &PathBuf, error_msg: &str) -> Result<()> {
    use serde_json::json;
    
    let output = json!({
        "file": file.to_string_lossy(),
        "issues": [{
            "line": 1,
            "column": 1,
            "severity": "critical",
            "rule": "syntax-error",
            "message": error_msg,
            "suggestion": "Fix the syntax error to enable full analysis.",
            "confidence": 100
        }],
        "summary": {
            "total": 1,
            "critical": 1,
            "warnings": 0,
            "info": 0
        }
    });
    
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
