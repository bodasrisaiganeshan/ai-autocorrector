// Educational features and tutor mode
pub mod explanations;
pub mod achievements;
pub mod progress;

use serde::{Deserialize, Serialize};

/// Tutor mode configuration
#[derive(Debug, Clone)]
pub struct TutorMode {
    pub enabled: bool,
    pub show_examples: bool,
    pub show_standards: bool,
    pub interactive: bool,
}

impl TutorMode {
    pub fn new() -> Self {
        Self {
            enabled: false,
            show_examples: true,
            show_standards: true,
            interactive: false,
        }
    }
    
    pub fn enabled() -> Self {
        Self {
            enabled: true,
            show_examples: true,
            show_standards: true,
            interactive: false,
        }
    }
}

impl Default for TutorMode {
    fn default() -> Self {
        Self::new()
    }
}

/// Extended explanation for educational purposes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TutorExplanation {
    pub rule_id: String,
    pub title: String,
    pub simple_explanation: String,
    pub detailed_explanation: String,
    pub why_it_matters: String,
    pub security_impact: String,
    pub standard_reference: String,
    pub good_example: String,
    pub bad_example: String,
    pub common_mistakes: Vec<String>,
    pub related_rules: Vec<String>,
    pub learn_more_url: String,
}

/// Format tutor explanation for display
pub fn format_tutor_explanation(explanation: &TutorExplanation) -> String {
    use colored::Colorize;
    
    let mut output = String::new();
    
    output.push_str(&format!("\n{}\n", "═".repeat(80)));
    output.push_str(&format!("  {}: {}\n", "Educational Explanation".cyan().bold(), explanation.title.bold()));
    output.push_str(&format!("{}\n\n", "═".repeat(80)));
    
    // Simple explanation
    output.push_str(&format!("{}\n", "💡 Simple Explanation:".green().bold()));
    output.push_str(&format!("   {}\n\n", explanation.simple_explanation));
    
    // Why it matters
    output.push_str(&format!("{}\n", "⚠️  Why This Matters:".yellow().bold()));
    output.push_str(&format!("   {}\n\n", explanation.why_it_matters));
    
    // Security impact
    if !explanation.security_impact.is_empty() {
        output.push_str(&format!("{}\n", "🔒 Security Impact:".red().bold()));
        output.push_str(&format!("   {}\n\n", explanation.security_impact));
    }
    
    // Good example
    output.push_str(&format!("{}\n", "✅ Good Practice:".green().bold()));
    output.push_str(&format!("```c\n{}\n```\n\n", explanation.good_example));
    
    // Bad example
    output.push_str(&format!("{}\n", "❌ Avoid This:".red().bold()));
    output.push_str(&format!("```c\n{}\n```\n\n", explanation.bad_example));
    
    // Common mistakes
    if !explanation.common_mistakes.is_empty() {
        output.push_str(&format!("{}\n", "🚫 Common Mistakes:".yellow().bold()));
        for (i, mistake) in explanation.common_mistakes.iter().enumerate() {
            output.push_str(&format!("   {}. {}\n", i + 1, mistake));
        }
        output.push_str("\n");
    }
    
    // Standards
    output.push_str(&format!("{}\n", "📚 Standards Reference:".blue().bold()));
    output.push_str(&format!("   {}\n", explanation.standard_reference));
    
    // Related rules
    if !explanation.related_rules.is_empty() {
        output.push_str(&format!("\n{}\n", "🔗 Related Rules:".blue().bold()));
        for rule in &explanation.related_rules {
            output.push_str(&format!("   • {}\n", rule));
        }
    }
    
    // Learn more
    output.push_str(&format!("\n{}\n", "🌐 Learn More:".cyan().bold()));
    output.push_str(&format!("   {}\n", explanation.learn_more_url));
    
    output.push_str(&format!("\n{}\n", "═".repeat(80)));
    
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tutor_mode_creation() {
        let tutor = TutorMode::new();
        assert_eq!(tutor.enabled, false);
        
        let tutor_enabled = TutorMode::enabled();
        assert_eq!(tutor_enabled.enabled, true);
    }
}
