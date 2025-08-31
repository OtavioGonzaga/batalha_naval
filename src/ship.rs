use crossterm::style::{StyledContent, Stylize};

#[derive(Clone, Copy, PartialEq)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

impl Point {
    pub fn new(x: u16, y: u16) -> Self {
        Point { x, y }
    }
}

#[derive(Clone, Copy)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Clone)]
pub struct Ship {
    pub draw: StyledContent<&'static str>,
    pub stern: Point,
    pub size: u8,
    pub direction: Direction,
}

impl Ship {
    pub fn new(
        stern: Point,
        size: u8,
    ) -> Self {
        Ship {
            stern,
            size,
            direction: Direction::East,
            draw: match size {
                6 => "PP".on_dark_blue(),
                4 => "DD".on_dark_magenta(),
                3 => "CC".on_dark_yellow(),
                2 => "SS".on_dark_red(),
                _ => panic!("Invalid ship size"),
            },
        }
    }

    pub fn _rotate(&mut self) {
        self.direction = match self.direction {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        };
    }
}
