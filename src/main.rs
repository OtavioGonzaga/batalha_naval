mod board;
mod game;
mod ship;

use std::io::{Error, Write};
use std::io::{Read, stdin, stdout};

use crossterm::terminal::disable_raw_mode;

use crate::game::Game;

struct DisableRawMode;

impl Drop for DisableRawMode {
    fn drop(&mut self) {
        disable_raw_mode().expect("Failed to disable raw mode");
    }
}

fn main() -> Result<(), Error> {
    let _ = DisableRawMode {};
    let mut stdout = stdout();
    let mut stdin = stdin();

    let game: Game = Game::new();

    game.start()?;

    stdout.flush()?;

    println!();

    disable_raw_mode().expect("Failed to disable raw mode");

    stdin.read(&mut [])?;

    Ok(())
}
