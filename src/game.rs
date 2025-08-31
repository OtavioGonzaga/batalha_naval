use std::io::{stdout, Error};

use crossterm::{execute, terminal::{self, disable_raw_mode, enable_raw_mode, ClearType}};

use crate::{board::Board, ship::Point};

pub struct Game {
    pub board_a: Board,
    pub board_b: Board,
}

impl Game {
    pub fn new() -> Self {
        Game {
            board_a: Board::new(),
            board_b: Board::new(),
        }
    }

    fn print(&self) -> Result<(), Error> {
        enable_raw_mode().expect("Failed to enable raw mode");

        self.board_a.print(Point::new(0, 0))?;
        self.board_b.print(Point::new(30, 0))?;

        disable_raw_mode().expect("Failed to disable raw mode");

        Ok(())
    }

    pub fn start(&self) -> Result<(), Error> {
        execute!(stdout(), terminal::Clear(ClearType::All))?;
        self.print()?;

        Ok(())
    }
}