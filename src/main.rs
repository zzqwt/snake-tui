//! `snake-tui` — a polished terminal Snake game.

mod app;
mod game;
mod score;
mod ui;

use std::io::{self, stdout, Stdout};
use std::time::Duration;

use crossterm::event::{self, Event, KeyEventKind};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::{cursor, execute};
use rand::Rng;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use app::App;
use ui::Theme;

type Tui = Terminal<CrosstermBackend<Stdout>>;

struct Args {
    ascii: bool,
    seed: Option<u64>,
}

impl Args {
    fn parse() -> Self {
        let mut args = Self {
            ascii: false,
            seed: None,
        };
        let mut iter = std::env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--ascii" => args.ascii = true,
                "--seed" => {
                    if let Some(value) = iter.next() {
                        args.seed = value.parse().ok();
                    }
                }
                "--help" | "-h" => {
                    print_help();
                    std::process::exit(0);
                }
                "--version" | "-V" => {
                    println!("snake-tui {}", env!("CARGO_PKG_VERSION"));
                    std::process::exit(0);
                }
                other if other.starts_with("--seed=") => {
                    args.seed = other["--seed=".len()..].parse().ok();
                }
                other => {
                    eprintln!("unknown option: {other}\n");
                    print_help();
                    std::process::exit(2);
                }
            }
        }
        args
    }
}

fn print_help() {
    println!(
        "snake-tui {}\n\n\
         A polished terminal Snake game.\n\n\
         Usage: snake-tui [OPTIONS]\n\n\
         Options:\n\
         \x20 --ascii        Use plain ASCII glyphs\n\
         \x20 --seed <u64>   Seed the random number generator\n\
         \x20 -h, --help     Print this help\n\
         \x20 -V, --version  Print the version",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let seed = args.seed.unwrap_or_else(|| rand::thread_rng().gen::<u64>());
    let saved_high = score::load();
    let mut app = App::new(seed, saved_high);
    let theme = Theme::new(args.ascii, std::env::var_os("NO_COLOR").is_none());

    let mut terminal = init_terminal()?;
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        default_hook(info);
    }));

    let result = run(&mut terminal, &mut app, theme, saved_high);
    restore_terminal();
    result
}

fn init_terminal() -> io::Result<Tui> {
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen, cursor::Hide)?;
    Terminal::new(CrosstermBackend::new(stdout()))
}

fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(stdout(), LeaveAlternateScreen, cursor::Show);
}

fn run(terminal: &mut Tui, app: &mut App, theme: Theme, mut saved_high: u32) -> io::Result<()> {
    loop {
        terminal.draw(|frame| ui::draw(frame, app, theme))?;
        app.update();

        if app.high_score > saved_high {
            score::save(app.high_score);
            saved_high = app.high_score;
        }

        if app.quit {
            return Ok(());
        }

        let timeout = app.time_until_tick().min(Duration::from_millis(100));
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                    app.handle_key(key.code);
                }
            }
        }
    }
}
