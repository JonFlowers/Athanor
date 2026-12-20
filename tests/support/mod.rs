use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

pub(super) struct Cli {
    pub dir: PathBuf,
}
impl Drop for Cli {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
impl Cli {
    pub(super) fn new() -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "athanor-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self { dir }
    }
    pub(super) fn run(&self, id: &str, args: &[&Path], status: i32, stdout: &str) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_athanor"))
            .current_dir(&self.dir)
            .args(args)
            .output()
            .unwrap();
        self.observe(id, out, status, stdout)
    }
    pub(super) fn observe(
        &self,
        id: &str,
        out: std::process::Output,
        status: i32,
        stdout: &str,
    ) -> String {
        let err = String::from_utf8_lossy(&out.stderr);
        eprintln!(
            "{id} exit={:?} stdout={:?} stderr={err:?}",
            out.status.code(),
            String::from_utf8_lossy(&out.stdout)
        );
        assert_eq!(out.status.code(), Some(status), "{id}: {err}");
        assert_eq!(out.stdout, stdout.as_bytes(), "{id}");
        assert!(
            if status == 0 {
                err.is_empty()
            } else {
                err.ends_with('\n') && !err.trim().is_empty()
            },
            "{id} stderr"
        );
        assert!(
            !err.contains("panicked at") && !err.contains("stack backtrace"),
            "{id} panic"
        );
        err.into_owned()
    }
    pub(super) fn path(&self, id: &str, path: &Path, valid_id: Option<&str>) -> String {
        let (code, expected) = match valid_id {
            Some(s) => (0, format!("Valid {s}\n")),
            None => (1, String::new()),
        };
        self.run(
            id,
            &[Path::new("spec"), Path::new("validate"), path],
            code,
            &expected,
        )
    }
    pub(super) fn input(&self, id: &str, data: impl AsRef<[u8]>, valid_id: Option<&str>) -> String {
        let p = self.dir.join("input.yaml");
        fs::write(&p, &data).unwrap();
        let err = self.path(id, Path::new("input.yaml"), valid_id);
        assert!(
            fs::read(p).as_deref().ok() == Some(data.as_ref()),
            "{id} bytes"
        );
        err
    }
    pub(super) fn invalid(&self, id: &str, doc: &str, key: &str) {
        let err = self.input(id, doc, None);
        assert!(
            err.split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|s| s == key),
            "{id} key"
        );
    }
    pub(super) fn rule(&self, id: &str, doc: &str, words: &[&str]) {
        let err = self.input(id, doc, None).to_lowercase();
        assert!(words.iter().any(|s| err.contains(s)), "{id} rule");
    }
}
