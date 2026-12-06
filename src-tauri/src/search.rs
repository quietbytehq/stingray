//! File search for the Search window: walks a local folder, or lists a remote recursively through
//! rclone, and streams matching items to the UI as `search://hits` events, then `search://done`.
//! Only one search runs at a time; starting a new one or pressing Stop ends the previous one.

use crate::error::AppResult;
use crate::files::FileEntry;
use crate::rclone::Supervisor;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, State};

/// Id of the search that may keep running; any other id stops at its next check.
static CURRENT: AtomicU64 = AtomicU64::new(0);
/// More results than this are not useful to scroll through; the UI asks for a narrower search.
const MAX_HITS: usize = 5000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchRequest {
    pub id: u64,
    /// "local" or "remote".
    pub kind: String,
    #[serde(default)]
    pub remote: Option<String>,
    /// Folder to search in: an absolute path, or a path inside the remote.
    pub root: String,
    /// Words that must all appear in the name (any order, any case). Empty matches everything.
    #[serde(default)]
    pub query: String,
    /// Only items changed in the last this-many days.
    #[serde(default)]
    pub modified_days: Option<u64>,
    /// Size range in bytes (files only).
    #[serde(default)]
    pub min_size: Option<i64>,
    #[serde(default)]
    pub max_size: Option<i64>,
    #[serde(default)]
    pub include_hidden: bool,
    #[serde(default)]
    pub files_only: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Hits {
    id: u64,
    entries: Vec<FileEntry>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Done {
    id: u64,
    count: usize,
    stopped: bool,
    limited: bool,
    error: Option<String>,
}

struct Matcher {
    words: Vec<String>,
    since: Option<SystemTime>,
    min_size: Option<i64>,
    max_size: Option<i64>,
    files_only: bool,
}

impl Matcher {
    fn new(req: &SearchRequest) -> Self {
        Self {
            words: req.query.split_whitespace().map(str::to_lowercase).collect(),
            since: req.modified_days.map(|d| SystemTime::now() - Duration::from_secs(d * 86_400)),
            min_size: req.min_size,
            max_size: req.max_size,
            files_only: req.files_only,
        }
    }

    /// Every word must match: a plain word anywhere in the name, a word with * or ? as a
    /// Windows-style wildcard pattern over the whole name (e.g. *.pdf, report?.docx).
    fn name_ok(&self, name: &str) -> bool {
        let lower = name.to_lowercase();
        self.words.iter().all(|w| {
            if w.contains('*') || w.contains('?') {
                wildcard(w.as_bytes(), lower.as_bytes())
            } else {
                lower.contains(w.as_str())
            }
        })
    }

    fn accepts(&self, name: &str, is_dir: bool, size: i64, modified: Option<SystemTime>) -> bool {
        if is_dir && (self.files_only || self.min_size.is_some() || self.max_size.is_some()) {
            return false;
        }
        if !self.name_ok(name) {
            return false;
        }
        if self.min_size.is_some_and(|min| size < min) || self.max_size.is_some_and(|max| size > max) {
            return false;
        }
        match (self.since, modified) {
            (Some(since), Some(time)) => time >= since,
            (Some(_), None) => false,
            _ => true,
        }
    }
}

/// Matches `*` (any run of characters) and `?` (one character) against the whole name.
fn wildcard(pattern: &[u8], text: &[u8]) -> bool {
    let (mut p, mut t) = (0, 0);
    let (mut star, mut mark) = (None, 0);
    while t < text.len() {
        if p < pattern.len() && (pattern[p] == b'?' || pattern[p] == text[t]) {
            p += 1;
            t += 1;
        } else if p < pattern.len() && pattern[p] == b'*' {
            star = Some(p);
            mark = t;
            p += 1;
        } else if let Some(s) = star {
            p = s + 1;
            mark += 1;
            t = mark;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == b'*' {
        p += 1;
    }
    p == pattern.len()
}

fn rfc3339(time: SystemTime) -> Option<String> {
    let secs = time.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
    chrono::DateTime::from_timestamp(secs, 0).map(|dt| dt.to_rfc3339())
}

fn alive(id: u64) -> bool {
    CURRENT.load(Ordering::SeqCst) == id
}

/// Sends hits in batches so the list fills in smoothly without flooding the UI.
struct Sender<'a> {
    app: &'a AppHandle,
    id: u64,
    batch: Vec<FileEntry>,
    count: usize,
}

impl Sender<'_> {
    fn push(&mut self, entry: FileEntry) -> bool {
        self.batch.push(entry);
        self.count += 1;
        if self.batch.len() >= 40 {
            self.flush();
        }
        self.count < MAX_HITS
    }

    fn flush(&mut self) {
        if !self.batch.is_empty() {
            let entries = std::mem::take(&mut self.batch);
            let _ = self.app.emit("search://hits", Hits { id: self.id, entries });
        }
    }
}

/// Walks a local folder tree, newest-found first. Skips hidden items unless asked, and never
/// follows symlinked folders (they can loop). Returns true when the result limit was reached.
fn walk_local(req: &SearchRequest, matcher: &Matcher, out: &mut Sender) -> bool {
    let mut stack: Vec<PathBuf> = vec![PathBuf::from(&req.root)];
    while let Some(dir) = stack.pop() {
        if !alive(req.id) {
            return false;
        }
        let Ok(read) = std::fs::read_dir(&dir) else { continue };
        for entry in read.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !req.include_hidden && name.starts_with('.') {
                continue;
            }
            let Ok(file_type) = entry.file_type() else { continue };
            let path = entry.path();
            let meta = std::fs::metadata(&path).ok();
            let is_dir = file_type.is_dir() || (file_type.is_symlink() && meta.as_ref().is_some_and(|m| m.is_dir()));
            if file_type.is_dir() {
                stack.push(path.clone());
            }
            let size = if is_dir { -1 } else { meta.as_ref().map_or(0, |m| m.len() as i64) };
            let modified = meta.as_ref().and_then(|m| m.modified().ok());
            if matcher.accepts(&name, is_dir, size, modified) {
                let keep_going = out.push(FileEntry {
                    name,
                    path: path.to_string_lossy().into_owned(),
                    is_dir,
                    size,
                    mod_time: modified.and_then(rfc3339),
                    mime_type: None,
                });
                if !keep_going {
                    return true;
                }
            }
        }
        out.flush();
    }
    false
}

#[derive(Deserialize)]
struct ListReply {
    #[serde(default)]
    list: Vec<RawEntry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RawEntry {
    name: String,
    path: String,
    #[serde(default)]
    size: i64,
    #[serde(default)]
    mod_time: Option<String>,
    #[serde(default)]
    mime_type: Option<String>,
    #[serde(default)]
    is_dir: bool,
}

fn parse_time(text: &str) -> Option<SystemTime> {
    let dt = chrono::DateTime::parse_from_rfc3339(text).ok()?;
    let secs = u64::try_from(dt.timestamp()).ok()?;
    Some(UNIX_EPOCH + Duration::from_secs(secs))
}

fn join_remote(root: &str, rel: &str) -> String {
    let root = root.trim_matches('/');
    if root.is_empty() { rel.to_string() } else { format!("{root}/{rel}") }
}

/// Starts a search; results arrive as events. Replaces any search already running.
#[tauri::command]
pub async fn search_start(req: SearchRequest, app: AppHandle, supervisor: State<'_, Supervisor>) -> AppResult<()> {
    CURRENT.store(req.id, Ordering::SeqCst);
    let matcher = Matcher::new(&req);
    let id = req.id;
    if req.kind == "remote" {
        let client = supervisor.client()?;
        let remote = req.remote.clone().unwrap_or_default();
        tauri::async_runtime::spawn(async move {
            let mut out = Sender { app: &app, id, batch: Vec::new(), count: 0 };
            let reply: AppResult<ListReply> = client
                .call(
                    "operations/list",
                    &json!({
                        "fs": format!("{remote}:"),
                        "remote": req.root.trim_matches('/'),
                        "opt": { "recurse": true, "noMimeType": true },
                    }),
                )
                .await;
            let mut limited = false;
            let mut error = None;
            match reply {
                Ok(reply) => {
                    for raw in reply.list {
                        if !alive(id) {
                            break;
                        }
                        let hidden = raw.path.split('/').any(|part| part.starts_with('.'));
                        if hidden && !req.include_hidden {
                            continue;
                        }
                        let size = if raw.is_dir { -1 } else { raw.size };
                        let modified = raw.mod_time.as_deref().and_then(parse_time);
                        if matcher.accepts(&raw.name, raw.is_dir, size, modified) {
                            let entry = FileEntry {
                                path: join_remote(&req.root, &raw.path),
                                name: raw.name,
                                is_dir: raw.is_dir,
                                size,
                                mod_time: raw.mod_time,
                                mime_type: raw.mime_type,
                            };
                            if !out.push(entry) {
                                limited = true;
                                break;
                            }
                        }
                    }
                }
                Err(err) => error = Some(err.to_string()),
            }
            out.flush();
            let stopped = !alive(id);
            let _ = app.emit("search://done", Done { id, count: out.count, stopped, limited, error });
        });
    } else {
        tauri::async_runtime::spawn_blocking(move || {
            let mut out = Sender { app: &app, id, batch: Vec::new(), count: 0 };
            let error = (!Path::new(&req.root).is_dir()).then(|| "That folder can't be opened.".to_string());
            let limited = error.is_none() && walk_local(&req, &matcher, &mut out);
            out.flush();
            let stopped = !alive(id);
            let _ = app.emit("search://done", Done { id, count: out.count, stopped, limited, error });
        });
    }
    Ok(())
}

/// Stops the running search, if any.
#[tauri::command]
pub fn search_stop() {
    CURRENT.store(0, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(query: &str) -> SearchRequest {
        SearchRequest {
            id: 1, kind: "local".into(), remote: None, root: "/".into(), query: query.into(),
            modified_days: None, min_size: None, max_size: None, include_hidden: false, files_only: false,
        }
    }

    #[test]
    fn matches_all_words_in_any_order() {
        let m = Matcher::new(&req("report 2026"));
        assert!(m.accepts("Annual 2026 Report.pdf", false, 10, None));
        assert!(!m.accepts("Annual Report.pdf", false, 10, None));
        assert!(Matcher::new(&req("")).accepts("anything", true, -1, None));
    }

    #[test]
    fn wildcards_work_like_windows() {
        let m = Matcher::new(&req("*.pdf"));
        assert!(m.accepts("Invoice March.PDF", false, 10, None));
        assert!(!m.accepts("invoice.pdf.txt", false, 10, None));
        assert!(Matcher::new(&req("report?.docx")).accepts("Report1.docx", false, 1, None));
        assert!(Matcher::new(&req("*.pdf invoice")).accepts("old invoice.pdf", false, 1, None));
    }

    #[test]
    fn size_filter_skips_folders() {
        let mut r = req("");
        r.min_size = Some(100);
        let m = Matcher::new(&r);
        assert!(!m.accepts("folder", true, -1, None));
        assert!(m.accepts("big.iso", false, 1000, None));
        assert!(!m.accepts("small.txt", false, 5, None));
    }
}
