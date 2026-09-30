pub mod ui;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::stdout;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::ascii::render_and_export;
use crate::checksum::compute_checksum;
use crate::compressor::run_compression_batch;
use crate::converter::run_conversion_batch;
use crate::inspector::inspect_file;
use crate::progress::ProgressReporter;
use crate::types::{
    AsciiCharset, AsciiOptions, ChecksumAlgorithm, CompressionOptions, ConversionOptions,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    FilePicker,
    OperationSelect,
    FormatInput,
    QualityInput,
    CompressionLevelInput,
    AsciiConfig,
    ChecksumConfig,
    Running,
    Result,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    Convert,
    Compress,
    Ascii,
    Inspect,
    Checksum,
}

pub struct AppState {
    pub step: Step,

    pub current_dir: PathBuf,
    pub dir_entries: Vec<PathBuf>,
    pub explorer_cursor: usize,
    pub scroll_offset: usize,
    pub selected_file: Option<PathBuf>,

    pub operations: Vec<Operation>,
    pub operation_cursor: usize,

    pub target_format: String,
    pub quality: u8,
    pub compression_level: u8,
    pub ascii_charset: AsciiCharset,
    pub ascii_colored: bool,
    pub ascii_width: u32,
    pub checksum_algo: ChecksumAlgorithm,

    pub text_input: String,

    pub result_log: Vec<String>,
    pub ascii_preview: String,
    pub inspector_text: String,

    pub should_quit: bool,
    pub status_message: String,
}

impl AppState {
    pub fn new() -> Result<Self> {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let mut state = Self {
            step: Step::FilePicker,

            current_dir,
            dir_entries: Vec::new(),
            explorer_cursor: 0,
            scroll_offset: 0,
            selected_file: None,

            operations: vec![
                Operation::Convert,
                Operation::Compress,
                Operation::Ascii,
                Operation::Inspect,
                Operation::Checksum,
            ],
            operation_cursor: 0,

            target_format: String::new(),
            quality: 85,
            compression_level: 6,
            ascii_charset: AsciiCharset::Standard,
            ascii_colored: true,
            ascii_width: 80,
            checksum_algo: ChecksumAlgorithm::Sha256,

            text_input: String::new(),

            result_log: Vec::new(),
            ascii_preview: String::new(),
            inspector_text: String::new(),

            should_quit: false,
            status_message: "Select a file to get started. Enter=open dir, Space=select file.".to_string(),
        };
        state.refresh_dir();
        Ok(state)
    }

    pub fn refresh_dir(&mut self) {
        self.dir_entries.clear();
        if let Ok(entries) = std::fs::read_dir(&self.current_dir) {
            let mut list: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
            list.sort_by(|a, b| {
                let a_dir = a.is_dir();
                let b_dir = b.is_dir();
                if a_dir == b_dir {
                    a.file_name().cmp(&b.file_name())
                } else if a_dir {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            });
            self.dir_entries = list;
        }
        self.explorer_cursor = self.explorer_cursor.min(self.dir_entries.len().saturating_sub(1));
    }

    fn current_entry(&self) -> Option<&PathBuf> {
        self.dir_entries.get(self.explorer_cursor)
    }

    pub fn current_operation(&self) -> &Operation {
        &self.operations[self.operation_cursor]
    }

    fn default_format_for_file(&self, path: &PathBuf) -> String {
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        match ext.as_str() {
            "jpg" | "jpeg" | "jfif" => "png".to_string(),
            "png" => "jpg".to_string(),
            "webp" => "jpg".to_string(),
            "svg" => "png".to_string(),
            "bmp" => "png".to_string(),
            "mp4" => "mp3".to_string(),
            "mkv" => "mp4".to_string(),
            "avi" => "mp4".to_string(),
            "mov" => "mp4".to_string(),
            "wav" => "mp3".to_string(),
            "flac" => "mp3".to_string(),
            "mp3" => "wav".to_string(),
            "ogg" => "mp3".to_string(),
            "aac" => "mp3".to_string(),
            "gif" => "mp4".to_string(),
            "txt" => "pdf".to_string(),
            "md" => "pdf".to_string(),
            "html" | "htm" => "pdf".to_string(),
            "docx" => "pdf".to_string(),
            "epub" => "pdf".to_string(),
            "pdf" => "docx".to_string(),
            _ => "pdf".to_string(),
        }
    }

    pub fn execute_operation(&mut self) {
        let file = match &self.selected_file {
            Some(f) => f.clone(),
            None => return,
        };

        let reporter = ProgressReporter::new_silent(std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0));

        match self.current_operation() {
            Operation::Convert => {
                let options = ConversionOptions {
                    target_format: self.target_format.clone(),
                    quality: self.quality,
                    output_dir: None,
                    overwrite: true,
                };
                let start = Instant::now();
                let results = run_conversion_batch(&[file.clone()], &options, &reporter);
                let elapsed = start.elapsed().as_millis();

                for r in results {
                    if r.success {
                        let out = r.output_path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
                        self.result_log.push(format!("[OK] Converted in {} ms", elapsed));
                        self.result_log.push(format!("Output: {}", out));
                        if r.output_path.is_some() {
                            let orig_kb = r.original_size as f64 / 1024.0;
                            let res_kb = r.result_size.unwrap_or(0) as f64 / 1024.0;
                            self.result_log.push(format!("Size: {:.1} KB -> {:.1} KB", orig_kb, res_kb));
                        }
                    } else {
                        self.result_log.push(format!("[ERROR] {}", r.message));
                    }
                }
            }

            Operation::Compress => {
                let options = CompressionOptions {
                    level: self.compression_level,
                    quality: self.quality,
                    output_dir: None,
                    overwrite: true,
                };
                let start = Instant::now();
                let results = run_compression_batch(&[file.clone()], &options, &reporter);
                let elapsed = start.elapsed().as_millis();

                for r in results {
                    if r.success {
                        let orig_kb = r.original_size as f64 / 1024.0;
                        let res_kb = r.result_size.unwrap_or(0) as f64 / 1024.0;
                        let savings = if orig_kb > 0.0 { ((orig_kb - res_kb) / orig_kb) * 100.0 } else { 0.0 };
                        self.result_log.push(format!("[OK] Compressed in {} ms", elapsed));
                        self.result_log.push(format!("Size: {:.1} KB -> {:.1} KB ({:.1}% reduction)", orig_kb, res_kb, savings));
                        if let Some(out) = r.output_path.as_ref() {
                            self.result_log.push(format!("Output: {}", out.display()));
                        }
                    } else {
                        self.result_log.push(format!("[ERROR] {}", r.message));
                    }
                }
            }

            Operation::Ascii => {
                let opts = AsciiOptions {
                    width: Some(self.ascii_width),
                    charset: self.ascii_charset,
                    colored: self.ascii_colored,
                    invert: false,
                    export_path: None,
                    font_aspect_ratio: 0.5,
                };
                match render_and_export(&file, &opts) {
                    Ok(out) => {
                        self.ascii_preview = out.text.clone();
                        self.result_log.push(format!("[OK] ASCII art rendered at {} cols x {} rows", out.width, out.height));
                        let export_path = file.with_extension("ascii.txt");
                        let mut export_opts = opts.clone();
                        export_opts.colored = false;
                        export_opts.export_path = Some(export_path.clone());
                        let _ = render_and_export(&file, &export_opts);
                        self.result_log.push(format!("Exported plain text to: {}", export_path.display()));
                    }
                    Err(e) => {
                        self.result_log.push(format!("[ERROR] {}", e));
                    }
                }
            }

            Operation::Inspect => {
                match inspect_file(&file) {
                    Ok(meta) => {
                        self.inspector_text = format!(
                            "File: {}\nSize: {} ({} bytes)\nMIME: {}\nExtension: {}{}{}{}{}",
                            meta.file_name,
                            meta.human_size,
                            meta.file_size_bytes,
                            meta.mime_type,
                            meta.extension,
                            meta.image_info.as_ref().map(|s| format!("\nImage: {}", s)).unwrap_or_default(),
                            meta.pdf_info.as_ref().map(|s| format!("\nPDF: {}", s)).unwrap_or_default(),
                            meta.archive_info.as_ref().map(|s| format!("\nArchive: {}", s)).unwrap_or_default(),
                            if !meta.media_streams.is_empty() {
                                let streams: Vec<String> = meta.media_streams.iter().enumerate()
                                    .map(|(i, s)| format!("\n  [{}] {}: {}", i, s.stream_type, s.codec))
                                    .collect();
                                format!("\nStreams:{}", streams.join(""))
                            } else {
                                String::new()
                            }
                        );
                        self.result_log.push("[OK] Metadata extracted.".to_string());
                    }
                    Err(e) => {
                        self.result_log.push(format!("[ERROR] {}", e));
                    }
                }
            }

            Operation::Checksum => {
                match compute_checksum(&file, self.checksum_algo, Some(&reporter)) {
                    Ok(res) => {
                        self.result_log.push(format!("[OK] {:?}", res.algorithm));
                        self.result_log.push(res.hash.clone());
                        self.result_log.push(format!("Bytes hashed: {}", res.bytes_read));
                    }
                    Err(e) => {
                        self.result_log.push(format!("[ERROR] {}", e));
                    }
                }
            }
        }

        self.step = Step::Result;
    }

    pub fn refresh_ascii_preview(&mut self) {
        let file = match &self.selected_file {
            Some(f) => f.clone(),
            None => return,
        };
        let ext = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp" | "gif") {
            return;
        }
        let opts = AsciiOptions {
            width: Some(self.ascii_width),
            charset: self.ascii_charset,
            colored: false,
            invert: false,
            export_path: None,
            font_aspect_ratio: 0.5,
        };
        if let Ok(out) = render_and_export(&file, &opts) {
            self.ascii_preview = out.text;
        }
    }
}

pub fn run_tui() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut state = AppState::new()?;

    while !state.should_quit {
        terminal.draw(|f| ui::draw(f, &mut state))?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(&mut state, key.code);
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

fn handle_key(state: &mut AppState, code: KeyCode) {
    match state.step.clone() {
        Step::FilePicker => handle_file_picker(state, code),
        Step::OperationSelect => handle_operation_select(state, code),
        Step::FormatInput => handle_format_input(state, code),
        Step::QualityInput => handle_quality_input(state, code),
        Step::CompressionLevelInput => handle_compression_input(state, code),
        Step::AsciiConfig => handle_ascii_config(state, code),
        Step::ChecksumConfig => handle_checksum_config(state, code),
        Step::Running => {}
        Step::Result => handle_result(state, code),
    }
}

fn handle_file_picker(state: &mut AppState, code: KeyCode) {
    let visible_rows = 20usize;
    match code {
        KeyCode::Char('q') => state.should_quit = true,
        KeyCode::Up => {
            if state.explorer_cursor > 0 {
                state.explorer_cursor -= 1;
                if state.explorer_cursor < state.scroll_offset {
                    state.scroll_offset = state.explorer_cursor;
                }
            }
        }
        KeyCode::Down => {
            if state.explorer_cursor + 1 < state.dir_entries.len() {
                state.explorer_cursor += 1;
                if state.explorer_cursor >= state.scroll_offset + visible_rows {
                    state.scroll_offset += 1;
                }
            }
        }
        KeyCode::Enter => {
            if let Some(entry) = state.dir_entries.get(state.explorer_cursor).cloned() {
                if entry.is_dir() {
                    state.current_dir = entry;
                    state.explorer_cursor = 0;
                    state.scroll_offset = 0;
                    state.refresh_dir();
                    state.status_message = format!("{}", state.current_dir.display());
                } else {
                    state.selected_file = Some(entry.clone());
                    state.operation_cursor = 0;
                    state.step = Step::OperationSelect;
                    state.status_message = format!("Selected: {}", entry.file_name().unwrap_or_default().to_string_lossy());
                }
            }
        }
        KeyCode::Backspace => {
            if let Some(parent) = state.current_dir.parent() {
                state.current_dir = parent.to_path_buf();
                state.explorer_cursor = 0;
                state.scroll_offset = 0;
                state.refresh_dir();
                state.status_message = format!("{}", state.current_dir.display());
            }
        }
        _ => {}
    }
}

fn handle_operation_select(state: &mut AppState, code: KeyCode) {
    match code {
        KeyCode::Char('q') | KeyCode::Esc => {
            state.step = Step::FilePicker;
            state.selected_file = None;
            state.status_message = "Returned to file picker.".to_string();
        }
        KeyCode::Up => {
            if state.operation_cursor > 0 {
                state.operation_cursor -= 1;
            }
        }
        KeyCode::Down => {
            if state.operation_cursor + 1 < state.operations.len() {
                state.operation_cursor += 1;
            }
        }
        KeyCode::Enter => {
            let file = state.selected_file.clone().unwrap_or_default();
            match state.current_operation().clone() {
                Operation::Convert => {
                    state.target_format = state.default_format_for_file(&file);
                    state.text_input = state.target_format.clone();
                    state.step = Step::FormatInput;
                    state.status_message = "Type the target format (e.g. mp3, jpg, pdf). Enter to confirm.".to_string();
                }
                Operation::Compress => {
                    state.text_input = state.quality.to_string();
                    state.step = Step::QualityInput;
                    state.status_message = "Set quality (1-100). Up/Down or type value. Enter to confirm.".to_string();
                }
                Operation::Ascii => {
                    state.ascii_width = 80;
                    state.step = Step::AsciiConfig;
                    state.refresh_ascii_preview();
                    state.status_message = "+/- resize width, C=charset, M=color mode, Enter=render & export, Esc=back".to_string();
                }
                Operation::Inspect => {
                    state.step = Step::Running;
                    state.execute_operation();
                }
                Operation::Checksum => {
                    state.step = Step::ChecksumConfig;
                    state.status_message = "Select checksum algorithm. Up/Down, Enter to confirm.".to_string();
                }
            }
        }
        _ => {}
    }
}

fn handle_format_input(state: &mut AppState, code: KeyCode) {
    match code {
        KeyCode::Esc => {
            state.step = Step::OperationSelect;
            state.status_message = "Choose an operation.".to_string();
        }
        KeyCode::Enter => {
            let fmt = state.text_input.trim().trim_start_matches('.').to_lowercase();
            if !fmt.is_empty() {
                state.target_format = fmt;
                state.text_input = state.quality.to_string();
                state.step = Step::QualityInput;
                state.status_message = "Set quality (1-100). Up/Down or type value. Enter to confirm.".to_string();
            }
        }
        KeyCode::Backspace => {
            state.text_input.pop();
        }
        KeyCode::Char(c) => {
            if c.is_alphanumeric() || c == '.' {
                state.text_input.push(c);
            }
        }
        _ => {}
    }
}

fn handle_quality_input(state: &mut AppState, code: KeyCode) {
    match code {
        KeyCode::Esc => {
            state.step = Step::OperationSelect;
            state.status_message = "Choose an operation.".to_string();
        }
        KeyCode::Up => {
            if state.quality < 100 {
                state.quality = (state.quality + 5).min(100);
                state.text_input = state.quality.to_string();
            }
        }
        KeyCode::Down => {
            if state.quality > 5 {
                state.quality = state.quality.saturating_sub(5).max(1);
                state.text_input = state.quality.to_string();
            }
        }
        KeyCode::Enter => {
            if let Ok(q) = state.text_input.trim().parse::<u8>() {
                state.quality = q.clamp(1, 100);
            }
            match state.current_operation().clone() {
                Operation::Compress => {
                    state.step = Step::CompressionLevelInput;
                    state.text_input = state.compression_level.to_string();
                    state.status_message = "Set compression level (1-9). Up/Down or type. Enter to confirm.".to_string();
                }
                _ => {
                    state.step = Step::Running;
                    state.result_log.clear();
                    state.execute_operation();
                }
            }
        }
        KeyCode::Backspace => {
            state.text_input.pop();
        }
        KeyCode::Char(c) if c.is_ascii_digit() => {
            if state.text_input.len() < 3 {
                state.text_input.push(c);
            }
        }
        _ => {}
    }
}

fn handle_compression_input(state: &mut AppState, code: KeyCode) {
    match code {
        KeyCode::Esc => {
            state.step = Step::OperationSelect;
            state.status_message = "Choose an operation.".to_string();
        }
        KeyCode::Up => {
            state.compression_level = (state.compression_level + 1).min(9);
            state.text_input = state.compression_level.to_string();
        }
        KeyCode::Down => {
            state.compression_level = state.compression_level.saturating_sub(1).max(1);
            state.text_input = state.compression_level.to_string();
        }
        KeyCode::Enter => {
            if let Ok(l) = state.text_input.trim().parse::<u8>() {
                state.compression_level = l.clamp(1, 9);
            }
            state.step = Step::Running;
            state.result_log.clear();
            state.execute_operation();
        }
        KeyCode::Backspace => {
            state.text_input.pop();
        }
        KeyCode::Char(c) if c.is_ascii_digit() => {
            if state.text_input.len() < 1 {
                state.text_input.push(c);
            }
        }
        _ => {}
    }
}

fn handle_ascii_config(state: &mut AppState, code: KeyCode) {
    match code {
        KeyCode::Esc => {
            state.step = Step::OperationSelect;
            state.status_message = "Choose an operation.".to_string();
        }
        KeyCode::Char('+') | KeyCode::Right => {
            state.ascii_width = (state.ascii_width + 4).min(220);
            state.refresh_ascii_preview();
            state.status_message = format!("+/- resize width (current: {}), C=charset, M=color, Enter=export", state.ascii_width);
        }
        KeyCode::Char('-') | KeyCode::Left => {
            state.ascii_width = state.ascii_width.saturating_sub(4).max(20);
            state.refresh_ascii_preview();
            state.status_message = format!("+/- resize width (current: {}), C=charset, M=color, Enter=export", state.ascii_width);
        }
        KeyCode::Char('c') | KeyCode::Char('C') => {
            state.ascii_charset = match state.ascii_charset {
                AsciiCharset::Standard => AsciiCharset::Dense,
                AsciiCharset::Dense => AsciiCharset::Detailed,
                AsciiCharset::Detailed => AsciiCharset::Blocks,
                AsciiCharset::Blocks => AsciiCharset::Braille,
                AsciiCharset::Braille => AsciiCharset::Numeric,
                AsciiCharset::Numeric => AsciiCharset::Minimal,
                AsciiCharset::Minimal => AsciiCharset::Standard,
            };
            state.refresh_ascii_preview();
        }
        KeyCode::Char('m') | KeyCode::Char('M') => {
            state.ascii_colored = !state.ascii_colored;
            state.refresh_ascii_preview();
        }
        KeyCode::Char('i') | KeyCode::Char('I') => {
            state.ascii_width = 80;
            state.refresh_ascii_preview();
            state.status_message = format!("Reset to 80 cols. +/- resize (current: {})", state.ascii_width);
        }
        KeyCode::Enter => {
            state.step = Step::Running;
            state.result_log.clear();
            state.execute_operation();
        }
        _ => {}
    }
}

fn handle_checksum_config(state: &mut AppState, code: KeyCode) {
    let algos = [
        ChecksumAlgorithm::Sha256,
        ChecksumAlgorithm::Sha512,
        ChecksumAlgorithm::Sha1,
        ChecksumAlgorithm::Md5,
    ];
    let cur_idx = algos.iter().position(|a| *a == state.checksum_algo).unwrap_or(0);

    match code {
        KeyCode::Esc => {
            state.step = Step::OperationSelect;
            state.status_message = "Choose an operation.".to_string();
        }
        KeyCode::Up => {
            let idx = if cur_idx == 0 { algos.len() - 1 } else { cur_idx - 1 };
            state.checksum_algo = algos[idx];
        }
        KeyCode::Down => {
            state.checksum_algo = algos[(cur_idx + 1) % algos.len()];
        }
        KeyCode::Enter => {
            state.step = Step::Running;
            state.result_log.clear();
            state.execute_operation();
        }
        _ => {}
    }
}

fn handle_result(state: &mut AppState, code: KeyCode) {
    match code {
        KeyCode::Char('q') | KeyCode::Esc => {
            state.step = Step::FilePicker;
            state.selected_file = None;
            state.result_log.clear();
            state.ascii_preview.clear();
            state.inspector_text.clear();
            state.status_message = "Select a file to get started.".to_string();
        }
        KeyCode::Char('n') | KeyCode::Enter => {
            state.step = Step::OperationSelect;
            state.result_log.clear();
            state.ascii_preview.clear();
            state.inspector_text.clear();
            state.status_message = "Choose another operation for the same file.".to_string();
        }
        KeyCode::Char('+') | KeyCode::Right => {
            if !state.ascii_preview.is_empty() {
                state.ascii_width = (state.ascii_width + 4).min(220);
                state.refresh_ascii_preview();
            }
        }
        KeyCode::Char('-') | KeyCode::Left => {
            if !state.ascii_preview.is_empty() {
                state.ascii_width = state.ascii_width.saturating_sub(4).max(20);
                state.refresh_ascii_preview();
            }
        }
        _ => {}
    }
}
