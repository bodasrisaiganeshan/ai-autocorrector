use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};
use chrono::Local;

/// Create a backup of a file with timestamp
pub fn create_backup(file_path: &Path) -> Result<PathBuf> {
    // Generate backup filename with timestamp
    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let backup_name = format!(
        "{}.backup.{}",
        file_path.file_name().unwrap().to_str().unwrap(),
        timestamp
    );
    
    let backup_path = file_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(backup_name);
    
    // Copy the file
    fs::copy(file_path, &backup_path)?;
    
    Ok(backup_path)
}

/// Restore from backup
#[allow(dead_code)]
pub fn restore_backup(backup_path: &Path, original_path: &Path) -> Result<()> {
    fs::copy(backup_path, original_path)?;
    Ok(())
}

/// Delete backup file
#[allow(dead_code)]
pub fn delete_backup(backup_path: &Path) -> Result<()> {
    fs::remove_file(backup_path)?;
    Ok(())
}

/// List all backup files for a given file
#[allow(dead_code)]
pub fn list_backups(file_path: &Path) -> Result<Vec<PathBuf>> {
    let parent = file_path.parent().unwrap_or_else(|| Path::new("."));
    let filename = file_path.file_name().unwrap().to_str().unwrap();
    
    let mut backups = Vec::new();
    
    for entry in fs::read_dir(parent)? {
        let entry = entry?;
        let path = entry.path();
        
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with(&format!("{}.backup", filename)) {
                backups.push(path);
            }
        }
    }
    
    // Sort by modification time (newest first)
    backups.sort_by(|a, b| {
        let a_time = fs::metadata(a).and_then(|m| m.modified()).ok();
        let b_time = fs::metadata(b).and_then(|m| m.modified()).ok();
        b_time.cmp(&a_time)
    });
    
    Ok(backups)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_create_backup() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        write!(temp_file, "original content")?;
        
        let backup_path = create_backup(temp_file.path())?;
        
        assert!(backup_path.exists());
        assert!(backup_path.to_str().unwrap().contains(".backup"));
        
        // Cleanup
        fs::remove_file(backup_path)?;
        
        Ok(())
    }
    
    #[test]
    fn test_restore_backup() -> Result<()> {
        let mut temp_file = NamedTempFile::new()?;
        write!(temp_file, "original")?;
        
        let backup_path = create_backup(temp_file.path())?;
        
        // Modify original
        fs::write(temp_file.path(), "modified")?;
        
        // Restore
        restore_backup(&backup_path, temp_file.path())?;
        
        let content = fs::read_to_string(temp_file.path())?;
        assert_eq!(content, "original");
        
        // Cleanup
        fs::remove_file(backup_path)?;
        
        Ok(())
    }
}
