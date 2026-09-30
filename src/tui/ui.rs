use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

use crate::tui::{AppState, Operation, Step};
use crate::types::{AsciiCharset, ChecksumAlgorithm};

pub fn draw(f: &mut Frame, state: &mut AppState) {
    let area = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(area);

    draw_header(f, chunks[0], state);

    match state.step {
        Step::FilePicker => draw_file_picker(f, chunks[1], state),
        Step::OperationSelect => draw_operation_select(f, chunks[1], state),
        Step::FormatInput => draw_format_input(f, chunks[1], state),
        Step::QualityInput => draw_quality_slider(f, chunks[1], state, "Quality (1-100)", state.quality),
        Step::CompressionLevelInput => draw_level_slider(f, chunks[1], state),
        Step::AsciiConfig => draw_ascii_config(f, chunks[1], state),
        Step::ChecksumConfig => draw_checksum_config(f, chunks[1], state),
        Step::Running => draw_running(f, chunks[1], state),
        Step::Result => draw_result(f, chunks[1], state),
    }

    draw_footer(f, chunks[2], state);
}

fn draw_header(f: &mut Frame, area: Rect, state: &AppState) {
    let step_label = match state.step {
        Step::FilePicker => "Step 1 of 3: Select a File",
        Step::OperationSelect => "Step 2 of 3: Choose Operation",
        Step::FormatInput => "Step 3a: Target Format",
        Step::QualityInput => "Step 3b: Quality",
        Step::CompressionLevelInput => "Step 3c: Compression Level",
        Step::AsciiConfig => "Step 3: ASCII Art Settings",
        Step::ChecksumConfig => "Step 3: Checksum Algorithm",
        Step::Running => "Running...",
        Step::Result => "Done",
    };

    let file_label = state.selected_file.as_ref()
        .and_then(|p| p.file_name())
        .map(|n| format!("  |  {}", n.to_string_lossy()))
        .unwrap_or_default();

    let title = format!(" RUCONVERT  {}{}  ", step_label, file_label);

    let header = Paragraph::new(title)
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::DarkGray)),
        );

    f.render_widget(header, area);
}

fn draw_footer(f: &mut Frame, area: Rect, state: &AppState) {
    let footer = Paragraph::new(state.status_message.clone())
        .style(Style::default().fg(Color::Yellow))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::DarkGray)),
        );
    f.render_widget(footer, area);
}

fn draw_file_picker(f: &mut Frame, area: Rect, state: &AppState) {
    let visible_rows = area.height.saturating_sub(4) as usize;

    let items: Vec<ListItem> = state
        .dir_entries
        .iter()
        .enumerate()
        .skip(state.scroll_offset)
        .take(visible_rows)
        .map(|(i, entry)| {
            let is_dir = entry.is_dir();
            let name = entry.file_name().unwrap_or_default().to_string_lossy();
            let is_cursor = i == state.explorer_cursor;

            let style = if is_cursor {
                Style::default().bg(Color::Cyan).fg(Color::Black).add_modifier(Modifier::BOLD)
            } else if is_dir {
                Style::default().fg(Color::LightBlue)
            } else {
                let ext = entry.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                match ext.as_str() {
                    "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp" | "svg" | "avif" => Style::default().fg(Color::LightMagenta),
                    "mp4" | "mkv" | "avi" | "mov" | "webm" => Style::default().fg(Color::LightGreen),
                    "mp3" | "wav" | "flac" | "aac" | "ogg" => Style::default().fg(Color::LightYellow),
                    "pdf" | "docx" | "epub" | "txt" | "md" | "html" => Style::default().fg(Color::LightCyan),
                    _ => Style::default().fg(Color::Gray),
                }
            };

            let prefix = if is_cursor { ">" } else { " " };
            let type_icon = if is_dir { "[DIR]" } else { "     " };
            ListItem::new(format!("{} {} {}", prefix, type_icon, name)).style(style)
        })
        .collect();

    let dir_title = format!(" {} ", state.current_dir.display());
    let scroll_info = if state.dir_entries.len() > visible_rows {
        format!(" [{}/{}] ", state.explorer_cursor + 1, state.dir_entries.len())
    } else {
        String::new()
    };

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(dir_title)
            .title_bottom(scroll_info),
    );

    f.render_widget(list, area);
}

fn draw_operation_select(f: &mut Frame, area: Rect, state: &AppState) {
    let file = state.selected_file.as_ref().and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let ext = state.selected_file.as_ref()
        .and_then(|p| p.extension())
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let op_labels = [
        ("Convert", "Convert to another format (video, audio, image, document, GIF)"),
        ("Compress", "Reduce file size while keeping quality"),
        ("ASCII Art", "Render as detailed ASCII art in the terminal"),
        ("Inspect", "View detailed metadata and stream information"),
        ("Checksum", "Compute cryptographic hash (SHA-256, MD5, etc.)"),
    ];

    let items: Vec<ListItem> = op_labels.iter().enumerate().map(|(i, (name, desc))| {
        let is_sel = i == state.operation_cursor;
        let prefix = if is_sel { "> " } else { "  " };

        let title_style = if is_sel {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        let desc_style = Style::default().fg(if is_sel { Color::Gray } else { Color::DarkGray });

        let lines = vec![
            Line::from(vec![
                Span::styled(format!("{}{}", prefix, name), title_style),
            ]),
            Line::from(vec![
                Span::raw("    "),
                Span::styled(*desc, desc_style),
            ]),
            Line::from(""),
        ];

        ListItem::new(lines)
    }).collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(format!(" What do you want to do with {} (.{})? ", file, ext)),
    );

    f.render_widget(list, area);
}

fn draw_format_input(f: &mut Frame, area: Rect, state: &AppState) {
    let file = state.selected_file.as_ref().and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let ext = state.selected_file.as_ref()
        .and_then(|p| p.extension())
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let suggestions: Vec<(&str, &str)> = match ext.as_str() {
        "jpg" | "jpeg" | "jfif" => vec![("png", "Lossless"), ("webp", "Modern lossy"), ("bmp", "Bitmap")],
        "png" => vec![("jpg", "Smaller size"), ("webp", "Modern lossy"), ("svg", "Vectorize"), ("gif", "Animate")],
        "webp" => vec![("jpg", "JPEG"), ("png", "PNG lossless")],
        "mp4" => vec![("mp3", "Audio only"), ("gif", "Animated GIF"), ("mkv", "Matroska"), ("mov", "QuickTime"), ("avi", "AVI")],
        "mkv" | "avi" | "mov" | "webm" => vec![("mp4", "H.264 MP4"), ("mp3", "Audio only"), ("gif", "GIF")],
        "wav" | "flac" | "aac" | "ogg" => vec![("mp3", "MP3"), ("wav", "WAV"), ("flac", "Lossless FLAC")],
        "mp3" => vec![("wav", "Uncompressed WAV"), ("ogg", "Vorbis OGG"), ("flac", "Lossless FLAC")],
        "gif" => vec![("mp4", "MP4 video"), ("apng", "Animated PNG")],
        "pdf" => vec![("docx", "Word document"), ("epub", "E-book"), ("jpg", "First page image")],
        "txt" | "md" | "html" | "htm" => vec![("pdf", "PDF document")],
        "docx" => vec![("pdf", "PDF document")],
        "epub" => vec![("pdf", "PDF document")],
        _ => vec![("pdf", "PDF document"), ("jpg", "JPEG image")],
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(8), Constraint::Length(5)])
        .split(area);

    let suggestion_items: Vec<ListItem> = suggestions.iter().map(|(fmt, label)| {
        let is_match = state.text_input.trim() == *fmt;
        let style = if is_match {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        ListItem::new(format!("  .{}  -  {}", fmt, label)).style(style)
    }).collect();

    let list = List::new(suggestion_items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(format!(" Convert {} to... (suggested formats) ", file)),
    );
    f.render_widget(list, chunks[0]);

    let input_display = format!(" Target format: .{}_", state.text_input);
    let input = Paragraph::new(input_display)
        .style(Style::default().fg(Color::White).add_modifier(Modifier::BOLD))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Type format and press Enter ")
                .border_style(Style::default().fg(Color::Cyan)),
        );
    f.render_widget(input, chunks[1]);
}

fn draw_quality_slider(f: &mut Frame, area: Rect, state: &AppState, label: &str, value: u8) {
    let bar_len = 40usize;
    let filled = ((value as usize * bar_len) / 100).clamp(0, bar_len);
    let bar: String = std::iter::repeat('#').take(filled)
        .chain(std::iter::repeat('-').take(bar_len - filled))
        .collect();

    let quality_label = match value {
        90..=100 => "Maximum quality",
        75..=89 => "High quality",
        50..=74 => "Medium quality",
        25..=49 => "Low quality",
        _ => "Minimum quality",
    };

    let lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(format!("{}: ", label), Style::default().fg(Color::Yellow)),
            Span::styled(format!("{}%  {}", value, quality_label), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  ["),
            Span::styled(&bar[..filled], Style::default().fg(Color::Cyan)),
            Span::styled(&bar[filled..], Style::default().fg(Color::DarkGray)),
            Span::raw("]"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Up/Down ", Style::default().fg(Color::Gray)),
            Span::raw("adjust by 5  |  "),
            Span::styled("Type number ", Style::default().fg(Color::Gray)),
            Span::raw("then Enter  |  "),
            Span::styled("Esc ", Style::default().fg(Color::Gray)),
            Span::raw("go back"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  Value: "),
            Span::styled(format!("{}_", state.text_input), Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        ]),
    ];

    let p = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(format!(" {} - Press Enter to Continue ", label))
            .border_style(Style::default().fg(Color::Cyan)),
    );

    f.render_widget(p, area);
}

fn draw_level_slider(f: &mut Frame, area: Rect, state: &AppState) {
    let level = state.compression_level;
    let filled = level as usize;
    let bar: String = (1..=9).map(|i| if i <= filled { '#' } else { '-' }).collect();

    let level_label = match level {
        8..=9 => "Maximum compression (slower)",
        5..=7 => "Balanced compression",
        2..=4 => "Faster, less compression",
        _ => "Minimum compression (fastest)",
    };

    let lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("  Compression Level: ", Style::default().fg(Color::Yellow)),
            Span::styled(format!("{}  {}", level, level_label), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  1 ["),
            Span::styled(&bar[..filled], Style::default().fg(Color::Cyan)),
            Span::styled(&bar[filled..], Style::default().fg(Color::DarkGray)),
            Span::raw("] 9"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Up/Down ", Style::default().fg(Color::Gray)),
            Span::raw("adjust  |  "),
            Span::styled("Enter ", Style::default().fg(Color::Gray)),
            Span::raw("confirm  |  "),
            Span::styled("Esc ", Style::default().fg(Color::Gray)),
            Span::raw("go back"),
        ]),
    ];

    let p = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" Compression Level (1=fast, 9=max) ")
            .border_style(Style::default().fg(Color::Cyan)),
    );

    f.render_widget(p, area);
}

fn draw_ascii_config(f: &mut Frame, area: Rect, state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(area);

    let preview_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(format!(" ASCII Preview - {} cols ({:?} charset) ", state.ascii_width, state.ascii_charset))
        .border_style(Style::default().fg(Color::Cyan));

    let preview = Paragraph::new(state.ascii_preview.clone())
        .block(preview_block)
        .wrap(Wrap { trim: false });
    f.render_widget(preview, chunks[0]);

    let charset_name = match state.ascii_charset {
        AsciiCharset::Standard => "Standard",
        AsciiCharset::Dense => "Dense",
        AsciiCharset::Detailed => "Detailed",
        AsciiCharset::Blocks => "Block chars",
        AsciiCharset::Braille => "Braille",
        AsciiCharset::Numeric => "Numeric",
        AsciiCharset::Minimal => "Minimal",
    };

    let controls = vec![
        Line::from(""),
        Line::from(vec![Span::styled("Width:", Style::default().fg(Color::Yellow))]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(format!("{} cols", state.ascii_width), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![Span::styled("  +/- to resize", Style::default().fg(Color::DarkGray))]),
        Line::from(""),
        Line::from(vec![Span::styled("Charset:", Style::default().fg(Color::Yellow))]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(charset_name, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![Span::styled("  C to cycle", Style::default().fg(Color::DarkGray))]),
        Line::from(""),
        Line::from(vec![Span::styled("Color mode:", Style::default().fg(Color::Yellow))]),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(if state.ascii_colored { "ANSI Color" } else { "Monochrome" }, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![Span::styled("  M to toggle", Style::default().fg(Color::DarkGray))]),
        Line::from(""),
        Line::from(vec![Span::styled("I = reset to 80", Style::default().fg(Color::DarkGray))]),
        Line::from(""),
        Line::from(vec![Span::styled("Enter = Export & Done", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled("Esc = Go back", Style::default().fg(Color::Gray))]),
    ];

    let controls_widget = Paragraph::new(controls).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" Controls "),
    );
    f.render_widget(controls_widget, chunks[1]);
}

fn draw_checksum_config(f: &mut Frame, area: Rect, state: &AppState) {
    let algos = [
        (ChecksumAlgorithm::Sha256, "SHA-256", "256-bit cryptographic hash (recommended)"),
        (ChecksumAlgorithm::Sha512, "SHA-512", "512-bit hash, highest security"),
        (ChecksumAlgorithm::Sha1, "SHA-1", "160-bit hash (legacy compatibility)"),
        (ChecksumAlgorithm::Md5, "MD5", "128-bit hash (fast, for integrity only)"),
    ];

    let items: Vec<ListItem> = algos.iter().map(|(algo, name, desc)| {
        let is_sel = *algo == state.checksum_algo;
        let prefix = if is_sel { "> " } else { "  " };
        let style = if is_sel {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        let lines = vec![
            Line::from(vec![Span::styled(format!("{}{}", prefix, name), style)]),
            Line::from(vec![Span::raw("    "), Span::styled(*desc, Style::default().fg(Color::DarkGray))]),
            Line::from(""),
        ];
        ListItem::new(lines)
    }).collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" Select Checksum Algorithm - Up/Down, Enter to compute "),
    );

    f.render_widget(list, area);
}

fn draw_running(f: &mut Frame, area: Rect, _state: &AppState) {
    let p = Paragraph::new(vec![
        Line::from(""),
        Line::from(vec![Span::styled("  Processing...", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))]),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" Running "),
    );
    f.render_widget(p, area);
}

fn draw_result(f: &mut Frame, area: Rect, state: &AppState) {
    if !state.ascii_preview.is_empty() {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
            .split(area);

        let preview = Paragraph::new(state.ascii_preview.clone())
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(format!(" ASCII Art - {} cols - +/- to resize ", state.ascii_width))
                    .border_style(Style::default().fg(Color::Cyan)),
            )
            .wrap(Wrap { trim: false });
        f.render_widget(preview, chunks[0]);

        let log_items: Vec<ListItem> = state.result_log.iter().map(|l| {
            let style = if l.starts_with("[OK]") {
                Style::default().fg(Color::Green)
            } else if l.starts_with("[ERROR]") {
                Style::default().fg(Color::Red)
            } else {
                Style::default().fg(Color::Gray)
            };
            ListItem::new(l.clone()).style(style)
        }).collect();

        let log_list = List::new(log_items).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" Result ")
                .border_style(Style::default().fg(Color::Green)),
        );
        f.render_widget(log_list, chunks[1]);

        return;
    }

    if !state.inspector_text.is_empty() {
        let p = Paragraph::new(state.inspector_text.clone())
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .title(" Metadata Inspector ")
                    .border_style(Style::default().fg(Color::Cyan)),
            )
            .wrap(Wrap { trim: true });
        f.render_widget(p, area);
        return;
    }

    let log_items: Vec<ListItem> = state.result_log.iter().map(|line| {
        let style = if line.starts_with("[OK]") {
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
        } else if line.starts_with("[ERROR]") {
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        ListItem::new(format!("  {}", line)).style(style)
    }).collect();

    let list = List::new(log_items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" Result - Enter=another operation, Esc=new file, q=quit ")
            .border_style(Style::default().fg(Color::Green)),
    );
    f.render_widget(list, area);
}
