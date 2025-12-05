use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use anyhow::Result;
use chrono::Local;

/// User progress tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProgress {
    pub total_analyses: u32,
    pub issues_fixed: u32,
    pub security_issues_fixed: u32,
    pub memory_issues_fixed: u32,
    pub high_confidence_fixes: u32,
    pub clean_files: u32,
    pub clean_code_streak: u32,
    pub last_analysis_date: Option<String>,
    pub rules_learned: HashSet<String>,
    pub total_points: u32,
    pub level: u32,
}

impl Default for UserProgress {
    fn default() -> Self {
        Self {
            total_analyses: 0,
            issues_fixed: 0,
            security_issues_fixed: 0,
            memory_issues_fixed: 0,
            high_confidence_fixes: 0,
            clean_files: 0,
            clean_code_streak: 0,
            last_analysis_date: None,
            rules_learned: HashSet::new(),
            total_points: 0,
            level: 1,
        }
    }
}

impl UserProgress {
    /// Get progress file path
    fn get_progress_file() -> PathBuf {
        let mut path = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push(".ai-autocorrect");
        path.push("progress.json");
        path
    }
    
    /// Load progress from file
    pub fn load() -> Result<Self> {
        let path = Self::get_progress_file();
        
        if !path.exists() {
            return Ok(Self::default());
        }
        
        let content = fs::read_to_string(&path)?;
        let progress: UserProgress = serde_json::from_str(&content)?;
        Ok(progress)
    }
    
    /// Save progress to file
    pub fn save(&self) -> Result<()> {
        let path = Self::get_progress_file();
        
        // Create directory if it doesn't exist
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&path, content)?;
        Ok(())
    }
    
    /// Record a new analysis
    #[allow(dead_code)]
    pub fn record_analysis(&mut self) {
        self.total_analyses += 1;
        self.last_analysis_date = Some(Local::now().to_rfc3339());
    }
    
    /// Record fixed issues
    #[allow(dead_code)]
    pub fn record_fixes(&mut self, count: u32, is_security: bool, is_memory: bool, confidence: u8) {
        self.issues_fixed += count;
        
        if is_security {
            self.security_issues_fixed += count;
        }
        
        if is_memory {
            self.memory_issues_fixed += count;
        }
        
        if confidence >= 90 {
            self.high_confidence_fixes += count;
        }
    }
    
    /// Record clean file
    #[allow(dead_code)]
    pub fn record_clean_file(&mut self) {
        self.clean_files += 1;
        self.clean_code_streak += 1;
    }
    
    /// Reset streak (when issues are found)
    #[allow(dead_code)]
    pub fn reset_streak(&mut self) {
        self.clean_code_streak = 0;
    }
    
    /// Add learned rule
    pub fn learn_rule(&mut self, rule_id: String) {
        self.rules_learned.insert(rule_id);
    }
    
    /// Add points
    pub fn add_points(&mut self, points: u32) {
        self.total_points += points;
        self.update_level();
    }
    
    /// Update level based on points
    fn update_level(&mut self) {
        // Level up every 500 points
        self.level = (self.total_points / 500) + 1;
    }
    
    /// Display progress summary
    pub fn display_summary(&self) {
        use colored::Colorize;
        
        println!("\n{}", "═".repeat(80));
        println!("  {}", "Your Progress".cyan().bold());
        println!("{}", "═".repeat(80));
        println!();
        
        println!("  {} Level {} ({}pts)", "🏆".to_string(), self.level.to_string().yellow().bold(), self.total_points);
        println!();
        
        println!("  {}", "Statistics:".green().bold());
        println!("    • Analyses run: {}", self.total_analyses);
        println!("    • Issues fixed: {}", self.issues_fixed);
        println!("    • Security issues fixed: {}", self.security_issues_fixed);
        println!("    • Clean files: {}", self.clean_files);
        println!("    • Current streak: {} days", self.clean_code_streak);
        println!("    • Rules learned: {}", self.rules_learned.len());
        println!();
        
        // Progress to next level
        let points_to_next = 500 - (self.total_points % 500);
        println!("  {} {} points to Level {}", 
            "Next Level:".blue().bold(), 
            points_to_next, 
            self.level + 1
        );
        
        let progress_bar = self.progress_bar(self.total_points % 500, 500, 30);
        println!("    {}", progress_bar);
        
        println!();
        println!("{}", "═".repeat(80));
        println!();
    }
    
    /// Generate progress bar
    fn progress_bar(&self, current: u32, total: u32, width: usize) -> String {
        let filled = (current as f32 / total as f32 * width as f32) as usize;
        let empty = width - filled;
        
        format!("[{}{}] {}/{}",
            "█".repeat(filled),
            "░".repeat(empty),
            current,
            total
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progress_default() {
        let progress = UserProgress::default();
        assert_eq!(progress.total_analyses, 0);
        assert_eq!(progress.level, 1);
    }
    
    #[test]
    fn test_level_calculation() {
        let mut progress = UserProgress::default();
        progress.add_points(500);
        assert_eq!(progress.level, 2);
        
        progress.add_points(500);
        assert_eq!(progress.level, 3);
    }
    
    #[test]
    fn test_record_fixes() {
        let mut progress = UserProgress::default();
        progress.record_fixes(5, true, false, 95);
        
        assert_eq!(progress.issues_fixed, 5);
        assert_eq!(progress.security_issues_fixed, 5);
        assert_eq!(progress.high_confidence_fixes, 5);
    }
}
