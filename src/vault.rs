//! The vault: notes on disk, a background worker for all file I/O, and the index the UI reads.
//!
//! The UI thread never touches a file: it sends [`Command`]s and drains [`Event`]s from `poll`.
//! Autosave is debounced inside the worker, so typing never waits and the frame loop never blocks.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Instant;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use notify::Watcher;
use rune::Waker;
use serde::{Deserialize, Serialize};

use crate::wikilink;

/// One item moved to the vault trash.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrashEntry {
    pub id: String,
    /// Path relative to the vault root, before deletion.
    pub original: String,
    pub folder: bool,
    pub deleted_at: u64,
}

#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub id: u64,
    pub at: u64,
}

#[derive(Serialize, Deserialize)]
struct IndexCache {
    version: u32,
    entries: Vec<CachedNote>,
}

#[derive(Clone, Serialize, Deserialize)]
struct CachedNote {
    path: String,
    title: String,
    links: Vec<String>,
    tags: Vec<String>,
    aliases: Vec<String>,
    modified: u64,
    len: u64,
}

impl CachedNote {
    fn note(&self) -> NoteMeta {
        NoteMeta {
            path: self.path.clone(),
            title: self.title.clone(),
            links: self.links.clone(),
            tags: self.tags.clone(),
            aliases: self.aliases.clone(),
            modified: self.modified / 1000,
        }
    }
}

const INDEX_VERSION: u32 = 1;

/// One Markdown note the index knows about.
#[derive(Clone, Debug)]
pub struct NoteMeta {
    /// Path relative to the vault root, with `/` separators.
    pub path: String,
    /// File stem, shown in the tree and the switcher.
    pub title: String,
    /// Normalized wikilink targets found in the note.
    pub links: Vec<String>,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    #[allow(dead_code)]
    pub modified: u64,
}

impl NoteMeta {
    pub fn from_text(path: String, text: &str, modified: u64) -> NoteMeta {
        let title = path
            .rsplit('/')
            .next()
            .unwrap_or(&path)
            .trim_end_matches(".md")
            .to_string();
        let aliases = crate::frontmatter::parse(text)
            .map(|front| crate::frontmatter::aliases(&front.yaml))
            .unwrap_or_default();
        NoteMeta {
            path,
            title,
            links: wikilink::targets(text),
            tags: wikilink::tags(text),
            aliases,
            modified,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub path: String,
    pub title: String,
    pub line: usize,
    pub snippet: String,
}

#[derive(Debug)]
pub enum Command {
    OpenVault(PathBuf),
    CloseVault,
    Rescan,
    Read {
        path: String,
        req: u64,
    },
    Create {
        name: String,
        req: u64,
    },
    Rename {
        from: String,
        to: String,
    },
    RenameFolder {
        from: String,
        to: String,
    },
    RenameBoard {
        from: String,
        to: String,
    },
    DuplicateNote {
        path: String,
    },
    DuplicateBoard {
        path: String,
    },
    Delete {
        path: String,
    },
    Write {
        path: String,
        text: String,
        rev: u64,
    },
    LoadImage {
        key: String,
        src: String,
        note: String,
    },
    Ensure {
        name: String,
        template: String,
        req: u64,
    },
    ImportFiles {
        paths: Vec<PathBuf>,
        dir: String,
    },
    ImportImage {
        path: PathBuf,
        dir: String,
        alt: String,
    },
    ImportClipboardImage {
        png: Vec<u8>,
        dir: String,
        alt: String,
    },
    WriteExternal {
        path: PathBuf,
        text: String,
    },
    ExportPdf {
        html: String,
        path: PathBuf,
    },
    ExportBoardPng {
        svg: String,
        width: u32,
        height: u32,
        path: PathBuf,
    },
    Search {
        query: String,
        req: u64,
        scope: Option<String>,
    },
    Capture {
        name: String,
        text: String,
    },
    ReadSplit {
        path: String,
    },
    ReadEmbed {
        path: String,
    },
    ReadExternal {
        path: String,
        req: u64,
    },
    SaveBoard {
        path: PathBuf,
        text: String,
    },
    ReadBoard {
        path: PathBuf,
    },
    CreateFolder {
        parent: String,
        name: String,
    },
    ReplaceAll {
        query: String,
        replacement: String,
        scope: Option<String>,
    },
    RenameTag {
        from: String,
        to: String,
    },
    BackupVault,
    BackupNow,
    ListTrash,
    RestoreTrash {
        id: String,
    },
    EmptyTrash,
    ListHistory {
        path: String,
    },
    RestoreHistory {
        path: String,
        id: u64,
    },
    ExternalChange {
        paths: Vec<PathBuf>,
    },
    Shutdown,
}

#[derive(Debug)]
pub enum Event {
    Vault {
        root: PathBuf,
        notes: Vec<NoteMeta>,
        boards: Vec<String>,
        dirs: Vec<String>,
    },
    Opened {
        path: String,
        text: String,
        created: bool,
        req: u64,
    },
    Saved {
        path: String,
        links: Vec<String>,
        rev: u64,
    },
    Renamed {
        from: String,
        to: String,
        notes: Vec<NoteMeta>,
    },
    FolderRenamed {
        from: String,
        to: String,
        notes: Vec<NoteMeta>,
        boards: Vec<String>,
        dirs: Vec<String>,
    },
    BoardRenamed {
        from: String,
        to: String,
    },
    Deleted {
        path: String,
    },
    ImageLoaded {
        key: String,
        bytes: Vec<u8>,
    },
    ImageFailed {
        key: String,
        message: String,
    },
    SearchResults {
        req: u64,
        hits: Vec<SearchHit>,
    },
    Captured {
        path: String,
    },
    SplitLoaded {
        path: String,
        text: String,
    },
    EmbedLoaded {
        path: String,
        text: String,
    },
    ExternalRead {
        path: String,
        text: String,
        req: u64,
    },
    BackedUp {
        path: PathBuf,
        count: usize,
    },
    BoardSaved,
    BoardLoaded {
        text: Option<String>,
    },
    Replaced {
        count: usize,
        paths: Vec<String>,
    },
    Trash {
        entries: Vec<TrashEntry>,
    },
    TrashRestored {
        path: String,
    },
    ExternalChange {
        paths: Vec<String>,
    },
    History {
        path: String,
        entries: Vec<HistoryEntry>,
    },
    HistoryRestored {
        path: String,
    },
    Imported {
        links: Vec<String>,
    },
    ImageImported {
        markdown: String,
    },
    Exported {
        path: PathBuf,
    },
    Error(String),
}

/// The app's end of the background worker.
pub struct VaultIo {
    cmd_tx: Sender<Command>,
    cmd_rx: Option<Receiver<Command>>,
    evt_tx: Option<Sender<Event>>,
    evt_rx: Receiver<Event>,
    worker: Option<JoinHandle<()>>,
}

impl VaultIo {
    pub fn new() -> VaultIo {
        let (cmd_tx, cmd_rx) = channel();
        let (evt_tx, evt_rx) = channel();
        VaultIo {
            cmd_tx,
            cmd_rx: Some(cmd_rx),
            evt_tx: Some(evt_tx),
            evt_rx,
            worker: None,
        }
    }

    /// Start the worker. Called once from the app's `setup`, with the frame waker.
    pub fn spawn(&mut self, wake: Waker) {
        if self.worker.is_some() {
            return;
        }
        let Some(cmd_rx) = self.cmd_rx.take() else {
            return;
        };
        let Some(evt_tx) = self.evt_tx.take() else {
            return;
        };
        let cmd_tx = self.cmd_tx.clone();
        self.worker = Some(std::thread::spawn(move || {
            run(cmd_rx, cmd_tx, evt_tx, wake)
        }));
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn try_recv(&self) -> Option<Event> {
        self.evt_rx.try_recv().ok()
    }
}

impl Default for VaultIo {
    fn default() -> Self {
        VaultIo::new()
    }
}

impl Drop for VaultIo {
    fn drop(&mut self) {
        let _ = self.cmd_tx.send(Command::Shutdown);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run(rx: Receiver<Command>, cmd_tx: Sender<Command>, events: Sender<Event>, wake: Waker) {
    let mut root: Option<PathBuf> = None;
    let mut pending: Option<(String, String, u64)> = None;
    let recent_writes: Arc<Mutex<HashSet<PathBuf>>> = Arc::new(Mutex::new(HashSet::new()));
    let mut _watcher: Option<notify::RecommendedWatcher> = None;
    let mut watched_root: Option<PathBuf> = None;
    let mut last_external = Instant::now() - Duration::from_secs(10);
    loop {
        let wait = if pending.is_some() {
            Duration::from_millis(420)
        } else {
            Duration::from_secs(600)
        };
        match rx.recv_timeout(wait) {
            Ok(Command::Shutdown) => {
                if let Some(pending) = pending.take() {
                    flush(root.as_deref(), &events, &wake, pending, &recent_writes);
                }
                break;
            }
            Ok(cmd) => {
                if let Some(pending) = pending.take() {
                    flush(root.as_deref(), &events, &wake, pending, &recent_writes);
                }
                if let Command::ExternalChange { paths } = cmd {
                    if let Some(root) = &root {
                        let changed: Vec<String> = paths
                            .iter()
                            .filter_map(|path| path.strip_prefix(root).ok())
                            .map(|path| path.to_string_lossy().replace('\\', "/"))
                            .filter(|path| path.to_lowercase().ends_with(".md"))
                            .filter(|path| !path.starts_with(".kyanote/"))
                            .collect();
                        if last_external.elapsed() >= Duration::from_millis(500) {
                            emit(
                                &events,
                                &wake,
                                Event::Vault {
                                    root: root.clone(),
                                    notes: scan(root),
                                    boards: scan_boards(root),
                                    dirs: scan_dirs(root),
                                },
                            );
                            last_external = Instant::now();
                        }
                        if !changed.is_empty() {
                            emit(&events, &wake, Event::ExternalChange { paths: changed });
                        }
                    }
                } else {
                    handle(cmd, &mut root, &events, &wake, &mut pending);
                }
                if root != watched_root {
                    _watcher = None;
                    watched_root = root.clone();
                    if let Some(root) = &root {
                        _watcher = make_watcher(root, cmd_tx.clone(), recent_writes.clone());
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Some(pending) = pending.take() {
                    flush(root.as_deref(), &events, &wake, pending, &recent_writes);
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                if let Some(pending) = pending.take() {
                    flush(root.as_deref(), &events, &wake, pending, &recent_writes);
                }
                break;
            }
        }
    }
}

fn handle(
    cmd: Command,
    root: &mut Option<PathBuf>,
    events: &Sender<Event>,
    wake: &Waker,
    pending: &mut Option<(String, String, u64)>,
) {
    match cmd {
        Command::OpenVault(path) => {
            if !path.is_dir() {
                emit(
                    events,
                    wake,
                    Event::Error(format!("No se encontró la carpeta {}", path.display())),
                );
                return;
            }
            *root = Some(path.clone());
            emit(
                events,
                wake,
                Event::Vault {
                    root: path.clone(),
                    notes: scan(&path),
                    boards: scan_boards(&path),
                    dirs: scan_dirs(&path),
                },
            );
        }
        Command::CloseVault => {
            *root = None;
        }
        Command::Rescan => {
            if let Some(root) = root {
                emit(
                    events,
                    wake,
                    Event::Vault {
                        root: root.clone(),
                        notes: scan(root),
                        boards: scan_boards(root),
                        dirs: scan_dirs(root),
                    },
                );
            }
        }
        Command::Read { path, req } => match read_note(root.as_deref(), &path) {
            Ok(text) => emit(
                events,
                wake,
                Event::Opened {
                    path,
                    text,
                    created: false,
                    req,
                },
            ),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::WriteExternal { path, text } => match fs::write(&path, text) {
            Ok(()) => emit(events, wake, Event::Exported { path }),
            Err(err) => emit(
                events,
                wake,
                Event::Error(format!("No se pudo exportar {}: {err}", path.display())),
            ),
        },
        Command::ExportPdf { html, path } => match write_pdf(&html, &path) {
            Ok(()) => emit(events, wake, Event::Exported { path }),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::ExportBoardPng {
            svg,
            width,
            height,
            path,
        } => match write_board_png(&svg, width, height, &path) {
            Ok(()) => emit(events, wake, Event::Exported { path }),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::ImportFiles { paths, dir } => match import_files(root.as_deref(), &paths, &dir) {
            Ok(links) => emit(events, wake, Event::Imported { links }),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::ImportImage { path, dir, alt } => {
            match import_image(root.as_deref(), &path, &dir, &alt) {
                Ok(markdown) => emit(events, wake, Event::ImageImported { markdown }),
                Err(err) => emit(events, wake, Event::Error(err)),
            }
        }
        Command::ImportClipboardImage { png, dir, alt } => {
            match import_clipboard_image(root.as_deref(), &png, &dir, &alt) {
                Ok(markdown) => emit(events, wake, Event::ImageImported { markdown }),
                Err(err) => emit(events, wake, Event::Error(err)),
            }
        }
        Command::Ensure {
            name,
            template,
            req,
        } => match ensure_note(root.as_deref(), &name, &template) {
            Ok((path, text, created)) => emit(
                events,
                wake,
                Event::Opened {
                    path,
                    text,
                    created,
                    req,
                },
            ),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::Create { name, req } => match create_note(root.as_deref(), &name) {
            Ok((path, text)) => emit(
                events,
                wake,
                Event::Opened {
                    path,
                    text,
                    created: true,
                    req,
                },
            ),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::Rename { from, to } => match rename_note(root.as_deref(), &from, &to) {
            Ok(to) => {
                let notes = root.as_deref().map(scan).unwrap_or_default();
                emit(events, wake, Event::Renamed { from, to, notes });
            }
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::RenameFolder { from, to } => match rename_folder(root.as_deref(), &from, &to) {
            Ok(to) => {
                let (notes, boards, dirs) = root
                    .as_deref()
                    .map(|root| (scan(root), scan_boards(root), scan_dirs(root)))
                    .unwrap_or_default();
                emit(
                    events,
                    wake,
                    Event::FolderRenamed {
                        from,
                        to,
                        notes,
                        boards,
                        dirs,
                    },
                );
            }
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::DuplicateNote { path } => match duplicate_note(root.as_deref(), &path) {
            Ok(()) => {
                if let Some(root) = &root {
                    emit(
                        events,
                        wake,
                        Event::Vault {
                            root: root.clone(),
                            notes: scan(root),
                            boards: scan_boards(root),
                            dirs: scan_dirs(root),
                        },
                    );
                }
            }
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::DuplicateBoard { path } => match duplicate_board(root.as_deref(), &path) {
            Ok(()) => {
                if let Some(root) = &root {
                    emit(
                        events,
                        wake,
                        Event::Vault {
                            root: root.clone(),
                            notes: scan(root),
                            boards: scan_boards(root),
                            dirs: scan_dirs(root),
                        },
                    );
                }
            }
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::RenameBoard { from, to } => {
            let Some(root) = root.as_deref() else {
                return;
            };
            let from_path = root.join(from.replace('/', std::path::MAIN_SEPARATOR_STR));
            let to_path = root.join(to.replace('/', std::path::MAIN_SEPARATOR_STR));
            if to_path.exists() {
                emit(
                    events,
                    wake,
                    Event::Error(format!("Ya existe {}", to_path.display())),
                );
            } else if let Err(err) = fs::rename(&from_path, &to_path) {
                emit(
                    events,
                    wake,
                    Event::Error(format!("No se pudo renombrar: {err}")),
                );
            } else {
                emit(events, wake, Event::BoardRenamed { from, to });
            }
        }
        Command::Delete { path } => match trash_path(root.as_deref(), &path) {
            Ok(()) => emit(events, wake, Event::Deleted { path }),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::ListTrash => match root.as_deref() {
            Some(root) => emit(
                events,
                wake,
                Event::Trash {
                    entries: read_trash(root),
                },
            ),
            None => emit(
                events,
                wake,
                Event::Trash {
                    entries: Vec::new(),
                },
            ),
        },
        Command::RestoreTrash { id } => match restore_trash(root.as_deref(), &id) {
            Ok(path) => {
                if let Some(root) = &root {
                    emit(
                        events,
                        wake,
                        Event::Trash {
                            entries: read_trash(root),
                        },
                    );
                }
                emit(events, wake, Event::TrashRestored { path });
            }
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::EmptyTrash => match empty_trash(root.as_deref()) {
            Ok(()) => emit(
                events,
                wake,
                Event::Trash {
                    entries: Vec::new(),
                },
            ),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::ListHistory { path } => match root.as_deref() {
            Some(root) => emit(
                events,
                wake,
                Event::History {
                    path: path.clone(),
                    entries: list_history(root, &path),
                },
            ),
            None => emit(
                events,
                wake,
                Event::History {
                    path,
                    entries: Vec::new(),
                },
            ),
        },
        Command::RestoreHistory { path, id } => match restore_history(root.as_deref(), &path, id) {
            Ok(()) => {
                emit(
                    events,
                    wake,
                    Event::History {
                        path: path.clone(),
                        entries: root
                            .as_deref()
                            .map(|root| list_history(root, &path))
                            .unwrap_or_default(),
                    },
                );
                emit(events, wake, Event::HistoryRestored { path });
            }
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::LoadImage { key, src, note } => match load_image(root.as_deref(), &note, &src) {
            Ok(bytes) => emit(events, wake, Event::ImageLoaded { key, bytes }),
            Err(message) => emit(events, wake, Event::ImageFailed { key, message }),
        },
        Command::Search { query, req, scope } => {
            let hits = root
                .as_deref()
                .map(|root| search_notes(root, &query, scope.as_deref()))
                .unwrap_or_default();
            emit(events, wake, Event::SearchResults { req, hits });
        }
        Command::Capture { name, text } => match capture_note(root.as_deref(), &name, &text) {
            Ok(path) => emit(events, wake, Event::Captured { path }),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::ReadSplit { path } => match read_note(root.as_deref(), &path) {
            Ok(text) => emit(events, wake, Event::SplitLoaded { path, text }),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::ReadEmbed { path } => match read_note(root.as_deref(), &path) {
            Ok(text) => emit(events, wake, Event::EmbedLoaded { path, text }),
            Err(_) => emit(
                events,
                wake,
                Event::EmbedLoaded {
                    path,
                    text: String::new(),
                },
            ),
        },
        Command::ReadExternal { path, req } => {
            if let Ok(text) = read_note(root.as_deref(), &path) {
                emit(events, wake, Event::ExternalRead { path, text, req });
            }
        }
        Command::SaveBoard { path, text } => {
            if let Some(parent) = path.parent()
                && let Err(err) = fs::create_dir_all(parent)
            {
                emit(
                    events,
                    wake,
                    Event::Error(format!("No se pudo crear {}: {err}", parent.display())),
                );
            } else {
                match fs::write(&path, text) {
                    Ok(()) => emit(events, wake, Event::BoardSaved),
                    Err(err) => emit(
                        events,
                        wake,
                        Event::Error(format!("No se pudo guardar el board: {err}")),
                    ),
                }
            }
        }
        Command::ReadBoard { path } => match fs::read_to_string(&path) {
            Ok(text) => emit(events, wake, Event::BoardLoaded { text: Some(text) }),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                emit(events, wake, Event::BoardLoaded { text: None })
            }
            Err(err) => emit(
                events,
                wake,
                Event::Error(format!("No se pudo leer el board: {err}")),
            ),
        },
        Command::CreateFolder { parent, name } => {
            match create_folder(root.as_deref(), &parent, &name) {
                Ok(()) => {
                    if let Some(root) = &root {
                        emit(
                            events,
                            wake,
                            Event::Vault {
                                root: root.clone(),
                                notes: scan(root),
                                boards: scan_boards(root),
                                dirs: scan_dirs(root),
                            },
                        );
                    }
                }
                Err(err) => emit(events, wake, Event::Error(err)),
            }
        }
        Command::ReplaceAll {
            query,
            replacement,
            scope,
        } => match replace_all(root.as_deref(), &query, &replacement, scope.as_deref()) {
            Ok((count, paths)) => emit(events, wake, Event::Replaced { count, paths }),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::RenameTag { from, to } => match rename_tag(root.as_deref(), &from, &to) {
            Ok((count, paths)) => emit(events, wake, Event::Replaced { count, paths }),
            Err(err) => emit(events, wake, Event::Error(err)),
        },
        Command::BackupVault => {
            if let Some(root) = root
                && let Ok((path, count)) = backup_vault(root)
            {
                emit(events, wake, Event::BackedUp { path, count });
            }
        }
        Command::BackupNow => {
            if let Some(root) = root
                && let Ok((path, count)) = backup_vault_forced(root)
            {
                emit(events, wake, Event::BackedUp { path, count });
            }
        }
        Command::Write { path, text, rev } => *pending = Some((path, text, rev)),
        Command::ExternalChange { .. } | Command::Shutdown => {}
    }
}

fn flush(
    root: Option<&Path>,
    events: &Sender<Event>,
    wake: &Waker,
    (path, text, rev): (String, String, u64),
    recent_writes: &Arc<Mutex<HashSet<PathBuf>>>,
) {
    let Some(root) = root else { return };
    let full = root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
    if let Some(parent) = full.parent()
        && let Err(err) = fs::create_dir_all(parent)
    {
        emit(
            events,
            wake,
            Event::Error(format!("No se pudo crear {}: {err}", parent.display())),
        );
        return;
    }
    if let Ok(previous) = fs::read_to_string(&full)
        && previous != text
    {
        snapshot_history(root, &path, &previous, false);
    }
    match fs::write(&full, &text) {
        Ok(()) => {
            recent_writes
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .insert(full.clone());
            emit(
                events,
                wake,
                Event::Saved {
                    path,
                    links: wikilink::targets(&text),
                    rev,
                },
            );
        }
        Err(err) => emit(
            events,
            wake,
            Event::Error(format!("No se pudo guardar {}: {err}", full.display())),
        ),
    }
}

fn make_watcher(
    root: &Path,
    tx: Sender<Command>,
    recent_writes: Arc<Mutex<HashSet<PathBuf>>>,
) -> Option<notify::RecommendedWatcher> {
    let watch_root = root.to_path_buf();
    let mut watcher = notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
        let Ok(event) = result else { return };
        if matches!(event.kind, notify::EventKind::Access(_)) {
            return;
        }
        // Kyanote's own metadata (index, history, trash, backups) never needs a rescan.
        let relevant = event.paths.iter().any(|path| {
            path.strip_prefix(&watch_root)
                .map(|rel| !rel.to_string_lossy().starts_with(".kyanote"))
                .unwrap_or(true)
        });
        if !relevant {
            return;
        }
        let external = {
            let mut recent = recent_writes
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let mut external = event.paths.is_empty();
            for path in &event.paths {
                if !recent.remove(path) {
                    external = true;
                }
            }
            if recent.len() > 1024 {
                recent.clear();
            }
            external
        };
        if external {
            let _ = tx.send(Command::ExternalChange {
                paths: event.paths.clone(),
            });
        }
    })
    .ok()?;
    watcher.watch(root, notify::RecursiveMode::Recursive).ok()?;
    Some(watcher)
}

fn history_dir(root: &Path, path: &str) -> PathBuf {
    root.join(".kyanote")
        .join("history")
        .join(path.replace('/', std::path::MAIN_SEPARATOR_STR))
}

fn list_history(root: &Path, path: &str) -> Vec<HistoryEntry> {
    let dir = history_dir(root, path);
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<HistoryEntry> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let id = name.strip_suffix(".md")?.parse::<u64>().ok()?;
            Some(HistoryEntry { id, at: id / 1000 })
        })
        .collect();
    out.sort_by_key(|entry| std::cmp::Reverse(entry.id));
    out
}

fn snapshot_history(root: &Path, path: &str, text: &str, force: bool) -> Option<u64> {
    let dir = history_dir(root, path);
    if !force
        && let Some(latest) = list_history(root, path).first()
        && now_millis().saturating_sub(latest.id) < 60_000
    {
        return None;
    }
    fs::create_dir_all(&dir).ok()?;
    let mut id = now_millis();
    while dir.join(format!("{id}.md")).exists() {
        id += 1;
    }
    fs::write(dir.join(format!("{id}.md")), text).ok()?;
    Some(id)
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_millis() as u64)
        .unwrap_or(0)
}

fn restore_history(root: Option<&Path>, path: &str, id: u64) -> Result<(), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    if path.split('/').any(|part| part == ".." || part.is_empty()) {
        return Err("Ruta inválida".into());
    }
    let dir = history_dir(root, path);
    let snapshot = fs::read(dir.join(format!("{id}.md")))
        .map_err(|err| format!("No se pudo leer la versión: {err}"))?;
    let full = root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
    if let Ok(current) = fs::read_to_string(&full)
        && current != String::from_utf8_lossy(&snapshot)
    {
        let _ = snapshot_history(root, path, &current, true);
    }
    fs::write(&full, snapshot).map_err(|err| format!("No se pudo restaurar: {err}"))
}

fn emit(events: &Sender<Event>, wake: &Waker, event: Event) {
    let _ = events.send(event);
    wake();
}

fn read_note(root: Option<&Path>, path: &str) -> Result<String, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let full = root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
    let bytes =
        fs::read(&full).map_err(|err| format!("No se pudo leer {}: {err}", full.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn import_files(root: Option<&Path>, paths: &[PathBuf], dir: &str) -> Result<Vec<String>, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let mut links = Vec::new();
    for path in paths {
        if !path.is_file() {
            continue;
        }
        let rel = copy_into_vault(root, path, dir)?;
        let rel = rel.trim_start_matches("./").to_string();
        if wikilink::is_image(&rel) {
            links.push(format!("![[{rel}]]"));
        } else if rel.to_lowercase().ends_with(".md") {
            links.push(format!("[[{}]]", rel.trim_end_matches(".md")));
        } else {
            links.push(format!("[[{rel}]]"));
        }
    }
    Ok(links)
}

fn import_image(root: Option<&Path>, path: &Path, dir: &str, alt: &str) -> Result<String, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    if !path.is_file() {
        return Err(format!("No se encontró {}", path.display()));
    }
    let rel = copy_into_vault(root, path, dir)?;
    let rel = rel.trim_start_matches("./");
    Ok(image_markdown(rel, alt))
}

fn import_clipboard_image(
    root: Option<&Path>,
    png: &[u8],
    dir: &str,
    alt: &str,
) -> Result<String, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or(0);
    let rel = unique_attachment(root, dir, &format!("pasted-{stamp}.png"));
    let full = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("No se pudo crear {}: {err}", parent.display()))?;
    }
    fs::write(&full, png).map_err(|err| format!("No se pudo guardar la imagen pegada: {err}"))?;
    Ok(image_markdown(&rel, alt))
}

fn image_markdown(rel: &str, alt: &str) -> String {
    let alt = alt.trim().replace('|', "·").replace("]]", ")");
    if alt.is_empty() {
        format!("![[{rel}]]")
    } else {
        format!("![[{rel}|{alt}]]")
    }
}

/// Copy an external file into `dir` inside the vault, or keep an in-vault path as it is.
fn copy_into_vault(root: &Path, path: &Path, dir: &str) -> Result<String, String> {
    if let Ok(relative) = path.strip_prefix(root) {
        return Ok(relative.to_string_lossy().replace('\\', "/"));
    }
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "adjunto".into());
    let rel = unique_attachment(root, dir, &name);
    let full = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("No se pudo crear {}: {err}", parent.display()))?;
    }
    fs::copy(path, &full).map_err(|err| format!("No se pudo copiar {}: {err}", path.display()))?;
    Ok(rel)
}

fn unique_attachment(root: &Path, dir: &str, name: &str) -> String {
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) => (stem, format!(".{extension}")),
        None => (name, String::new()),
    };
    let dir = dir.trim_matches('/');
    let prefix = if dir.is_empty() {
        String::new()
    } else {
        format!("{dir}/")
    };
    let mut candidate = format!("{prefix}{stem}{extension}");
    let mut index = 2;
    while root
        .join(candidate.replace('/', std::path::MAIN_SEPARATOR_STR))
        .exists()
    {
        candidate = format!("{prefix}{stem} {index}{extension}");
        index += 1;
    }
    candidate
}

fn ensure_note(
    root: Option<&Path>,
    name: &str,
    template: &str,
) -> Result<(String, String, bool), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let rel = sanitize(name);
    let full = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if full.is_file() {
        let bytes =
            fs::read(&full).map_err(|err| format!("No se pudo leer {}: {err}", full.display()))?;
        return Ok((rel, String::from_utf8_lossy(&bytes).into_owned(), false));
    }
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("No se pudo crear {}: {err}", parent.display()))?;
    }
    let title = rel
        .rsplit('/')
        .next()
        .unwrap_or(&rel)
        .trim_end_matches(".md")
        .to_string();
    let date = title.clone();
    let mut content = if template.is_empty() {
        String::new()
    } else {
        fs::read_to_string(root.join(template))
            .or_else(|_| fs::read_to_string(root.join("Templates/Daily.md")))
            .unwrap_or_default()
    };
    if content.trim().is_empty() {
        content = format!("# {title}\n\n");
    }
    content = content
        .replace("{{date}}", &date)
        .replace("{{title}}", &title)
        .replace("{{time}}", "");
    fs::write(&full, &content)
        .map_err(|err| format!("No se pudo crear {}: {err}", full.display()))?;
    Ok((rel, content, true))
}

fn create_note(root: Option<&Path>, name: &str) -> Result<(String, String), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let rel = unique_path(root, &sanitize(name));
    let full = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("No se pudo crear {}: {err}", parent.display()))?;
    }
    fs::write(&full, "").map_err(|err| format!("No se pudo crear {}: {err}", full.display()))?;
    Ok((rel, String::new()))
}

fn in_scope(path: &str, scope: Option<&str>) -> bool {
    let Some(scope) = scope.map(str::trim).filter(|scope| !scope.is_empty()) else {
        return true;
    };
    let prefix = format!("{}/", scope.trim_matches('/'));
    path.starts_with(&prefix)
}

fn search_notes(root: &Path, query: &str, scope: Option<&str>) -> Vec<SearchHit> {
    let query = query.trim();
    if query.is_empty() {
        return Vec::new();
    }
    let notes = scan(root);

    if let Some(tag) = query.strip_prefix('#') {
        let tag = tag.to_lowercase();
        return notes
            .into_iter()
            .filter(|note| in_scope(&note.path, scope))
            .filter(|note| note.tags.iter().any(|candidate| candidate == &tag))
            .take(50)
            .map(|note| SearchHit {
                path: note.path,
                title: note.title,
                line: 0,
                snippet: format!("#{tag}"),
            })
            .collect();
    }

    let needle = query.to_lowercase();
    let mut hits = Vec::new();
    for note in notes {
        if !in_scope(&note.path, scope) {
            continue;
        }
        let full = root.join(note.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        let Ok(bytes) = fs::read(&full) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let mut found = None;
        for (index, line) in text.lines().enumerate() {
            if line.to_lowercase().contains(&needle) {
                let snippet: String = line.trim().chars().take(160).collect();
                found = Some((index + 1, snippet));
                break;
            }
        }
        if found.is_none() && note.title.to_lowercase().contains(&needle) {
            found = Some((0, note.title.clone()));
        }
        if let Some((line, snippet)) = found {
            hits.push(SearchHit {
                path: note.path,
                title: note.title,
                line,
                snippet,
            });
        }
        if hits.len() >= 50 {
            break;
        }
    }
    hits
}

fn load_image(root: Option<&Path>, note: &str, src: &str) -> Result<Vec<u8>, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let src = src.trim();
    if src.starts_with("http://") || src.starts_with("https://") {
        let response = ureq::get(src)
            .config()
            .timeout_global(Some(std::time::Duration::from_secs(15)))
            .build()
            .call()
            .map_err(|err| format!("No se pudo descargar {src}: {err}"))?;
        let bytes = response
            .into_body()
            .read_to_vec()
            .map_err(|err| format!("No se pudo leer {src}: {err}"))?;
        if bytes.len() > 64 * 1024 * 1024 {
            return Err(format!("La imagen remota {src} es demasiado grande"));
        }
        return Ok(bytes);
    }
    if src.starts_with("data:") {
        return Err("Las imágenes data: no están soportadas".into());
    }
    let decoded = wikilink::decode(src);
    let decoded = decoded.trim_start_matches('/').replace('\\', "/");
    let note_dir = note.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
    let mut candidates = Vec::new();
    candidates.push(root.join(decoded.replace('/', std::path::MAIN_SEPARATOR_STR)));
    if !note_dir.is_empty() {
        candidates.push(
            root.join(note_dir)
                .join(decoded.replace('/', std::path::MAIN_SEPARATOR_STR)),
        );
    }
    for candidate in candidates {
        if candidate.is_file() {
            return read_image(&candidate);
        }
    }
    let base = Path::new(&decoded)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if !base.is_empty()
        && let Some(found) = find_file(root, base)
    {
        return read_image(&found);
    }
    Err(format!("No se encontró la imagen «{src}»"))
}

fn read_image(path: &Path) -> Result<Vec<u8>, String> {
    let size = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    if size > 64 * 1024 * 1024 {
        return Err(format!("La imagen {} es demasiado grande", path.display()));
    }
    fs::read(path).map_err(|err| format!("No se pudo leer {}: {err}", path.display()))
}

fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut dirs = Vec::new();
    for entry in entries.flatten() {
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if file_name.starts_with('.') || file_name == "node_modules" {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            dirs.push(entry.path());
        } else if kind.is_file() && file_name == name {
            return Some(entry.path());
        }
    }
    for dir in dirs {
        if let Some(found) = find_file(&dir, name) {
            return Some(found);
        }
    }
    None
}

fn rename_note(root: Option<&Path>, from: &str, to: &str) -> Result<String, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    if from.split('/').any(|part| part == ".." || part.is_empty()) {
        return Err("Ruta de nota inválida".into());
    }
    let to_rel = sanitize(to);
    if to_rel == from {
        return Ok(to_rel);
    }
    let from_full = root.join(from.replace('/', std::path::MAIN_SEPARATOR_STR));
    let to_full = root.join(to_rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if !from_full.is_file() {
        return Err(format!("No se encontró {}", from_full.display()));
    }
    if to_full.exists() {
        return Err(format!("Ya existe {}", to_full.display()));
    }
    if let Some(parent) = to_full.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("No se pudo crear {}: {err}", parent.display()))?;
    }
    fs::rename(&from_full, &to_full)
        .map_err(|err| format!("No se pudo renombrar {}: {err}", from_full.display()))?;
    rewrite_links(root, from, &to_rel)?;
    Ok(to_rel)
}

fn rename_folder(root: Option<&Path>, from: &str, to: &str) -> Result<String, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let from = from.trim().trim_matches('/');
    if from.is_empty() || from.split('/').any(|part| part == ".." || part.is_empty()) {
        return Err("Ruta de carpeta inválida".into());
    }
    let parent = from
        .rsplit_once('/')
        .map(|(parent, _)| parent)
        .unwrap_or("");
    let name = sanitize_folder_name(to)?;
    let to = if parent.is_empty() {
        name
    } else {
        format!("{parent}/{name}")
    };
    if to == from {
        return Ok(to);
    }
    let from_full = root.join(from.replace('/', std::path::MAIN_SEPARATOR_STR));
    let to_full = root.join(to.replace('/', std::path::MAIN_SEPARATOR_STR));
    if !from_full.is_dir() {
        return Err(format!("No se encontró la carpeta {}", from_full.display()));
    }
    if to_full.exists() {
        return Err(format!("Ya existe {}", to_full.display()));
    }
    fs::rename(&from_full, &to_full)
        .map_err(|err| format!("No se pudo renombrar {}: {err}", from_full.display()))?;
    rewrite_folder_links(root, from, &to)?;
    Ok(to)
}

fn sanitize_folder_name(name: &str) -> Result<String, String> {
    let name = name.trim().trim_matches('/');
    if name.is_empty()
        || name.contains('/')
        || name.contains('\\')
        || name == "."
        || name == ".."
        || name.starts_with('.')
    {
        return Err("Nombre de carpeta inválido".into());
    }
    let clean: String = name
        .chars()
        .map(|c| {
            if matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
                '-'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_matches('.').to_string();
    if clean.is_empty() {
        return Err("Nombre de carpeta inválido".into());
    }
    Ok(clean)
}

/// Rewrite wikilinks that point into the folder that was just renamed.
fn rewrite_folder_links(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let notes = scan(root);
    let prefix = format!("{to}/");
    let mut pairs = Vec::new();
    for note in &notes {
        if let Some(rest) = note.path.strip_prefix(&prefix) {
            pairs.push((format!("{from}/{rest}"), note.path.clone()));
        }
    }
    if pairs.is_empty() {
        return Ok(());
    }
    for note in notes {
        let full = root.join(note.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        let Ok(bytes) = fs::read(&full) else {
            continue;
        };
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        let mut changed = false;
        for (old_path, new_path) in &pairs {
            let old_path = old_path.trim_end_matches(".md");
            let new_path = new_path.trim_end_matches(".md");
            let old_stem = old_path.rsplit('/').next().unwrap_or(old_path);
            let new_stem = new_path.rsplit('/').next().unwrap_or(new_path);
            let (next, did) =
                wikilink::rewrite_targets(&text, old_path, old_stem, new_path, new_stem);
            if did {
                text = next;
                changed = true;
            }
        }
        if changed {
            fs::write(&full, text)
                .map_err(|err| format!("No se pudo actualizar {}: {err}", full.display()))?;
        }
    }
    Ok(())
}

fn duplicate_note(root: Option<&Path>, path: &str) -> Result<(), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    duplicate_relative(root, path).map(|_| ())
}

fn duplicate_board(root: Option<&Path>, path: &str) -> Result<(), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    duplicate_relative(root, path).map(|_| ())
}

fn duplicate_relative(root: &Path, rel: &str) -> Result<String, String> {
    let full = root.join(rel.replace('/', std::path::MAIN_SEPARATOR_STR));
    if !full.is_file() {
        return Err(format!("No se encontró {}", full.display()));
    }
    let (dir, file) = rel.rsplit_once('/').unwrap_or(("", rel));
    let (stem, ext) = match file.rsplit_once('.') {
        Some((stem, ext)) => (stem, format!(".{ext}")),
        None => (file, String::new()),
    };
    let mut index = 2;
    loop {
        let name = format!("{stem} {index}{ext}");
        let candidate = if dir.is_empty() {
            name
        } else {
            format!("{dir}/{name}")
        };
        let target = root.join(candidate.replace('/', std::path::MAIN_SEPARATOR_STR));
        if !target.exists() {
            fs::copy(&full, &target)
                .map_err(|err| format!("No se pudo duplicar {}: {err}", full.display()))?;
            return Ok(candidate);
        }
        index += 1;
    }
}

fn rewrite_links(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let old_path = from.trim_end_matches(".md").replace('\\', "/");
    let new_path = to.trim_end_matches(".md").replace('\\', "/");
    let old_stem = old_path.rsplit('/').next().unwrap_or(&old_path);
    let new_stem = new_path.rsplit('/').next().unwrap_or(&new_path);
    let notes = scan(root);
    for note in notes {
        let full = root.join(note.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        let Ok(bytes) = fs::read(&full) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let (rewritten, changed) =
            wikilink::rewrite_targets(&text, &old_path, old_stem, &new_path, new_stem);
        if changed {
            fs::write(&full, rewritten)
                .map_err(|err| format!("No se pudo actualizar {}: {err}", full.display()))?;
        }
    }
    Ok(())
}

fn trash_path(root: Option<&Path>, path: &str) -> Result<(), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    if path.split('/').any(|part| part == ".." || part.is_empty()) {
        return Err("Ruta inválida".into());
    }
    let full = root.join(path.replace('/', std::path::MAIN_SEPARATOR_STR));
    let meta = fs::symlink_metadata(&full)
        .map_err(|err| format!("No se pudo leer {}: {err}", full.display()))?;
    let folder = meta.is_dir();
    let name = full
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| "Ruta inválida".to_string())?;

    let trash = trash_dir(root);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_millis())
        .unwrap_or(0);
    let mut id = stamp.to_string();
    let mut index = 2;
    while trash.join(&id).exists() {
        id = format!("{stamp}-{index}");
        index += 1;
    }
    let slot = trash.join(&id);
    fs::create_dir_all(&slot).map_err(|err| format!("No se pudo crear la papelera: {err}"))?;
    let stored = slot.join(&name);
    if let Err(err) = fs::rename(&full, &stored) {
        // Rename may fail across devices or for read-only trees; copy then remove.
        if folder {
            copy_dir(&full, &stored)?;
            fs::remove_dir_all(&full)
                .map_err(|err| format!("No se pudo eliminar {}: {err}", full.display()))?;
        } else {
            fs::copy(&full, &stored)
                .map_err(|err| format!("No se pudo mover {}: {err}", full.display()))?;
            fs::remove_file(&full)
                .map_err(|err| format!("No se pudo eliminar {}: {err}", full.display()))?;
        }
        let _ = err;
    }

    let mut entries = read_trash(root);
    entries.push(TrashEntry {
        id,
        original: path.to_string(),
        folder,
        deleted_at: stamp as u64 / 1000,
    });
    write_trash(root, &entries)
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|err| format!("No se pudo crear {}: {err}", to.display()))?;
    for entry in fs::read_dir(from)
        .map_err(|err| format!("No se pudo leer {}: {err}", from.display()))?
        .flatten()
    {
        let source = entry.path();
        let target = to.join(entry.file_name());
        let kind = entry
            .file_type()
            .map_err(|err| format!("No se pudo leer {}: {err}", source.display()))?;
        if kind.is_dir() {
            copy_dir(&source, &target)?;
        } else if kind.is_file() {
            fs::copy(&source, &target)
                .map_err(|err| format!("No se pudo copiar {}: {err}", source.display()))?;
        }
    }
    Ok(())
}

fn trash_dir(root: &Path) -> PathBuf {
    root.join(".kyanote").join("trash")
}

fn trash_manifest(root: &Path) -> PathBuf {
    root.join(".kyanote").join("trash.json")
}

fn read_trash(root: &Path) -> Vec<TrashEntry> {
    fs::read(trash_manifest(root))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<TrashEntry>>(&bytes).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| trash_dir(root).join(&entry.id).exists())
        .collect()
}

fn write_trash(root: &Path, entries: &[TrashEntry]) -> Result<(), String> {
    let path = trash_manifest(root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("No se pudo crear {}: {err}", parent.display()))?;
    }
    let bytes = serde_json::to_vec_pretty(entries)
        .map_err(|err| format!("No se pudo guardar la papelera: {err}"))?;
    fs::write(&path, bytes).map_err(|err| format!("No se pudo guardar la papelera: {err}"))?;
    Ok(())
}

fn restore_trash(root: Option<&Path>, id: &str) -> Result<String, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let mut entries = read_trash(root);
    let Some(index) = entries.iter().position(|entry| entry.id == id) else {
        return Err("Ese elemento ya no está en la papelera".into());
    };
    let entry = entries[index].clone();
    let name = Path::new(&entry.original)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| "Ruta inválida".to_string())?;
    let source = trash_dir(root).join(&entry.id).join(&name);
    if !source.exists() {
        entries.remove(index);
        write_trash(root, &entries)?;
        return Err("El archivo ya no está en la papelera".into());
    }
    let target = root.join(entry.original.replace('/', std::path::MAIN_SEPARATOR_STR));
    if target.exists() {
        return Err(format!(
            "Ya existe {}; movelo o renombralo antes de restaurar",
            entry.original
        ));
    }
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("No se pudo crear {}: {err}", parent.display()))?;
    }
    if entry.folder {
        copy_dir(&source, &target)?;
        fs::remove_dir_all(&source)
            .map_err(|err| format!("No se pudo limpiar la papelera: {err}"))?;
    } else {
        fs::rename(&source, &target)
            .map_err(|err| format!("No se pudo restaurar {}: {err}", entry.original))?;
    }
    let slot = trash_dir(root).join(&entry.id);
    let _ = fs::remove_dir_all(slot);
    entries.remove(index);
    write_trash(root, &entries)?;
    Ok(entry.original)
}

fn empty_trash(root: Option<&Path>) -> Result<(), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let dir = trash_dir(root);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|err| format!("No se pudo vaciar la papelera: {err}"))?;
    }
    let _ = fs::remove_file(trash_manifest(root));
    Ok(())
}

fn sanitize(name: &str) -> String {
    let name = name.split('|').next().unwrap_or(name);
    let name = name.split('#').next().unwrap_or(name);
    let name = name.trim().trim_end_matches(".md").trim();
    let mut clean = String::new();
    for part in name.replace('\\', "/").split('/') {
        let part: String = part
            .chars()
            .map(|c| {
                if matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
                    '-'
                } else {
                    c
                }
            })
            .collect();
        let part = part.trim().trim_matches('.');
        if part.is_empty() || part == ".." {
            continue;
        }
        if !clean.is_empty() {
            clean.push('/');
        }
        clean.push_str(part);
    }
    if clean.is_empty() {
        clean.push_str("Sin título");
    }
    clean.push_str(".md");
    clean
}

fn unique_path(root: &Path, rel: &str) -> String {
    let (stem, ext) = match rel.rsplit_once('.') {
        Some((stem, ext)) => (stem, format!(".{ext}")),
        None => (rel, String::new()),
    };
    let mut candidate = format!("{stem}{ext}");
    let mut n = 2;
    while root
        .join(candidate.replace('/', std::path::MAIN_SEPARATOR_STR))
        .exists()
    {
        candidate = format!("{stem} {n}{ext}");
        n += 1;
    }
    candidate
}

fn scan_boards(root: &Path) -> Vec<String> {
    let mut boards = Vec::new();
    walk_boards(root, root, &mut boards);
    boards.sort_by_key(|name| name.to_lowercase());
    boards
}

fn walk_boards(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let legacy = dir == root.join("Boards");
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.')
            || matches!(
                name.as_str(),
                "node_modules" | "target" | "dist" | "build" | "out"
            )
        {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        let path = entry.path();
        if kind.is_dir() {
            walk_boards(root, &path, out);
            continue;
        }
        let lower = name.to_lowercase();
        if (lower.ends_with(".excalidraw") || (legacy && lower.ends_with(".json")))
            && let Ok(rel) = path.strip_prefix(root)
        {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Every folder in the vault, relative and with `/` separators. Empty folders are included so
/// the sidebar can show them and offer them as a parent for new folders or notes.
fn scan_dirs(root: &Path) -> Vec<String> {
    let mut dirs = Vec::new();
    walk_dirs(root, root, &mut dirs);
    dirs.sort_by_key(|name| name.to_lowercase());
    dirs
}

fn walk_dirs(root: &Path, dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.')
            || matches!(
                name.as_str(),
                "node_modules" | "target" | "dist" | "build" | "out"
            )
        {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if !kind.is_dir() {
            continue;
        }
        let path = entry.path();
        if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
        walk_dirs(root, &path, out);
    }
}

fn scan(root: &Path) -> Vec<NoteMeta> {
    let cached = read_index(root);
    let mut notes = Vec::new();
    let mut entries = Vec::new();
    let mut changed = false;
    walk(root, root, &cached, &mut notes, &mut entries, &mut changed);
    if changed || entries.len() != cached.len() {
        write_index(root, &entries);
    }
    notes.sort_by_key(|n| n.path.to_lowercase());
    notes
}

fn walk(
    root: &Path,
    dir: &Path,
    cached: &HashMap<String, CachedNote>,
    notes: &mut Vec<NoteMeta>,
    entries: &mut Vec<CachedNote>,
    changed: &mut bool,
) {
    let Ok(entries_iter) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries_iter.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.')
            || matches!(
                name.as_str(),
                "node_modules" | "target" | "dist" | "build" | "out"
            )
        {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        let path = entry.path();
        if kind.is_dir() {
            walk(root, &path, cached, notes, entries, changed);
            continue;
        }
        if !kind.is_file() || !name.to_lowercase().ends_with(".md") {
            continue;
        }
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let rel = rel.to_string_lossy().replace('\\', "/");
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let modified = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        let modified_ms = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0);
        let len = meta.len();
        if let Some(hit) = cached.get(&rel)
            && hit.modified == modified_ms
            && hit.len == len
        {
            notes.push(hit.note());
            entries.push(hit.clone());
            continue;
        }
        let Ok(bytes) = fs::read(&path) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes);
        let note = NoteMeta::from_text(rel.clone(), &text, modified);
        let cached = CachedNote {
            path: note.path.clone(),
            title: note.title.clone(),
            links: note.links.clone(),
            tags: note.tags.clone(),
            aliases: note.aliases.clone(),
            modified: modified_ms,
            len,
        };
        notes.push(note);
        entries.push(cached);
        *changed = true;
    }
}

fn index_path(root: &Path) -> PathBuf {
    root.join(".kyanote").join("index.json")
}

fn read_index(root: &Path) -> HashMap<String, CachedNote> {
    let Ok(bytes) = fs::read(index_path(root)) else {
        return HashMap::new();
    };
    let Ok(cache) = serde_json::from_slice::<IndexCache>(&bytes) else {
        return HashMap::new();
    };
    if cache.version != INDEX_VERSION {
        return HashMap::new();
    }
    cache
        .entries
        .into_iter()
        .map(|entry| (entry.path.clone(), entry))
        .collect()
}

fn write_index(root: &Path, entries: &[CachedNote]) {
    let path = index_path(root);
    let Some(parent) = path.parent() else {
        return;
    };
    if fs::create_dir_all(parent).is_err() {
        return;
    }
    let cache = IndexCache {
        version: INDEX_VERSION,
        entries: entries.to_vec(),
    };
    let Ok(bytes) = serde_json::to_vec(&cache) else {
        return;
    };
    let temp = parent.join("index.json.tmp");
    if fs::write(&temp, bytes).is_ok() {
        let _ = fs::rename(temp, path);
    }
}

#[derive(Clone, Debug)]
enum PdfEngine {
    Chrome(String),
    Wkhtmltopdf(String),
    WeasyPrint(String),
}

impl PdfEngine {
    fn label(&self) -> &str {
        match self {
            PdfEngine::Chrome(program)
            | PdfEngine::Wkhtmltopdf(program)
            | PdfEngine::WeasyPrint(program) => program,
        }
    }
}

fn pdf_engines() -> Vec<PdfEngine> {
    let mut out = Vec::new();
    for name in [
        "google-chrome-stable",
        "google-chrome",
        "chromium",
        "chromium-browser",
        "brave-browser",
        "microsoft-edge",
        "microsoft-edge-stable",
    ] {
        out.push(PdfEngine::Chrome(name.into()));
    }
    #[cfg(target_os = "macos")]
    for path in [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
        "/Applications/Chromium.app/Contents/MacOS/Chromium",
    ] {
        if Path::new(path).is_file() {
            out.push(PdfEngine::Chrome(path.into()));
        }
    }
    #[cfg(windows)]
    {
        let mut roots = Vec::new();
        for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
            if let Some(dir) = std::env::var_os(var) {
                roots.push(PathBuf::from(dir));
            }
        }
        for root in roots {
            for rel in [
                "Microsoft/Edge/Application/msedge.exe",
                "Google/Chrome/Application/chrome.exe",
                "BraveSoftware/Brave-Browser/Application/brave.exe",
            ] {
                let path = root.join(rel);
                if path.is_file() {
                    out.push(PdfEngine::Chrome(path.display().to_string()));
                }
            }
        }
    }
    out.push(PdfEngine::Wkhtmltopdf("wkhtmltopdf".into()));
    out.push(PdfEngine::WeasyPrint("weasyprint".into()));
    out
}

/// Whether a PDF converter is installed, so tests know what to expect without attempting a full
/// conversion.
#[cfg(test)]
pub(crate) fn pdf_engine_available() -> bool {
    pdf_engines().iter().any(|engine| {
        ProcessCommand::new(engine.label())
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    })
}

fn write_board_png(svg: &str, width: u32, height: u32, path: &Path) -> Result<(), String> {
    let mut options = usvg::Options {
        font_family: "sans-serif".into(),
        ..Default::default()
    };
    options.fontdb_mut().load_system_fonts();
    let tree = usvg::Tree::from_str(svg, &options)
        .map_err(|err| format!("No se pudo interpretar el SVG del board: {err}"))?;
    let mut pixmap = tiny_skia::Pixmap::new(width.max(1), height.max(1))
        .ok_or_else(|| "El board es demasiado grande para exportarlo".to_string())?;
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    pixmap
        .save_png(path)
        .map_err(|err| format!("No se pudo escribir {}: {err}", path.display()))
}

#[cfg(test)]
fn png_ok(path: &Path) -> bool {
    fs::read(path)
        .map(|bytes| bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]))
        .unwrap_or(false)
}

fn write_pdf(html: &str, path: &Path) -> Result<(), String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let temp = std::env::temp_dir().join(format!(
        "kyanote-export-{}-{stamp}.html",
        std::process::id()
    ));
    // Convert into a scratch PDF first: a failed engine must never destroy an existing file at
    // the path the user picked.
    let scratch =
        std::env::temp_dir().join(format!("kyanote-export-{}-{stamp}.pdf", std::process::id()));
    fs::write(&temp, html).map_err(|err| format!("No se pudo preparar el HTML: {err}"))?;
    let mut errors = Vec::new();
    for engine in pdf_engines() {
        let _ = fs::remove_file(&scratch);
        match run_pdf_engine(&engine, &temp, &scratch, stamp) {
            Ok(true) if pdf_ok(&scratch) => {
                let copied = fs::copy(&scratch, path)
                    .map(|_| ())
                    .map_err(|err| format!("No se pudo guardar {}: {err}", path.display()));
                let _ = fs::remove_file(&temp);
                let _ = fs::remove_file(&scratch);
                return copied;
            }
            Ok(_) => errors.push(format!("{} no generó el archivo", engine.label())),
            Err(err) => errors.push(format!("{}: {err}", engine.label())),
        }
    }
    let _ = fs::remove_file(&temp);
    let _ = fs::remove_file(&scratch);
    Err(format!(
        "No se pudo generar el PDF. Instalá Chrome/Chromium, wkhtmltopdf o weasyprint. ({})",
        errors.join("; ")
    ))
}

fn run_pdf_engine(
    engine: &PdfEngine,
    html: &Path,
    pdf: &Path,
    stamp: u128,
) -> Result<bool, String> {
    match engine {
        PdfEngine::Chrome(program) => {
            let profile =
                std::env::temp_dir().join(format!("kyanote-chrome-{}-{stamp}", std::process::id()));
            let mut command = ProcessCommand::new(program);
            command
                .arg("--headless=new")
                .arg("--disable-gpu")
                .arg("--no-sandbox")
                .arg("--no-first-run")
                .arg("--no-default-browser-check")
                .arg("--disable-extensions")
                .arg("--allow-file-access-from-files")
                .arg("--no-pdf-header-footer")
                .arg("--print-to-pdf-no-header")
                .arg(format!("--user-data-dir={}", profile.display()))
                .arg(format!("--print-to-pdf={}", pdf.display()))
                .arg(file_url(html));
            let result = run_with_timeout(command, 45);
            let _ = fs::remove_dir_all(&profile);
            result
        }
        PdfEngine::Wkhtmltopdf(program) => {
            let mut command = ProcessCommand::new(program);
            command.arg("--enable-local-file-access").arg(html).arg(pdf);
            run_with_timeout(command, 45)
        }
        PdfEngine::WeasyPrint(program) => {
            let mut command = ProcessCommand::new(program);
            command.arg(html).arg(pdf);
            run_with_timeout(command, 45)
        }
    }
}

fn run_with_timeout(mut command: ProcessCommand, seconds: u64) -> Result<bool, String> {
    command.stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = command
        .spawn()
        .map_err(|err| format!("no se pudo ejecutar ({err})"))?;
    let deadline = Instant::now() + Duration::from_secs(seconds);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.success()),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("agotó el tiempo de espera".into());
                }
                std::thread::sleep(Duration::from_millis(60));
            }
            Err(err) => return Err(err.to_string()),
        }
    }
}

fn pdf_ok(path: &Path) -> bool {
    fs::read(path)
        .map(|bytes| bytes.len() > 100 && bytes.starts_with(b"%PDF"))
        .unwrap_or(false)
}

fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file://");
    if !text.starts_with('/') {
        out.push('/');
    }
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'-' | b'_' | b'.' | b'~' | b':') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn create_folder(root: Option<&Path>, parent: &str, name: &str) -> Result<(), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let full = if parent.is_empty() {
        root.join(name)
    } else {
        root.join(parent.replace('/', std::path::MAIN_SEPARATOR_STR))
            .join(name)
    };
    if full.exists() {
        return Err(format!("Ya existe {}", full.display()));
    }
    fs::create_dir_all(&full).map_err(|err| format!("No se pudo crear {}: {err}", full.display()))
}

fn capture_note(root: Option<&Path>, name: &str, text: &str) -> Result<String, String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let mut relative = name.to_string();
    let mut full = root.join(relative.replace('/', std::path::MAIN_SEPARATOR_STR));
    if full.exists() {
        let stem = relative.trim_end_matches(".md").to_string();
        for n in 2.. {
            relative = format!("{stem}-{n}.md");
            full = root.join(relative.replace('/', std::path::MAIN_SEPARATOR_STR));
            if !full.exists() {
                break;
            }
        }
    }
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("No se pudo crear {}: {err}", parent.display()))?;
    }
    fs::write(&full, format!("{}\n", text.trim_end()))
        .map_err(|err| format!("No se pudo guardar {}: {err}", full.display()))?;
    Ok(relative)
}

fn replace_all(
    root: Option<&Path>,
    query: &str,
    replacement: &str,
    scope: Option<&str>,
) -> Result<(usize, Vec<String>), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let query = query.trim();
    if query.is_empty() {
        return Err("La búsqueda está vacía".into());
    }
    let notes = scan(root);
    let mut count = 0;
    let mut paths = Vec::new();
    for note in notes {
        if !in_scope(&note.path, scope) {
            continue;
        }
        let full = root.join(note.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        let Ok(bytes) = fs::read(&full) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let (next, found) = replace_text(&text, query, replacement);
        if found > 0 {
            snapshot_history(root, &note.path, &text, true);
            fs::write(&full, next)
                .map_err(|err| format!("No se pudo escribir {}: {err}", full.display()))?;
            count += found;
            paths.push(note.path);
        }
    }
    Ok((count, paths))
}

const MAX_BACKUPS: usize = 5;
const BACKUP_INTERVAL: u64 = 60 * 60;

fn backup_vault(root: &Path) -> Result<(PathBuf, usize), String> {
    backup_vault_with(root, false)
}

fn backup_vault_forced(root: &Path) -> Result<(PathBuf, usize), String> {
    backup_vault_with(root, true)
}

fn backup_vault_with(root: &Path, force: bool) -> Result<(PathBuf, usize), String> {
    let dir = root.join(".kyanote").join("backups");
    fs::create_dir_all(&dir).map_err(|err| format!("No se pudo crear {}: {err}", dir.display()))?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or(0);
    let last = dir.join(".last");
    if !force
        && let Ok(text) = fs::read_to_string(&last)
        && let Ok(previous) = text.trim().parse::<u64>()
        && now.saturating_sub(previous) < BACKUP_INTERVAL
    {
        return Ok((dir, 0));
    }
    let target = dir.join(now.to_string());
    fs::create_dir_all(&target)
        .map_err(|err| format!("No se pudo crear {}: {err}", target.display()))?;
    let mut count = 0;
    copy_backup_tree(root, root, &target, &mut count);
    if count == 0 {
        let _ = fs::remove_dir_all(&target);
        return Ok((dir, 0));
    }
    let _ = fs::write(&last, now.to_string());
    prune_backups(&dir);
    Ok((target, count))
}

fn copy_backup_tree(root: &Path, dir: &Path, target: &Path, count: &mut usize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.')
            || matches!(
                name.as_str(),
                "node_modules" | "target" | "dist" | "build" | "out"
            )
        {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        let path = entry.path();
        if kind.is_dir() {
            copy_backup_tree(root, &path, target, count);
            continue;
        }
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let to = target.join(rel);
        if let Some(parent) = to.parent()
            && fs::create_dir_all(parent).is_err()
        {
            continue;
        }
        if fs::copy(&path, &to).is_ok() {
            *count += 1;
        }
    }
}

fn prune_backups(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut folders: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_dir())
        .collect();
    if folders.len() <= MAX_BACKUPS {
        return;
    }
    folders.sort();
    let remove = folders.len() - MAX_BACKUPS;
    for path in folders.into_iter().take(remove) {
        let _ = fs::remove_dir_all(path);
    }
}

fn rename_tag(root: Option<&Path>, from: &str, to: &str) -> Result<(usize, Vec<String>), String> {
    let root = root.ok_or_else(|| "No hay un vault abierto".to_string())?;
    let from = from.trim().trim_start_matches('#');
    let to = to.trim().trim_start_matches('#');
    if from.is_empty() || to.is_empty() || from == to {
        return Ok((0, Vec::new()));
    }
    let notes = scan(root);
    let mut count = 0;
    let mut paths = Vec::new();
    for note in notes {
        let full = root.join(note.path.replace('/', std::path::MAIN_SEPARATOR_STR));
        let Ok(bytes) = fs::read(&full) else { continue };
        let text = String::from_utf8_lossy(&bytes);
        let (next, found) = rename_tag_text(&text, from, to);
        if found > 0 {
            snapshot_history(root, &note.path, &text, true);
            fs::write(&full, next)
                .map_err(|err| format!("No se pudo escribir {}: {err}", full.display()))?;
            count += found;
            paths.push(note.path);
        }
    }
    Ok((count, paths))
}

fn rename_tag_text(text: &str, from: &str, to: &str) -> (String, usize) {
    if from.is_empty() || from == to {
        return (text.to_string(), 0);
    }
    let mut out = String::with_capacity(text.len());
    let mut count = 0;
    let mut fence = false;
    let mut frontmatter = text.starts_with("---");
    let mut frontmatter_done = !frontmatter;
    let mut in_tags = false;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        let is_delimiter = trimmed.trim() == "---";
        if frontmatter && !frontmatter_done && is_delimiter {
            out.push_str(line);
            if index > 0 {
                frontmatter_done = true;
                frontmatter = false;
            }
            continue;
        }
        if frontmatter && !frontmatter_done {
            let lower = trimmed.to_lowercase();
            if lower.starts_with("tags:") || lower.starts_with("tag:") {
                in_tags = true;
                let colon = trimmed.find(':').unwrap_or(trimmed.len());
                let (next, found) = replace_tag_tokens(&trimmed[colon + 1..], from, to);
                out.push_str(&trimmed[..=colon]);
                out.push_str(&next);
                out.push_str(&line[trimmed.len()..]);
                count += found;
                continue;
            }
            if in_tags && trimmed.trim_start().starts_with("- ") {
                let indent = trimmed.len() - trimmed.trim_start().len();
                let value = trimmed.trim_start()[2..].trim();
                if value == from || value == format!("#{from}") {
                    out.push_str(&trimmed[..indent]);
                    out.push_str("- ");
                    if value.starts_with('#') {
                        out.push('#');
                        out.push_str(to);
                    } else {
                        out.push_str(to);
                    }
                    out.push_str(&line[trimmed.len()..]);
                    count += 1;
                    continue;
                }
            } else if in_tags && !trimmed.trim().is_empty() && !trimmed.starts_with(' ') {
                in_tags = false;
            }
            out.push_str(line);
            continue;
        }
        let starts_fence =
            trimmed.trim_start().starts_with("```") || trimmed.trim_start().starts_with("~~~");
        if starts_fence {
            fence = !fence;
            out.push_str(line);
            continue;
        }
        if fence {
            out.push_str(line);
            continue;
        }
        let (next, found) = replace_inline_tags(trimmed, from, to);
        out.push_str(&next);
        out.push_str(&line[trimmed.len()..]);
        count += found;
    }
    (out, count)
}

fn replace_tag_tokens(line: &str, from: &str, to: &str) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let mut count = 0;
    let mut token = String::new();
    fn flush(token: &mut String, out: &mut String, count: &mut usize, from: &str, to: &str) {
        let value = token.trim();
        let bare = value.trim_matches(['[', ']', '"', '\'', ',']);
        let matched = bare == from || bare == format!("#{from}");
        if matched {
            out.push_str(&token.replace(from, to));
            *count += 1;
        } else {
            out.push_str(token);
        }
        token.clear();
    }
    for ch in line.chars() {
        if ch == ',' {
            flush(&mut token, &mut out, &mut count, from, to);
            out.push(ch);
        } else {
            token.push(ch);
        }
    }
    flush(&mut token, &mut out, &mut count, from, to);
    (out, count)
}

fn replace_inline_tags(line: &str, from: &str, to: &str) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let mut count = 0;
    let mut i = 0;
    while i < line.len() {
        if line[i..].starts_with('#') && !line[..i].ends_with('\\') {
            let rest = &line[i + 1..];
            if let Some(after_tag) = rest.strip_prefix(from) {
                let after = after_tag.chars().next();
                let boundary = after
                    .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '-' || c == '/'));
                if boundary {
                    out.push('#');
                    out.push_str(to);
                    i += 1 + from.len();
                    count += 1;
                    continue;
                }
            }
        }
        let ch = line[i..].chars().next().expect("in bounds");
        out.push(ch);
        i += ch.len_utf8();
    }
    (out, count)
}

fn replace_text(text: &str, needle: &str, replacement: &str) -> (String, usize) {
    if needle.is_empty() {
        return (text.to_string(), 0);
    }
    let lower = text.to_lowercase();
    let needle_lower = needle.to_lowercase();
    if lower.len() != text.len() || needle_lower.len() != needle.len() {
        let count = text.match_indices(needle).count();
        return (text.replace(needle, replacement), count);
    }
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    let mut count = 0;
    for (at, _) in lower.match_indices(&needle_lower) {
        if at < last {
            continue;
        }
        out.push_str(&text[last..at]);
        out.push_str(replacement);
        last = at + needle.len();
        count += 1;
    }
    out.push_str(&text[last..]);
    (out, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    fn wait(io: &VaultIo) -> Event {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(event) = io.try_recv() {
                return event;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the vault worker sent no event");
    }

    fn wait_until(io: &VaultIo, mut ready: impl FnMut(&Event) -> bool) -> Event {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(event) = io.try_recv()
                && ready(&event)
            {
                return event;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the vault worker sent no matching event");
    }

    #[test]
    fn replaces_across_notes_case_insensitively_and_captures() {
        let dir = std::env::temp_dir().join(format!("kyanote-replace-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.md"), "hola hola\n").unwrap();
        fs::write(dir.join("b.md"), "HOLA\n").unwrap();

        let mut io = VaultIo::new();
        let wake: rune::Waker = Arc::new(|| {});
        io.spawn(wake);
        io.send(Command::OpenVault(dir.clone()));
        let _ = wait_until(&io, |event| matches!(event, Event::Vault { .. }));

        io.send(Command::ReplaceAll {
            query: "hola".into(),
            replacement: "chau".into(),
            scope: None,
        });
        match wait_until(&io, |event| matches!(event, Event::Replaced { .. })) {
            Event::Replaced { count, paths } => {
                assert_eq!(count, 3, "two in a.md plus one in b.md");
                assert_eq!(paths.len(), 2);
            }
            other => panic!("expected a replacement, got {other:?}"),
        }
        assert_eq!(fs::read_to_string(dir.join("a.md")).unwrap(), "chau chau\n");
        assert_eq!(fs::read_to_string(dir.join("b.md")).unwrap(), "chau\n");
        assert!(
            dir.join(".kyanote/history/a.md").is_dir(),
            "bulk replace snapshots the old note"
        );

        io.send(Command::Capture {
            name: "Capturas/Idea.md".into(),
            text: "Una idea rápida".into(),
        });
        match wait_until(&io, |event| matches!(event, Event::Captured { .. })) {
            Event::Captured { path } => {
                assert_eq!(path, "Capturas/Idea.md");
                let saved = fs::read_to_string(dir.join("Capturas/Idea.md")).unwrap();
                assert!(saved.contains("Una idea rápida"));
            }
            other => panic!("expected a capture, got {other:?}"),
        }

        drop(io);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scoped_replace_only_touches_the_folder() {
        let dir =
            std::env::temp_dir().join(format!("kyanote-scoped-replace-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Carpeta")).unwrap();
        fs::write(dir.join("Carpeta/a.md"), "hola\n").unwrap();
        fs::write(dir.join("b.md"), "hola\n").unwrap();

        let mut io = VaultIo::new();
        let wake: rune::Waker = Arc::new(|| {});
        io.spawn(wake);
        io.send(Command::OpenVault(dir.clone()));
        let _ = wait_until(&io, |event| matches!(event, Event::Vault { .. }));
        io.send(Command::ReplaceAll {
            query: "hola".into(),
            replacement: "chau".into(),
            scope: Some("Carpeta".into()),
        });
        match wait_until(&io, |event| matches!(event, Event::Replaced { .. })) {
            Event::Replaced { count, paths } => {
                assert_eq!(count, 1);
                assert_eq!(paths, ["Carpeta/a.md"]);
            }
            other => panic!("expected a replacement, got {other:?}"),
        }
        assert_eq!(
            fs::read_to_string(dir.join("Carpeta/a.md")).unwrap(),
            "chau\n"
        );
        assert_eq!(fs::read_to_string(dir.join("b.md")).unwrap(), "hola\n");
        drop(io);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn rename_folder_moves_notes_and_rewrites_links() {
        let dir =
            std::env::temp_dir().join(format!("kyanote-rename-folder-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Carpeta")).unwrap();
        fs::write(dir.join("Carpeta/Uno.md"), "# Uno\n").unwrap();
        fs::write(dir.join("Otra.md"), "Ver [[Carpeta/Uno]]\n").unwrap();

        let to = rename_folder(Some(&dir), "Carpeta", "Proyectos").unwrap();
        assert_eq!(to, "Proyectos");
        assert!(dir.join("Proyectos/Uno.md").is_file());
        assert!(!dir.join("Carpeta").exists());
        assert_eq!(
            fs::read_to_string(dir.join("Otra.md")).unwrap(),
            "Ver [[Proyectos/Uno]]\n"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn duplicate_relative_picks_a_free_name() {
        let dir = std::env::temp_dir().join(format!("kyanote-duplicate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("A.md"), "uno\n").unwrap();

        let first = duplicate_relative(&dir, "A.md").unwrap();
        let second = duplicate_relative(&dir, "A.md").unwrap();
        assert_eq!(first, "A 2.md");
        assert_eq!(second, "A 3.md");
        assert_eq!(fs::read_to_string(dir.join(&first)).unwrap(), "uno\n");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn board_png_export_writes_a_real_bitmap() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="60" viewBox="0 0 80 60"><rect width="80" height="60" fill="#112233"/><circle cx="40" cy="30" r="20" fill="#e06c75"/></svg>"##;
        let path =
            std::env::temp_dir().join(format!("kyanote-board-test-{}.png", std::process::id()));
        let _ = fs::remove_file(&path);
        if write_board_png(svg, 80, 60, &path).is_ok() {
            assert!(png_ok(&path), "the exported file is a PNG");
        }
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn backups_copy_notes_and_respect_the_interval() {
        let dir = std::env::temp_dir().join(format!("kyanote-backup-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Notas")).unwrap();
        fs::write(dir.join("Notas/A.md"), "# A\n").unwrap();
        fs::write(dir.join("Notas/foto.png"), [137, 80, 78, 71]).unwrap();
        fs::create_dir_all(dir.join("Boards")).unwrap();
        fs::write(dir.join("Boards/board.json"), "[]").unwrap();
        let (path, count) = backup_vault(&dir).unwrap();
        assert_eq!(count, 3);
        assert!(path.join("Notas/A.md").is_file());
        assert!(path.join("Notas/foto.png").is_file());
        assert!(path.join("Boards/board.json").is_file());
        let (_, again) = backup_vault(&dir).unwrap();
        assert_eq!(again, 0, "a recent backup is reused");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn renames_tags_inline_and_in_frontmatter() {
        let text = "---\ntags: [uno, dos]\n---\n# uno\n\nTexto #uno y #unos #dos.\n";
        let (next, count) = rename_tag_text(text, "uno", "final");
        assert_eq!(count, 2, "frontmatter and the standalone inline tag");
        assert!(next.contains("tags: [final, dos]"), "{next:?}");
        assert!(next.contains("# uno"), "headings are not tags");
        assert!(next.contains("Texto #final y #unos #dos."));
        let (again, none) = rename_tag_text(&next, "final", "final");
        assert_eq!(none, 0);
        assert_eq!(again, next);
    }

    #[test]
    fn scan_handles_a_large_vault_and_reuses_the_cache() {
        let dir = std::env::temp_dir().join(format!("kyanote-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for index in 0..300 {
            fs::write(
                dir.join(format!("Nota {index}.md")),
                format!("# Nota {index}\n\n#tag{index} [[Otra]]\n"),
            )
            .unwrap();
        }
        assert_eq!(scan(&dir).len(), 300);
        assert!(dir.join(".kyanote/index.json").is_file());
        assert_eq!(scan(&dir).len(), 300);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    #[ignore = "benchmark: creates 10k notes"]
    fn bench_scan_10k_notes() {
        let dir = std::env::temp_dir().join(format!("kyanote-bench-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for index in 0..10_000 {
            fs::write(
                dir.join(format!("Nota {index}.md")),
                format!(
                    "# Nota {index}\n\nContenido de prueba.\n\n#tag{} [[Otra]]\n",
                    index % 100
                ),
            )
            .unwrap();
        }
        let cold = Instant::now();
        assert_eq!(scan(&dir).len(), 10_000);
        let cold = cold.elapsed();
        let warm = Instant::now();
        assert_eq!(scan(&dir).len(), 10_000);
        let warm = warm.elapsed();
        eprintln!("scan 10k notes: cold {cold:?}, cached {warm:?}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_keeps_and_refreshes_the_index_cache() {
        let dir = std::env::temp_dir().join(format!("kyanote-index-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.md"), "# A\n\n#uno [[b]]\n").unwrap();
        let first = scan(&dir);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].tags, ["uno"]);
        assert!(dir.join(".kyanote/index.json").is_file());
        std::thread::sleep(Duration::from_millis(10));
        fs::write(dir.join("a.md"), "# A\n\n#dos [[c]]\n").unwrap();
        let second = scan(&dir);
        assert_eq!(second[0].tags, ["dos"]);
        assert_eq!(second[0].links, ["c"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn worker_indexes_reads_writes_creates_and_deletes() {
        let dir = std::env::temp_dir().join(format!("kyanote-vault-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.md"), "# A\n\n[[b]]").unwrap();

        let mut io = VaultIo::new();
        let wake: rune::Waker = Arc::new(|| {});
        io.spawn(wake);

        io.send(Command::OpenVault(dir.clone()));
        match wait(&io) {
            Event::Vault { notes, .. } => {
                assert_eq!(notes.len(), 1);
                assert_eq!(notes[0].links, ["b"]);
            }
            other => panic!("expected a vault, got {other:?}"),
        }

        io.send(Command::Read {
            path: "a.md".into(),
            req: 1,
        });
        match wait(&io) {
            Event::Opened {
                text, req, created, ..
            } => {
                assert_eq!(req, 1);
                assert!(!created);
                assert!(text.starts_with("# A"));
            }
            other => panic!("expected an opened note, got {other:?}"),
        }

        io.send(Command::Create {
            name: "Nueva".into(),
            req: 2,
        });
        let created_path = match wait(&io) {
            Event::Opened {
                path, created, req, ..
            } => {
                assert!(created);
                assert_eq!(req, 2);
                assert_eq!(path, "Nueva.md");
                path
            }
            other => panic!("expected a created note, got {other:?}"),
        };
        assert!(dir.join(&created_path).exists());

        io.send(Command::Write {
            path: "a.md".into(),
            text: "# B\n\n[[c]]".into(),
            rev: 7,
        });
        match wait_until(&io, |event| matches!(event, Event::Saved { .. })) {
            Event::Saved { links, rev, path } => {
                assert_eq!(path, "a.md");
                assert_eq!(rev, 7);
                assert_eq!(links, ["c"]);
            }
            other => panic!("expected a save, got {other:?}"),
        }
        assert_eq!(
            fs::read_to_string(dir.join("a.md")).unwrap(),
            "# B\n\n[[c]]"
        );

        io.send(Command::Delete {
            path: "a.md".into(),
        });
        match wait_until(&io, |event| matches!(event, Event::Deleted { .. })) {
            Event::Deleted { path } => assert_eq!(path, "a.md"),
            other => panic!("expected a delete, got {other:?}"),
        }
        assert!(!dir.join("a.md").exists());

        drop(io);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod search_tests {
    use super::*;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    fn wait(io: &VaultIo) -> Event {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(event) = io.try_recv() {
                return event;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the vault worker sent no event");
    }

    fn wait_until(io: &VaultIo, mut ready: impl FnMut(&Event) -> bool) -> Event {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(event) = io.try_recv()
                && ready(&event)
            {
                return event;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the vault worker sent no matching event");
    }

    #[test]
    fn searches_text_and_tags() {
        let dir = std::env::temp_dir().join(format!("kyanote-search-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Uno.md"), "# Uno\n\nhola mundo #idea\n").unwrap();
        fs::write(dir.join("Dos.md"), "# Dos\n\nnada\n").unwrap();

        let mut io = VaultIo::new();
        io.spawn(Arc::new(|| {}));
        io.send(Command::OpenVault(dir.clone()));
        let _ = wait(&io);

        io.send(Command::Search {
            query: "hola".into(),
            req: 1,
            scope: None,
        });
        match wait_until(&io, |event| matches!(event, Event::SearchResults { .. })) {
            Event::SearchResults { req, hits } => {
                assert_eq!(req, 1);
                assert_eq!(hits.len(), 1);
                assert_eq!(hits[0].path, "Uno.md");
                assert!(hits[0].snippet.contains("hola"));
            }
            other => panic!("expected search results, got {other:?}"),
        }

        io.send(Command::Search {
            query: "#idea".into(),
            req: 2,
            scope: None,
        });
        match wait_until(&io, |event| matches!(event, Event::SearchResults { .. })) {
            Event::SearchResults { hits, .. } => {
                assert_eq!(hits.len(), 1);
                assert_eq!(hits[0].path, "Uno.md");
            }
            other => panic!("expected tag results, got {other:?}"),
        }

        drop(io);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod watcher_tests {
    use super::*;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    #[test]
    fn external_files_trigger_a_rescan() {
        let dir = std::env::temp_dir().join(format!("kyanote-watch-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let mut io = VaultIo::new();
        io.spawn(Arc::new(|| {}));
        io.send(Command::OpenVault(dir.clone()));
        fs::write(dir.join("Externa.md"), "# Externa\n").unwrap();

        let start = Instant::now();
        let mut seen = false;
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(Event::Vault { notes, .. }) = io.try_recv()
                && notes.iter().any(|note| note.path == "Externa.md")
            {
                seen = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(seen, "the watcher reports a file created outside Kyanote");

        drop(io);
        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod import_tests {
    use super::*;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    #[test]
    fn dropped_files_are_copied_and_linked() {
        let dir = std::env::temp_dir().join(format!("kyanote-import-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let external =
            std::env::temp_dir().join(format!("kyanote-drop-{}.png", std::process::id()));
        fs::write(&external, [137u8, 80, 78, 71]).unwrap();

        let mut io = VaultIo::new();
        io.spawn(Arc::new(|| {}));
        io.send(Command::OpenVault(dir.clone()));
        io.send(Command::ImportFiles {
            paths: vec![external.clone()],
            dir: "Notas".into(),
        });

        let start = Instant::now();
        let mut link = None;
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(Event::Imported { links }) = io.try_recv() {
                link = links.first().cloned();
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let link = link.expect("the import lands");
        assert!(link.starts_with("![[Notas/"), "{link}");
        assert!(
            dir.join("Notas")
                .join(link.trim_start_matches("![[Notas/").trim_end_matches("]]"))
                .exists()
        );

        drop(io);
        let _ = fs::remove_file(external);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn images_are_copied_next_to_the_note_with_alt_text() {
        let dir = std::env::temp_dir().join(format!("kyanote-image-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let external =
            std::env::temp_dir().join(format!("kyanote-photo-{}.png", std::process::id()));
        fs::write(&external, [137u8, 80, 78, 71]).unwrap();

        let mut io = VaultIo::new();
        io.spawn(Arc::new(|| {}));
        io.send(Command::OpenVault(dir.clone()));
        io.send(Command::ImportImage {
            path: external.clone(),
            dir: "Notas".into(),
            alt: "Team photo".into(),
        });

        let start = Instant::now();
        let mut markdown = None;
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(Event::ImageImported { markdown: value }) = io.try_recv() {
                markdown = Some(value);
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let markdown = markdown.expect("the image import lands");
        assert!(markdown.starts_with("![[Notas/"), "{markdown}");
        assert!(markdown.ends_with("|Team photo]]"), "{markdown}");
        let name = markdown
            .trim_start_matches("![[Notas/")
            .split('|')
            .next()
            .unwrap();
        assert!(dir.join("Notas").join(name).is_file());

        // Importing the same file again must not overwrite the first copy.
        io.send(Command::ImportImage {
            path: external.clone(),
            dir: "Notas".into(),
            alt: String::new(),
        });
        let start = Instant::now();
        let mut second = None;
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(Event::ImageImported { markdown: value }) = io.try_recv() {
                second = Some(value);
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let second = second.expect("the second import lands");
        assert_ne!(second, markdown);
        assert!(second.contains(" 2.png]]"), "{second}");

        drop(io);
        let _ = fs::remove_file(external);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn clipboard_images_are_saved_next_to_the_note() {
        let dir = std::env::temp_dir().join(format!("kyanote-paste-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        let mut io = VaultIo::new();
        io.spawn(Arc::new(|| {}));
        io.send(Command::OpenVault(dir.clone()));
        io.send(Command::ImportClipboardImage {
            png: vec![137, 80, 78, 71],
            dir: "Notas".into(),
            alt: String::new(),
        });

        let start = Instant::now();
        let mut markdown = None;
        while start.elapsed() < Duration::from_secs(6) {
            if let Some(Event::ImageImported { markdown: value }) = io.try_recv() {
                markdown = Some(value);
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let markdown = markdown.expect("the clipboard image lands");
        assert!(markdown.starts_with("![[Notas/pasted-"), "{markdown}");
        assert!(markdown.ends_with(".png]]"), "{markdown}");
        let name = markdown
            .trim_start_matches("![[Notas/")
            .trim_end_matches("]]");
        assert!(dir.join("Notas").join(name).is_file());

        drop(io);
        let _ = fs::remove_dir_all(&dir);
    }
}
