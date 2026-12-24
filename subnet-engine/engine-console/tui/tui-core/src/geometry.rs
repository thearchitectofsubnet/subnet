//! Popup / overlay rectangle geometry shared by every TUI package.
//!
//! Extracted verbatim from glab-tui (`ui/diff.rs`), where these three
//! helpers were hand-copied in three variants; fuzzy-finder carried its
//! own copies of the same math. Packages call these instead of keeping
//! local copies, so a geometry fix lands everywhere at once.

use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// A rect of `percent_x` x `percent_y` percent of `r`, centered in `r`.
pub fn centered_rect_percent(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

/// [`centered_rect_percent`] but enforces minimum dimensions so overlays
/// remain usable on small terminals. Will not exceed the available rect `r`.
pub fn centered_rect_percent_min(
    percent_x: u16,
    percent_y: u16,
    min_w: u16,
    min_h: u16,
    r: Rect,
) -> Rect {
    let rect = centered_rect_percent(percent_x, percent_y, r);
    let w = rect.width.max(min_w).min(r.width);
    let h = rect.height.max(min_h).min(r.height);
    let x = r.x + (r.width - w) / 2;
    let y = r.y + (r.height - h) / 2;
    Rect::new(x, y, w, h)
}

/// A fixed-size rect (`width` x `height`, clamped to `r`), centered in `r`.
pub fn centered_rect_fixed(width: u16, height: u16, r: Rect) -> Rect {
    let w = width.min(r.width);
    let h = height.min(r.height);
    let x = r.x + (r.width - w) / 2;
    let y = r.y + (r.height - h) / 2;
    Rect::new(x, y, w, h)
}
