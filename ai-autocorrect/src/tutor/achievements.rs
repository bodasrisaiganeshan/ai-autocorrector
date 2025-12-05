use serde::{Deserialize, Serialize};
use chrono::Local;

/// Achievement definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Achievement {
    pub id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub unlocked: bool,
    pub date_unlocked: Option<String>,
    pub points: u32,
}

/// All available achievements
pub fn get_all_achievements() -> Vec<Achievement> {
    vec![
        Achievement {
            id: "first_analysis".to_string(),
            name: "First Analysis".to_string(),
            description: "Run your first code analysis".to_string(),
            icon: "🔍".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 10,
        },
        Achievement {
            id: "first_fix".to_string(),
            name: "First Steps".to_string(),
            description: "Fix your first issue".to_string(),
            icon: "🎯".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 25,
        },
        Achievement {
            id: "clean_code".to_string(),
            name: "Clean Coder".to_string(),
            description: "Achieve zero issues on a file".to_string(),
            icon: "✨".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 50,
        },
        Achievement {
            id: "security_aware".to_string(),
            name: "Security Conscious".to_string(),
            description: "Fix 5 security-related issues".to_string(),
            icon: "🔒".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 100,
        },
        Achievement {
            id: "fixer_10".to_string(),
            name: "Bug Hunter".to_string(),
            description: "Fix 10 issues".to_string(),
            icon: "🐛".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 100,
        },
        Achievement {
            id: "fixer_50".to_string(),
            name: "Master Fixer".to_string(),
            description: "Fix 50 issues".to_string(),
            icon: "⭐".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 500,
        },
        Achievement {
            id: "streak_3".to_string(),
            name: "On Fire".to_string(),
            description: "Maintain a 3-day clean code streak".to_string(),
            icon: "🔥".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 75,
        },
        Achievement {
            id: "streak_7".to_string(),
            name: "Consistency King".to_string(),
            description: "Maintain a 7-day clean code streak".to_string(),
            icon: "👑".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 200,
        },
        Achievement {
            id: "all_cert".to_string(),
            name: "CERT-C Expert".to_string(),
            description: "Learn all CERT-C rules".to_string(),
            icon: "📜".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 300,
        },
        Achievement {
            id: "perfectionist".to_string(),
            name: "Perfectionist".to_string(),
            description: "Achieve 100% confidence on all fixes".to_string(),
            icon: "💯".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 250,
        },
        Achievement {
            id: "memory_master".to_string(),
            name: "Memory Master".to_string(),
            description: "Fix 10 memory-related issues".to_string(),
            icon: "🧠".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 150,
        },
        Achievement {
            id: "tutor_graduate".to_string(),
            name: "Tutor Graduate".to_string(),
            description: "Complete 10 tutorial modules".to_string(),
            icon: "🎓".to_string(),
            unlocked: false,
            date_unlocked: None,
            points: 200,
        },
    ]
}

/// Check and unlock achievements based on progress
#[allow(dead_code)]
pub fn check_achievements(progress: &crate::tutor::progress::UserProgress) -> Vec<Achievement> {
    let mut achievements = get_all_achievements();
    let mut newly_unlocked = Vec::new();
    
    for achievement in &mut achievements {
        if achievement.unlocked {
            continue;
        }
        
        let should_unlock = match achievement.id.as_str() {
            "first_analysis" => progress.total_analyses > 0,
            "first_fix" => progress.issues_fixed > 0,
            "clean_code" => progress.clean_files > 0,
            "security_aware" => progress.security_issues_fixed >= 5,
            "fixer_10" => progress.issues_fixed >= 10,
            "fixer_50" => progress.issues_fixed >= 50,
            "streak_3" => progress.clean_code_streak >= 3,
            "streak_7" => progress.clean_code_streak >= 7,
            "memory_master" => progress.memory_issues_fixed >= 10,
            "perfectionist" => progress.high_confidence_fixes >= 10,
            _ => false,
        };
        
        if should_unlock {
            achievement.unlocked = true;
            achievement.date_unlocked = Some(Local::now().to_rfc3339());
            newly_unlocked.push(achievement.clone());
        }
    }
    
    newly_unlocked
}

/// Display achievement notification
#[allow(dead_code)]
pub fn display_achievement(achievement: &Achievement) {
    use colored::Colorize;
    
    println!("\n{}", "═".repeat(60));
    println!("{}", "🎉 ACHIEVEMENT UNLOCKED! 🎉".yellow().bold());
    println!("{}", "═".repeat(60));
    println!();
    println!("  {}  {}", achievement.icon, achievement.name.green().bold());
    println!("  {}", achievement.description);
    println!("  {} {}", "+".cyan(), format!("{} points", achievement.points).cyan().bold());
    println!();
    println!("{}", "═".repeat(60));
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_achievements_have_points() {
        let achievements = get_all_achievements();
        assert_eq!(achievements.len(), 12);
        
        for ach in achievements {
            assert!(ach.points > 0);
            assert!(!ach.name.is_empty());
            assert!(!ach.icon.is_empty());
        }
    }
}
