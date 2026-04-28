use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph},
    Frame,
};

use crate::action::Panel;
use crate::app::App;

const BG: Color = Color::Rgb(10, 10, 15);
const HEADER_BG: Color = Color::Rgb(13, 13, 26);
const ACCENT_CYAN: Color = Color::Rgb(0, 212, 255);
const ACCENT_MAGENTA: Color = Color::Rgb(198, 120, 221);
const DIM: Color = Color::Rgb(85, 85, 119);

pub fn view(app: &App, f: &mut Frame) {
    let area = f.area();

    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .split(area);

    let header = Paragraph::new(Line::from(vec![
        " cosmo ".bold().fg(ACCENT_CYAN),
        "NASA Terminal Dashboard".fg(DIM),
    ]))
    .style(Style::default().bg(HEADER_BG));
    f.render_widget(header, chunks[0]);

    let body = Layout::horizontal([
        Constraint::Ratio(2, 3),
        Constraint::Ratio(1, 3),
    ])
    .split(chunks[1]);

    let map_block = panel_block(" world map ", ACCENT_CYAN, app.focus == Panel::Map);
    let map_inner = map_block.inner(body[0]);
    f.render_widget(map_block, body[0]);

    let map_placeholder = Paragraph::new(Line::from(vec![
        "scaffold ".fg(DIM),
        format!("· tick {}", app.tick).fg(DIM),
    ]))
    .style(Style::default().bg(BG));
    f.render_widget(map_placeholder, map_inner);

    let side = Layout::vertical([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)]).split(body[1]);

    let events_block = panel_block(" events ", ACCENT_MAGENTA, app.focus == Panel::Events);
    let events_inner = events_block.inner(side[0]);
    f.render_widget(events_block, side[0]);
    let events_placeholder =
        Paragraph::new("(events list lands in phase 2)".fg(DIM)).style(Style::default().bg(BG));
    f.render_widget(events_placeholder, events_inner);

    let tabs_block = panel_block(" panels ", ACCENT_CYAN, app.focus == Panel::Tabs);
    let tabs_inner = tabs_block.inner(side[1]);
    f.render_widget(tabs_block, side[1]);
    let tabs_placeholder = Paragraph::new("(asteroids · weather · apod · sentry — phase 5+)".fg(DIM))
        .style(Style::default().bg(BG));
    f.render_widget(tabs_placeholder, tabs_inner);

    let footer = Paragraph::new(
        app.last_message
            .clone()
            .unwrap_or_else(|| "q quit · r refresh · 1 map · 2 events · 3 tabs · ? help".into()),
    )
    .style(Style::default().fg(DIM).bg(HEADER_BG));
    f.render_widget(footer, chunks[2]);
}

fn panel_block(title: &str, accent: Color, focused: bool) -> Block<'_> {
    let border = if focused { accent } else { DIM };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border))
        .title(Line::from(title.fg(accent).bold()))
        .style(Style::default().bg(BG))
}
