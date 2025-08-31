use crate::ship::{Direction, Point, Ship};
use crossterm::{
    QueueableCommand,
    cursor::MoveTo,
    style::{PrintStyledContent, StyledContent, Stylize},
};
use std::io::{Error, Write, stdout};

pub struct Board {
    width: u8,
    height: u8,
    ships: Vec<Ship>,
    points_hit: Vec<Point>,
}

impl Board {
    pub fn new() -> Self {
        Board {
            width: 10,
            height: 10,
            ships: vec![
                Ship::new(Point::new(1, 1), 6),
                Ship::new(Point::new(1, 3), 4),
                Ship::new(Point::new(1, 6), 3),
                Ship::new(Point::new(1, 8), 2),
            ],
            points_hit: vec![Point::new(1, 1), Point::new(2, 2), Point::new(3, 3)],
        }
    }

    pub fn print(&self, start: Point) -> Result<(), Error> {
        let mut out = stdout();

        // 🔹 1) Cabeçalho com letras (A, B, C...) no topo
        out.queue(MoveTo(start.x, start.y))?;
        out.queue(PrintStyledContent("  ".to_string().reset()))?;
        for x in 0..self.width {
            let label = format!(" {}", (b'A' + x) as char);
            out.queue(PrintStyledContent(label.reset()))?;
        }

        // 🔹 2) Corpo da grade
        for y in 0..self.height {
            // Cursor no início da linha (esquerda da grade)
            out.queue(MoveTo(start.x, start.y + y as u16 + 1))?;

            // Número da linha
            let row_label = format!("{:2}", y + 1);
            out.queue(PrintStyledContent(row_label.reset()))?;

            for x in 0..self.width {
                let point = Point::new(x as u16 + start.x, y as u16 + start.y);
                let mut occupied = false;

                let mut ships_clone: Vec<Ship> = self.ships.clone();
                ships_clone.iter_mut().for_each(|s| {
                    s.stern.x += start.x;
                    s.stern.y += start.y;
                });

                // Verificar se ponto pertence a um navio
                for ship in ships_clone {
                    for i in 0..ship.size {
                        let ship_point = match ship.direction {
                            Direction::North => Point::new(ship.stern.x, ship.stern.y - i as u16),
                            Direction::East => Point::new(ship.stern.x + i as u16, ship.stern.y),
                            Direction::South => Point::new(ship.stern.x, ship.stern.y + i as u16),
                            Direction::West => Point::new(ship.stern.x - i as u16, ship.stern.y),
                        };
                        if ship_point.x == point.x && ship_point.y == point.y {
                            out.queue(PrintStyledContent(ship.draw))?;
                            occupied = true;
                            break;
                        }
                    }
                    if occupied {
                        break;
                    }
                }

                if !occupied {
                    out.queue(PrintStyledContent("  ".on_blue()))?;
                }
            }

            // Número da linha do lado direito
            let row_label = format!(" {:2}", y + 1);
            out.queue(PrintStyledContent(row_label.reset()))?;
        }

        // 🔹 3) Rodapé com letras novamente
        out.queue(MoveTo(start.x, start.y + self.height as u16 + 1))?;
        out.queue(PrintStyledContent("  ".reset()))?;
        for x in 0..self.width {
            let label = format!(" {}", (b'A' + x) as char);
            out.queue(PrintStyledContent(label.reset()))?;
        }
        for hit in &self.points_hit {
            // Posição lógica (dentro da grade)
            let x = hit.x;
            let y = hit.y;

            // Posição de renderização no terminal
            let cursor_x = start.x + 2 + (x as u16 * 2); // +2 pelo índice da linha, *2 porque cada célula = 2 colunas
            let cursor_y = start.y + 1 + y as u16; // +1 pelo cabeçalho

            // Verifica se esse ponto é navio ou água
            let mut bg_style: StyledContent<&str> = "  ".on_blue(); // default: água
            for ship in &self.ships {
                for i in 0..ship.size {
                    let ship_point = match ship.direction {
                        Direction::North => Point::new(ship.stern.x, ship.stern.y - i as u16),
                        Direction::East => Point::new(ship.stern.x + i as u16, ship.stern.y),
                        Direction::South => Point::new(ship.stern.x, ship.stern.y + i as u16),
                        Direction::West => Point::new(ship.stern.x - i as u16, ship.stern.y),
                    };
                    if ship_point.x == x && ship_point.y == y {
                        bg_style = ship.draw; // usa o mesmo estilo do navio
                        break;
                    }
                }
            }

            out.queue(MoveTo(cursor_x, cursor_y))?;
            out.queue(PrintStyledContent(
                "💥💥".on(bg_style.style().background_color.unwrap()),
            ))?;
        }

        // 🔹 4) Flush
        out.flush()?;

        Ok(())
    }
}
