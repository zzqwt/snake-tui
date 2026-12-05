//! Terminal rendering.

use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};
use ratatui::Frame;

use crate::app::{App, Screen, BOARD};
use crate::game::{LoseReason, Pos};

/// Glyph and color options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    pub ascii: bool,
    pub color: bool,
}

impl Theme {
    /// Create a theme. `ascii` uses plain ASCII glyphs, `color` enables colors.
    pub const fn new(ascii: bool, color: bool) -> Self {
        Self { ascii, color }
    }

    fn head(self) -> &'static str {
        if self.ascii {
            "@"
        } else {
            "◆"
        }
    }

    fn body(self) -> &'static str {
        if self.ascii {
            "#"
        } else {
            "█"
        }
    }

    fn food(self) -> &'static str {
        if self.ascii {
            "o"
        } else {
            "●"
        }
    }

    fn style(self, color: Color) -> Style {
        if self.color {
            Style::new().fg(color)
        } else {
            Style::new()
        }
    }
}

/// Draw the whole UI for one frame.
pub fn draw(frame: &mut Frame, app: &App, theme: Theme) {
    let area = frame.area();
    let board_width = BOARD.width as u16 + 2;
    let board_height = BOARD.height as u16 + 2;

    if area.width < board_width || area.height < board_height {
        let text = vec![
            Line::from("Terminal too small"),
            Line::from(format!("Need at least {board_width} x {board_height}")),
        ];
        let paragraph = Paragraph::new(text)
            .alignment(Alignment::Center)
            .style(theme.style(Color::Yellow));
        frame.render_widget(paragraph, centered(area, 50, 2));
        return;
    }

    let board_area = centered(area, board_width, board_height);
    let title = Line::from(vec![
        Span::styled(
            " Snake ",
            theme.style(Color::Green).add_modifier(Modifier::BOLD),
        ),
        Span::raw(format!(
            " Score {}  Best {} ",
            app.game.score, app.high_score
        )),
    ]);
    let hints = Line::from(" ←↑↓→/WASD move · P pause · R restart · Q quit ");
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .title(title)
        .title_bottom(hints);
    let inner = block.inner(board_area);
    frame.render_widget(block, board_area);

    let buffer = frame.buffer_mut();
    for y in 0..BOARD.height {
        for x in 0..BOARD.width {
            let pos = Pos::new(x, y);
            let (symbol, style) = if pos == app.game.head() {
                (
                    theme.head(),
                    theme.style(Color::LightGreen).add_modifier(Modifier::BOLD),
                )
            } else if app.game.snake.contains(&pos) {
                (theme.body(), theme.style(Color::Green))
            } else if app.game.food == Some(pos) {
                (
                    theme.food(),
                    theme.style(Color::Red).add_modifier(Modifier::BOLD),
                )
            } else {
                (" ", Style::new())
            };
            buffer.set_string(inner.x + x as u16, inner.y + y as u16, symbol, style);
        }
    }

    match app.screen {
        Screen::Menu => overlay(
            frame,
            area,
            " Snake ",
            &[
                Line::from(Span::styled(
                    "S N A K E",
                    theme.style(Color::Green).add_modifier(Modifier::BOLD),
                )),
                Line::from(""),
                Line::from("Press any key to start"),
                Line::from(format!("Best: {}", app.high_score)),
            ],
            theme,
        ),
        Screen::Paused => overlay(
            frame,
            area,
            " Paused ",
            &[
                Line::from("P to resume"),
                Line::from("R to restart · Q to quit"),
            ],
            theme,
        ),
        Screen::GameOver => {
            let reason = match app.last_reason {
                Some(LoseReason::Wall) => "You hit the wall",
                Some(LoseReason::SelfCollision) => "You bit yourself",
                None => "Game over",
            };
            let mut lines = vec![
                Line::from(Span::styled(
                    "GAME OVER",
                    theme.style(Color::Red).add_modifier(Modifier::BOLD),
                )),
                Line::from(reason),
                Line::from(format!("Score: {}", app.game.score)),
            ];
            if app.new_high_score {
                lines.push(Line::from(Span::styled(
                    "New best!",
                    theme.style(Color::Yellow),
                )));
            } else {
                lines.push(Line::from(format!("Best: {}", app.high_score)));
            }
            lines.push(Line::from("R restart · Q quit"));
            overlay(frame, area, " Game Over ", &lines, theme);
        }
        Screen::Won => overlay(
            frame,
            area,
            " You win! ",
            &[
                Line::from(Span::styled(
                    "YOU FILLED THE BOARD!",
                    theme.style(Color::Green).add_modifier(Modifier::BOLD),
                )),
                Line::from(format!("Score: {}", app.game.score)),
                Line::from("R restart · Q quit"),
            ],
            theme,
        ),
        Screen::Playing => {}
    }
}

fn overlay(frame: &mut Frame, area: Rect, title: &str, lines: &[Line<'_>], theme: Theme) {
    let width = 36;
    let height = lines.len() as u16 + 2;
    let popup = centered(area, width, height);
    if popup.width == 0 || popup.height == 0 {
        return;
    }
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .title(title.to_string())
        .border_style(theme.style(Color::Gray));
    let paragraph = Paragraph::new(lines.to_vec())
        .block(block)
        .alignment(Alignment::Center);
    frame.render_widget(Clear, popup);
    frame.render_widget(paragraph, popup);
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect {
        x: area.x + (area.width - width) / 2,
        y: area.y + (area.height - height) / 2,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{App, Screen};
    use crate::game::LoseReason;
    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    fn render(app: &App) -> String {
        let backend = TestBackend::new(70, 30);
        let mut terminal = Terminal::new(backend).expect("test terminal");
        terminal
            .draw(|frame| draw(frame, app, Theme::new(false, false)))
            .expect("draw succeeds");
        let buffer = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                out.push_str(buffer[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn menu_shows_title_and_best_score() {
        let app = App::new(1, 5);
        let text = render(&app);
        assert!(text.contains("S N A K E"));
        assert!(text.contains("Best: 5"));
    }

    #[test]
    fn game_over_shows_reason_and_score() {
        let mut app = App::new(1, 5);
        app.start_game();
        app.game.score = 3;
        app.screen = Screen::GameOver;
        app.last_reason = Some(LoseReason::Wall);
        let text = render(&app);
        assert!(text.contains("GAME OVER"));
        assert!(text.contains("You hit the wall"));
        assert!(text.contains("Score: 3"));
    }

    #[test]
    fn pause_shows_overlay() {
        let mut app = App::new(1, 0);
        app.start_game();
        app.screen = Screen::Paused;
        let text = render(&app);
        assert!(text.contains("Paused"));
        assert!(text.contains("P to resume"));
    }

    #[test]
    fn small_terminal_shows_warning() {
        let app = App::new(1, 0);
        let backend = TestBackend::new(20, 10);
        let mut terminal = Terminal::new(backend).expect("test terminal");
        terminal
            .draw(|frame| draw(frame, &app, Theme::new(false, false)))
            .expect("draw succeeds");
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                text.push_str(buffer[(x, y)].symbol());
            }
        }
        assert!(text.contains("Terminal too small"));
    }
}
