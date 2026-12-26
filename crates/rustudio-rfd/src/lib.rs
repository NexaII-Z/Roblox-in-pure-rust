//! rfd has no iOS backend. On iOS, files live in the app's Documents folder
//! (visible in the Files app): "open" takes the newest matching file there,
//! "save" writes a new file there without overwriting.

#[cfg(not(target_os = "ios"))]
pub use rfd::*;

#[cfg(target_os = "ios")]
mod ios {
    use std::future::{ready, Ready};
    use std::path::{Path, PathBuf};

    pub struct FileHandle(PathBuf);

    impl FileHandle {
        pub fn path(&self) -> &Path {
            &self.0
        }
    }

    #[derive(Default)]
    pub struct AsyncFileDialog {
        extensions: Vec<String>,
        name: Option<String>,
    }

    fn documents() -> PathBuf {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        home.join("Documents")
    }

    impl AsyncFileDialog {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn set_title(self, _title: impl Into<String>) -> Self {
            self
        }
        pub fn add_filter(mut self, _name: impl Into<String>, extensions: &[impl ToString]) -> Self {
            self.extensions.extend(extensions.iter().map(|e| e.to_string().to_ascii_lowercase()));
            self
        }
        pub fn set_file_name(mut self, name: impl Into<String>) -> Self {
            self.name = Some(name.into());
            self
        }
        pub fn set_directory(self, _dir: impl AsRef<Path>) -> Self {
            self
        }

        fn matching(&self) -> Vec<PathBuf> {
            let mut files: Vec<_> = std::fs::read_dir(documents())
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| e.path().is_file())
                .filter(|e| {
                    let ext = e.path().extension().and_then(|x| x.to_str()).unwrap_or("").to_ascii_lowercase();
                    self.extensions.is_empty() || self.extensions.contains(&ext)
                })
                .map(|e| (e.metadata().and_then(|m| m.modified()).ok(), e.path()))
                .collect();
            files.sort_by(|a, b| b.0.cmp(&a.0));
            files.into_iter().map(|(_, p)| p).collect()
        }

        pub fn pick_file(self) -> Ready<Option<FileHandle>> {
            ready(self.matching().into_iter().next().map(FileHandle))
        }
        pub fn pick_files(self) -> Ready<Option<Vec<FileHandle>>> {
            let files: Vec<_> = self.matching().into_iter().map(FileHandle).collect();
            ready((!files.is_empty()).then_some(files))
        }
        pub fn pick_folder(self) -> Ready<Option<FileHandle>> {
            ready(Some(FileHandle(documents())))
        }
        pub fn save_file(self) -> Ready<Option<FileHandle>> {
            let name = self.name.unwrap_or_else(|| "untitled".into());
            let base = Path::new(&name);
            let stem = base.file_stem().and_then(|s| s.to_str()).unwrap_or("untitled");
            let ext = base.extension().and_then(|s| s.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
            let mut path = documents().join(&name);
            let mut n = 2;
            while path.exists() {
                path = documents().join(format!("{stem} {n}{ext}"));
                n += 1;
            }
            ready(Some(FileHandle(path)))
        }
    }
}

#[cfg(target_os = "ios")]
pub use ios::*;
