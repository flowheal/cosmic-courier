use std::io::{self, Write};

const WIDTH: usize = 24;
const HEIGHT: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: usize,
    y: usize,
}

struct Game {
    player: Point,
    crystals: Vec<Point>,
    enemies: Vec<Point>,
    fuel: i32,
    score: u32,
    turn: u32,
    state: u32,
}

impl Game {
    fn new() -> Self {
        let mut game = Self {
            player: Point { x: 2, y: HEIGHT / 2 },
            crystals: vec![
                Point { x: 20, y: 2 },
                Point { x: 16, y: 9 },
                Point { x: 8, y: 3 },
                Point { x: 21, y: 10 },
            ],
            enemies: vec![Point { x: 12, y: 3 }, Point { x: 18, y: 7 }],
            fuel: 60,
            score: 0,
            turn: 0,
            state: 0,
        };
        game.ensure_exit();
        game
    }

    fn ensure_exit(&mut self) {
        if self.crystals.is_empty() {
            self.crystals.push(Point { x: 22, y: 1 });
        }
    }

    fn move_player(&mut self, dx: i32, dy: i32) -> bool {
        let x = self.player.x as i32 + dx;
        let y = self.player.y as i32 + dy;
        if x < 0 || y < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
            return false;
        }

        self.player = Point {
            x: x as usize,
            y: y as usize,
        };
        self.fuel -= 1;
        self.turn += 1;

        if let Some(index) = self.crystals.iter().position(|crystal| *crystal == self.player) {
            self.crystals.swap_remove(index);
            self.score += 100;
            self.fuel += 12;
            if self.crystals.is_empty() {
                self.state = 1;
                return true;
            }
        }

        if self.enemies.contains(&self.player) {
            self.state = 2;
        } else if self.fuel <= 0 {
            self.state = 3;
        } else if self.turn % 2 == 0 {
            self.move_enemies();
            if self.enemies.contains(&self.player) {
                self.state = 2;
            }
        }
        true
    }

    fn move_enemies(&mut self) {
        for enemy in &mut self.enemies {
            let dx = (self.player.x as i32 - enemy.x as i32).signum();
            let dy = (self.player.y as i32 - enemy.y as i32).signum();
            let nx = (enemy.x as i32 + dx).clamp(0, WIDTH as i32 - 1) as usize;
            let ny = (enemy.y as i32 + dy).clamp(0, HEIGHT as i32 - 1) as usize;

            if dx != 0 {
                enemy.x = nx;
            } else if dy != 0 {
                enemy.y = ny;
            }
        }
    }

    fn render(&self) {
        print!("\x1b[2J\x1b[H");
        println!("COSMIC COURIER  |  score: {:04}  fuel: {:02}", self.score, self.fuel);
        println!("Collect every crystal. Avoid the red drifters.");
        println!("+{}+", "-".repeat(WIDTH));

        for y in 0..HEIGHT {
            print!("|");
            for x in 0..WIDTH {
                let point = Point { x, y };
                let symbol = if point == self.player {
                    '@'
                } else if self.enemies.contains(&point) {
                    'X'
                } else if self.crystals.contains(&point) {
                    '*'
                } else {
                    ' '
                };
                print!("{symbol}");
            }
            println!("|");
        }
        println!("+{}+", "-".repeat(WIDTH));
        println!("Move: W A S D / I J K L  |  Quit: Q");
        print!("Command> ");
        io::stdout().flush().ok();
    }
}

fn main() {
    let mut game = Game::new();

    loop {
        game.render();
        if game.state != 0 {
            match game.state {
                1 => println!("MISSION COMPLETE! Final score: {}", game.score),
                2 => println!("SHIP LOST! The drifters caught you. Final score: {}", game.score),
                3 => println!("OUT OF FUEL! Final score: {}", game.score),
                _ => {}
            }
            println!("Run the program again to launch another mission.");
            break;
        }

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }
        match input.trim().to_ascii_lowercase().as_str() {
            "w" | "i" => { game.move_player(0, -1); }
            "s" | "k" => { game.move_player(0, 1); }
            "a" | "j" => { game.move_player(-1, 0); }
            "d" | "l" => { game.move_player(1, 0); }
            "q" => break,
            "" => {}
            _ => println!("Unknown command."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cannot_move_outside_map() {
        let mut game = Game::new();
        game.player = Point { x: 0, y: 0 };
        assert!(!game.move_player(-1, 0));
        assert_eq!(game.player, Point { x: 0, y: 0 });
    }

    #[test]
    fn collecting_crystal_increases_score_and_fuel() {
        let mut game = Game::new();
        game.player = Point { x: 19, y: 2 };
        game.crystals = vec![Point { x: 20, y: 2 }];
        assert!(game.move_player(1, 0));
        assert_eq!(game.score, 100);
        assert!(game.fuel > 60);
        assert!(game.crystals.is_empty());
        assert_eq!(game.state, 1);
    }

    #[test]
    fn enemies_can_catch_player() {
        let mut game = Game::new();
        game.player = Point { x: 6, y: 5 };
        game.enemies = vec![Point { x: 5, y: 5 }];
        game.turn = 1;
        game.move_player(-1, 0);
        assert_eq!(game.state, 2);
    }
}
