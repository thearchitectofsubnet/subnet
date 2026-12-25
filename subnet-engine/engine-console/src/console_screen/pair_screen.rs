use crate::_screen::box_frame::BoxFrame;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

pub struct CommandPair {
    pub command: BoxFrame,
    pub output: BoxFrame,
}

fn frame_box_from_text(title: &str, rows: &[&str]) -> BoxFrame {
    BoxFrame {
        title: String::from(title),
        rows: rows.iter().map(|row| String::from(*row)).collect(),
    }
}

pub fn sample_pairs() -> Vec<CommandPair> {
    vec![
        CommandPair {
            command: frame_box_from_text("command 1", &["ls "]),
            output: frame_box_from_text(
                "output 1",
                &["README.md", "line-editor", "", "prompt", "todo.run"],
            ),
        },
        CommandPair {
            command: frame_box_from_text("command 2", &["cargo build -j 4"]),
            output: frame_box_from_text(
                "output 2",
                &[
                    "Compiling -protocol",
                    "Compiling -engine",
                    "Compiling -parser",
                    "Compiling -command",
                    "Compiling -cmd-base",
                    "Compiling -cli",
                    "Compiling -screen",
                    "Finished dev profile",
                ],
            ),
        },
        CommandPair {
            command: frame_box_from_text("command 3", &["echo hello"]),
            output: frame_box_from_text("output 3", &["hello"]),
        },
    ]
}

pub fn draw_pairs(frame: &mut Frame, pairs: &[CommandPair]) {
    let area = frame.area();
    let mut used_height: u16 = 0;
    for pair in pairs {
        let boxes = [(&pair.command, crate::_screen::theme::text()), (&pair.output, crate::_screen::theme::text())];
        for (current, color) in boxes {
            let remaining = area.height.saturating_sub(used_height);
            if remaining == 0 {
                return;
            }
            let shown = (current.height() as u16).min(remaining);
            let rect = Rect {
                x: area.x,
                y: area.y + used_height,
                width: area.width,
                height: shown,
            };
            frame.render_widget(current.view(Style::default().fg(color)), rect);
            used_height += shown;
        }
    }
}

pub struct PairInfo {
    pub started: std::time::Instant,
    pub duration: Option<std::time::Duration>,
    pub exit: Option<Option<i32>>,
    pub cwd: String,
    pub by: String,
    pub pid: Option<u32>,
    pub stats: Option<crate::_screen::box_stats::ProcStats>,
}
