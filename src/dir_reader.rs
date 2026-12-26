use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Returns the list of files with books extensions
/// from the specified dir
pub fn get_files(path: impl AsRef<Path>) -> io::Result<Vec<PathBuf>> {
    let book_extensions = [
        "pdf",
        "epub",
        "gb2",
        "djvu",
        "txt"
    ];

    let paths = fs::read_dir(path)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .filter(|path| {
            path.extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| book_extensions.contains(
                    &ext.to_lowercase().as_str()
                ))
                .unwrap_or(false)
        })
        .collect();

    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, File};
    /// DIFF: added tempfile instead of manual dir creation
    use tempfile::tempdir;

    #[test]
    fn get_files_returns_only_files() {
        let dir = tempdir().unwrap();

        let file1 = dir.path().join("book1.epub");
        let file2 = dir.path().join("book2.pdf");
        let sub_dir1 = dir.path().join("nested_folder");
        let sub_dir2 = dir.path().join("nested_folder.pdf");

        File::create(&file1).unwrap();
        File::create(&file2).unwrap();
        fs::create_dir(&sub_dir1).unwrap();
        fs::create_dir(&sub_dir2).unwrap();

        let result = get_files(&dir).unwrap();

        assert_eq!(result.len(), 2);
        assert!(result.contains(&file1));
        assert!(result.contains(&file2));
        assert!(!result.contains(&sub_dir1));
        assert!(!result.contains(&sub_dir2));
    }

    #[test]
    fn get_files_returns_only_books() {
        let dir = tempdir().unwrap();

        let files = [
            "book1.epub",
            "book2.pdf",
            "not_a_book1.docx",
            "not_a_book2"
        ];

        let paths: Vec<PathBuf> = files
            .iter()
            .map(|name| {
                let path = dir.path().join(name);
                File::create(&path).unwrap();
                path
            })
            .collect();

        let result = get_files(&dir).unwrap();

        assert_eq!(result.len(), 2);
        assert!(result.contains(&paths[0]));
        assert!(result.contains(&paths[1]));
        assert!(!result.contains(&paths[2]));
        assert!(!result.contains(&paths[3]));
    }
}
