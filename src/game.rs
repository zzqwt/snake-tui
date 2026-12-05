//! Pure Snake game logic, independent of any terminal I/O.

use std::collections::VecDeque;

use rand::seq::SliceRandom;
use rand::Rng;

/// A cell position on the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    /// Create a position.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Board dimensions in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub width: i32,
    pub height: i32,
}

impl Size {
    /// Create a board size.
    pub const fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }

    /// Whether `pos` is inside the board.
    pub fn contains(self, pos: Pos) -> bool {
        pos.x >= 0 && pos.y >= 0 && pos.x < self.width && pos.y < self.height
    }
}

/// A movement direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// The board delta for one step in this direction.
    pub const fn delta(self) -> Pos {
        match self {
            Direction::Up => Pos::new(0, -1),
            Direction::Down => Pos::new(0, 1),
            Direction::Left => Pos::new(-1, 0),
            Direction::Right => Pos::new(1, 0),
        }
    }

    /// The opposite direction.
    pub const fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    /// Whether `other` is the opposite direction.
    pub const fn is_opposite(self, other: Self) -> bool {
        matches!(
            (self.opposite(), other),
            (Direction::Up, Direction::Up)
                | (Direction::Down, Direction::Down)
                | (Direction::Left, Direction::Left)
                | (Direction::Right, Direction::Right)
        )
    }
}

/// Why a game ended in a loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoseReason {
    Wall,
    SelfCollision,
}

/// The current state of a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Playing,
    GameOver(LoseReason),
    Won,
}

/// A single Snake game.
pub struct Game {
    pub size: Size,
    pub snake: VecDeque<Pos>,
    pub direction: Direction,
    pub food: Option<Pos>,
    pub score: u32,
    state: GameState,
}

impl Game {
    /// Start a new game with a three-segment snake in the middle of the board.
    pub fn new(size: Size, rng: &mut impl Rng) -> Self {
        debug_assert!(size.width >= 3 && size.height >= 1);
        let head = Pos::new(size.width / 2, size.height / 2);
        let snake = VecDeque::from(vec![
            head,
            Pos::new(head.x - 1, head.y),
            Pos::new(head.x - 2, head.y),
        ]);
        let mut game = Self {
            size,
            snake,
            direction: Direction::Right,
            food: None,
            score: 0,
            state: GameState::Playing,
        };
        game.spawn_food(rng);
        game
    }

    /// The current head position.
    pub fn head(&self) -> Pos {
        *self.snake.front().expect("snake is never empty")
    }

    /// The current game state.
    pub fn state(&self) -> GameState {
        self.state
    }

    /// Request a direction change. Reversing directly into yourself is ignored.
    pub fn set_direction(&mut self, direction: Direction) {
        if !direction.is_opposite(self.direction) {
            self.direction = direction;
        }
    }

    /// Advance the game by one tick.
    pub fn step(&mut self, rng: &mut impl Rng) {
        if self.state != GameState::Playing {
            return;
        }

        let delta = self.direction.delta();
        let new_head = Pos::new(self.head().x + delta.x, self.head().y + delta.y);

        if !self.size.contains(new_head) {
            self.state = GameState::GameOver(LoseReason::Wall);
            return;
        }

        let grows = self.food == Some(new_head);
        let len = self.snake.len();
        // The tail cell is vacated during this tick unless the snake grows, so
        // moving into it is legal.
        let hits_body = self
            .snake
            .iter()
            .enumerate()
            .any(|(i, segment)| *segment == new_head && (grows || i + 1 != len));

        if hits_body {
            self.state = GameState::GameOver(LoseReason::SelfCollision);
            return;
        }

        self.snake.push_front(new_head);
        if grows {
            self.score += 1;
            self.spawn_food(rng);
        } else {
            self.snake.pop_back();
        }
    }

    /// Place food on a uniformly chosen free cell, or win if there is none.
    fn spawn_food(&mut self, rng: &mut impl Rng) {
        let free: Vec<Pos> = (0..self.size.height)
            .flat_map(|y| (0..self.size.width).map(move |x| Pos::new(x, y)))
            .filter(|pos| !self.snake.contains(pos))
            .collect();

        match free.choose(rng) {
            Some(pos) => self.food = Some(*pos),
            None => {
                self.food = None;
                self.state = GameState::Won;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn rng() -> StdRng {
        StdRng::seed_from_u64(42)
    }

    fn game() -> Game {
        Game::new(Size::new(20, 10), &mut rng())
    }

    #[test]
    fn starts_playing_with_food_off_the_snake() {
        let g = game();
        assert_eq!(g.state(), GameState::Playing);
        assert_eq!(g.snake.len(), 3);
        let food = g.food.expect("food is spawned");
        assert!(!g.snake.contains(&food));
    }

    #[test]
    fn moves_in_current_direction() {
        let mut g = game();
        let head = g.head();
        g.step(&mut rng());
        assert_eq!(g.head(), Pos::new(head.x + 1, head.y));
        assert_eq!(g.snake.len(), 3);
    }

    #[test]
    fn ignores_direct_reversal() {
        let mut g = game();
        assert_eq!(g.direction, Direction::Right);
        g.set_direction(Direction::Left);
        assert_eq!(g.direction, Direction::Right);
    }

    #[test]
    fn grows_and_scores_when_eating() {
        let mut g = game();
        let head = g.head();
        g.food = Some(Pos::new(head.x + 1, head.y));
        let len = g.snake.len();
        g.step(&mut rng());
        assert_eq!(g.snake.len(), len + 1);
        assert_eq!(g.score, 1);
        let food = g.food.expect("new food is spawned");
        assert!(!g.snake.contains(&food));
    }

    #[test]
    fn wall_collision_on_every_edge() {
        let cases = [
            (Direction::Left, Pos::new(0, 5)),
            (Direction::Right, Pos::new(19, 5)),
            (Direction::Up, Pos::new(5, 0)),
            (Direction::Down, Pos::new(5, 9)),
        ];
        for (direction, start) in cases {
            let mut g = game();
            g.snake = VecDeque::from(vec![start]);
            g.direction = direction;
            g.step(&mut rng());
            assert_eq!(
                g.state(),
                GameState::GameOver(LoseReason::Wall),
                "direction {direction:?}"
            );
        }
    }

    #[test]
    fn self_collision_ends_game() {
        let mut g = game();
        g.snake = VecDeque::from(vec![
            Pos::new(2, 2),
            Pos::new(1, 2),
            Pos::new(1, 3),
            Pos::new(2, 3),
            Pos::new(3, 3),
        ]);
        g.direction = Direction::Down;
        g.food = None;
        g.step(&mut rng());
        assert_eq!(g.state(), GameState::GameOver(LoseReason::SelfCollision));
    }

    #[test]
    fn moving_into_vacating_tail_is_legal() {
        let mut g = game();
        g.snake = VecDeque::from(vec![
            Pos::new(2, 2),
            Pos::new(2, 3),
            Pos::new(1, 3),
            Pos::new(1, 2),
        ]);
        g.direction = Direction::Left;
        g.food = None;
        g.step(&mut rng());
        assert_eq!(g.state(), GameState::Playing);
        assert_eq!(g.head(), Pos::new(1, 2));
        assert_eq!(g.snake.len(), 4);
    }

    #[test]
    fn filling_the_board_wins() {
        let mut g = game();
        g.size = Size::new(2, 1);
        g.snake = VecDeque::from(vec![Pos::new(1, 0)]);
        g.direction = Direction::Left;
        g.food = Some(Pos::new(0, 0));
        g.step(&mut rng());
        assert_eq!(g.state(), GameState::Won);
        assert!(g.food.is_none());
    }
}
