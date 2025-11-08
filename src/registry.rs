use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct CommandRegistry {
    commands: Vec<String>,
}

impl CommandRegistry {
    pub fn load() -> Self {
        let mut names = BTreeSet::from(["exit".to_string(), "quit".to_string()]);

        if let Some(paths) = env::var_os("PATH") {
            let path_iter = env::split_paths(&paths);
            collect_commands(path_iter, &mut names);
        }

        Self {
            commands: names.into_iter().collect(),
        }
    }

    pub fn completions(&self) -> Vec<String> {
        self.commands.clone()
    }

    #[allow(dead_code)]
    pub fn refresh(&mut self) {
        *self = Self::load();
    }
}

fn collect_commands<I>(paths: I, names: &mut BTreeSet<String>)
where
    I: IntoIterator<Item = PathBuf>,
{
    for path in paths {
        if let Ok(entries) = fs::read_dir(&path) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.is_empty() {
                        continue;
                    }

                    if let Ok(file_type) = entry.file_type() {
                        if file_type.is_file() || file_type.is_symlink() {
                            names.insert(name.to_string());
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn load_includes_builtin_commands() {
        let registry = CommandRegistry::load();
        let completions = registry.completions();

        assert!(completions.contains(&"exit".to_string()));
        assert!(completions.contains(&"quit".to_string()));
    }

    #[test]
    fn collects_commands_from_path_entries() {
        let dir = tempdir().unwrap();
        let command_path = dir.path().join("custom-cmd");
        fs::write(&command_path, b"echo test").unwrap();

        let mut names = BTreeSet::new();
        collect_commands(vec![dir.path().to_path_buf()], &mut names);

        assert!(names.contains("custom-cmd"));
    }
}
