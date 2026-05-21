use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    widgets::Block,
};

use crate::app::App;

use unicode_width::UnicodeWidthChar;

fn visual_line_count(lines: &[impl AsRef<str>], width: usize) -> usize {
    if width == 0 {
        return lines.len().max(1);
    }

    lines
        .iter()
        .map(|line| {
            let line = line.as_ref();
            if line.is_empty() {
                return 1;
            }

            // Walk char by char, accumulating display width, and break exactly
            // when we hit `width` columns — matching ratatui's own hard-wrap.
            let mut visual_rows = 1usize;
            let mut col = 0usize;

            for ch in line.chars() {
                let ch_width = UnicodeWidthChar::width(ch).unwrap_or(0);
                if col + ch_width > width {
                    visual_rows += 1;
                    col = ch_width;
                } else {
                    col += ch_width;
                }
            }

            visual_rows
        })
        .sum::<usize>()
        .max(1)
}

pub fn ui(frame: &mut Frame, app: &mut App) {
    let centered = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Fill(1),
            Constraint::Max(120),
            Constraint::Fill(1),
        ])
        .split(frame.area());
    let width = centered[1].width;

    let min_height = 5;
    let max_height = 12;

    let line_height =
        visual_line_count(app.user_input.lines(), width.saturating_sub(5) as usize) + 2;
    let height = line_height.clamp(min_height, max_height);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Fill(1),
            Constraint::Length(height as u16),
            Constraint::Length(1),
        ])
        .split(centered[1]);

    let block = Block::default()
        .title("rubberducky")
        .title_alignment(Alignment::Center);

    frame.render_widget(block, chunks[0]);

    let constraints: Vec<Constraint> = app
        .messages
        .iter()
        .map(|m| {
            Constraint::Length(
                (visual_line_count(m.lines(), width.saturating_sub(5) as usize) + 2) as u16,
            )
        })
        .collect();
    let message_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(chunks[1]);
    for (i, message) in app.messages.iter_mut().enumerate() {
        message.render(frame, message_chunks[i]);
    }

    app.user_input.render(frame, chunks[2]);
    frame.render_widget(&app.mode, chunks[3]);
}
