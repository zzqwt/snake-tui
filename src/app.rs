//! Application state machine: screens, input queue and tick timing.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;
use rand::rngs::StdRng;
use rand::SeedableRng;

use crate::game::{Direction, Game, GameState, LoseReason, Size};

/// The fixed logical playfield size.
pub const BOARD: Size = Size::new(40, 20);

/// Which screen is currently shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Playing,
    Paused,
    GameOver,
    Won,
}

/// The whole application state.
pub struct App {
    pub screen: Screen,
    pub game: Game,
    pub high_score: u32,
    pub new_high_score: bool,
    pub last_reason: Option<LoseReason>,
    pub quit: bool,
    input_queue: VecDeque<Direction>,
    last_tick: Instant,
    rng: StdRng,
}

impl App {
    /// Create a new app. `seed` makes runs reproducible.
    pub fn new(seed: u64, high_score: u32) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let game = Game::new(BOARD, &mut rng);
        Self {
            screen: Screen::Menu,
            game,
            high_score,
            new_high_score: false,
            last_reason: None,
            quit: false,
            input_queue: VecDeque::new(),
            last_tick: Instant::now(),
            rng,
        }
    }

    /// Start a fresh game.
    pub fn start_game(&mut self) {
        self.game = Game::new(BOARD, &mut self.rng);
        self.screen = Screen::Playing;
        self.last_reason = None;
        self.new_high_score = false;
        self.input_queue.clear();
        self.last_tick = Instant::now();
    }

    /// How long one game tick lasts. Speeds up as the score grows.
    pub fn tick_rate(&self) -> Duration {
        Duration::from_millis(
            150u64
                .saturating_sub(u64::from(self.game.score) * 5)
                .max(60),
        )
    }

    /// Time until the next game tick (used to sleep efficiently).
    pub fn time_until_tick(&self) -> Duration {
        if self.screen != Screen::Playing {
            return Duration::from_millis(50);
        }
        self.tick_rate().saturating_sub(self.last_tick.elapsed())
    }

    /// Advance the clock: runs a tick if enough time has elapsed.
    pub fn update(&mut self) {
        if self.screen == Screen::Playing && self.last_tick.elapsed() >= self.tick_rate() {
            self.last_tick = Instant::now();
            self.advance();
        }
    }

    /// Run exactly one game tick. Separated from timing so tests are instant.
    pub fn advance(&mut self) {
        if self.screen != Screen::Playing {
            return;
        }

        if let Some(direction) = self.input_queue.pop_front() {
            self.game.set_direction(direction);
        }
        self.game.step(&mut self.rng);

        if self.game.score > self.high_score {
            self.high_score = self.game.score;
            self.new_high_score = true;
        }

        match self.game.state() {
            GameState::GameOver(reason) => {
                self.last_reason = Some(reason);
                self.screen = Screen::GameOver;
            }
            GameState::Won => self.screen = Screen::Won,
            GameState::Playing => {}
        }
    }

    /// Queue a direction change. Up to two turns are buffered and validated
    /// against the last queued direction, so fast key presses can't reverse
    /// the snake into itself.
    pub fn queue_direction(&mut self, direction: Direction) {
        let last = self
            .input_queue
            .back()
            .copied()
            .unwrap_or(self.game.direction);
        if self.input_queue.len() < 2 && direction != last && !direction.is_opposite(last) {
            self.input_queue.push_back(direction);
        }
    }

    /// Pause a running game.
    pub fn pause(&mut self) {
        if self.screen == Screen::Playing {
            self.screen = Screen::Paused;
        }
    }

    /// Resume a paused game.
    pub fn resume(&mut self) {
        if self.screen == Screen::Paused {
            self.screen = Screen::Playing;
            self.last_tick = Instant::now();
        }
    }

    /// Handle a key press.
    pub fn handle_key(&mut self, code: KeyCode) {
        match self.screen {
            Screen::Menu => match code {
                KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
                _ => self.start_game(),
            },
            Screen::Playing => match code {
                KeyCode::Up | KeyCode::Char('w') => self.queue_direction(Direction::Up),
                KeyCode::Down | KeyCode::Char('s') => self.queue_direction(Direction::Down),
                KeyCode::Left | KeyCode::Char('a') => self.queue_direction(Direction::Left),
                KeyCode::Right | KeyCode::Char('d') => self.queue_direction(Direction::Right),
                KeyCode::Char('p') => self.pause(),
                KeyCode::Char('r') => self.start_game(),
                KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
                _ => {}
            },
            Screen::Paused => match code {
                KeyCode::Char('p') => self.resume(),
                KeyCode::Char('r') => self.start_game(),
                KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
                _ => {}
            },
            Screen::GameOver | Screen::Won => match code {
                KeyCode::Char('r') | KeyCode::Enter | KeyCode::Char(' ') => self.start_game(),
                KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
                _ => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Pos;

    #[test]
    fn rejects_reversal() {
        let mut app = App::new(1, 0);
        app.start_game();
        app.queue_direction(Direction::Left);
        app.queue_direction(Direction::Up);
        app.advance();
        assert_eq!(app.game.direction, Direction::Up);
    }

    #[test]
    fn buffers_two_turns() {
        let mut app = App::new(1, 0);
        app.start_game();
        app.queue_direction(Direction::Up);
        app.queue_direction(Direction::Left);
        app.advance();
        assert_eq!(app.game.direction, Direction::Up);
        app.advance();
        assert_eq!(app.game.direction, Direction::Left);
    }

    #[test]
    fn wall_collision_ends_game() {
        let mut app = App::new(1, 0);
        app.start_game();
        app.game.snake = VecDeque::from(vec![Pos::new(39, 10)]);
        app.game.direction = Direction::Right;
        app.advance();
        assert_eq!(app.screen, Screen::GameOver);
        assert_eq!(app.last_reason, Some(LoseReason::Wall));
    }

    #[test]
    fn high_score_updates_and_flags_new_best() {
        let mut app = App::new(1, 0);
        app.start_game();
        app.game.score = 7;
        app.game.snake = VecDeque::from(vec![Pos::new(39, 10)]);
        app.game.direction = Direction::Right;
        app.advance();
        assert_eq!(app.high_score, 7);
        assert!(app.new_high_score);
    }

    #[test]
    fn pause_blocks_advance() {
        let mut app = App::new(1, 0);
        app.start_game();
        app.handle_key(KeyCode::Char('p'));
        assert_eq!(app.screen, Screen::Paused);
        let head = app.game.head();
        app.advance();
        assert_eq!(app.game.head(), head);
    }

    #[test]
    fn restart_resets_the_game() {
        let mut app = App::new(1, 0);
        app.start_game();
        app.game.score = 3;
        app.handle_key(KeyCode::Char('p'));
        app.handle_key(KeyCode::Char('r'));
        assert_eq!(app.screen, Screen::Playing);
        assert_eq!(app.game.score, 0);
        assert!(!app.new_high_score);
    }
}
