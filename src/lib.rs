#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pip {
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
    Five = 5,
    Six = 6,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Domino {
    pub first: Pip,
    pub second: Pip,
}

impl Domino {
    pub fn new(first: Pip, second: Pip) -> Self {
        Self { first, second }
    }

    pub fn value_sum(&self) -> u8 {
        self.first as u8 + self.second as u8
    }

    pub fn is_double(&self) -> bool {
        self.first == self.second
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedDomino {
    pub domino: Domino,
    pub pos: Position,
    pub orientation: Orientation,
}

pub struct Grid {
    pub placed_dominoes: Vec<PlacedDomino>,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub name: String,
    pub hand: Vec<Domino>,
}

impl Player {
    pub fn new<N: Into<String>>(name: N) -> Self {
        Self { name: name.into(), hand: Vec::new() }
    }
}

pub struct Game {
    pub grid: Grid,
    pub players: Vec<Player>,
    pub boneyard: Vec<Domino>,
    pub current_player: usize,
}

impl Game {
    pub fn new<N: Into<String> + Clone>(player_names: Vec<N>) -> Self {
        let mut players: Vec<Player> = player_names.into_iter().map(|n| Player::new(n)).collect();
        let mut boneyard = Self::full_set();
        // Shuffle
        use rand::seq::SliceRandom;
        let mut rng = rand::thread_rng();
        boneyard.as_mut_slice().shuffle(&mut rng);

        // Deal
        let hand_size = if players.len() <= 2 { 7 } else { 5 };
        for _ in 0..hand_size {
            for p in &mut players {
                if let Some(tile) = boneyard.pop() {
                    p.hand.push(tile);
                }
            }
        }

        Self { grid: Grid::new(), players, boneyard, current_player: 0 }
    }

    fn full_set() -> Vec<Domino> {
        let mut set = Vec::new();
        let pips = [Pip::One, Pip::Two, Pip::Three, Pip::Four, Pip::Five, Pip::Six];
        for (i, &a) in pips.iter().enumerate() {
            for &b in &pips[i..] {
                set.push(Domino::new(a, b));
            }
        }
        set
    }

    pub fn start(&mut self) -> Result<(), String> {
        // Find highest double in hands
        let mut best_idx: Option<(usize, usize, Pip)> = None; // (player_index, hand_index, pip)
        for (pi, p) in self.players.iter().enumerate() {
            for (hi, d) in p.hand.iter().enumerate() {
                if d.is_double() {
                    let pip = d.first;
                    match best_idx {
                        None => best_idx = Some((pi, hi, pip)),
                        Some((_, _, bp)) => {
                            if (pip as u8) > (bp as u8) { best_idx = Some((pi, hi, pip)); }
                        }
                    }
                }
            }
        }

        // If no double, choose highest sum domino
        let chosen = if let Some((pi, hi, _)) = best_idx {
            (pi, hi)
        } else {
            let mut alt: Option<(usize, usize, u8)> = None; // (player, hand, sum)
            for (pi, p) in self.players.iter().enumerate() {
                for (hi, d) in p.hand.iter().enumerate() {
                    let s = d.value_sum();
                    match alt {
                        None => alt = Some((pi, hi, s)),
                        Some((_, _, bs)) => if s > bs { alt = Some((pi, hi, s)); }
                    }
                }
            }
            match alt {
                Some((pi, hi, _)) => (pi, hi),
                None => return Err("No tiles to start the game".to_string()),
            }
        };

        // Remove the chosen domino from player's hand and place it at origin
        let (pi, hi) = chosen;
        let tile = self.players[pi].hand.remove(hi);
        let placed = PlacedDomino { domino: tile, pos: Position { x: 0, y: 0 }, orientation: Orientation::Horizontal };
        // First placement is always allowed by Grid::place
        self.grid.place(placed)?;
        // Current player becomes next after the one who started
        self.current_player = (pi + 1) % self.players.len();
        Ok(())
    }
}

impl Grid {
    pub fn new() -> Self {
        Self {
            placed_dominoes: Vec::new(),
        }
    }

    pub fn place(&mut self, placed: PlacedDomino) -> Result<(), String> {
        if self.placed_dominoes.is_empty() {
            self.placed_dominoes.push(placed);
            return Ok(());
        }

        // Check for overlaps
        for existing in &self.placed_dominoes {
            if self.overlaps(&placed, existing) {
                return Err("Domino overlaps with existing one".to_string());
            }
        }

        let (n1_pos, n2_pos) = self.get_occupied_cells(&placed);
        let n1_pip = placed.domino.first;
        let n2_pip = placed.domino.second;

        let mut has_connection = false;

        // Check all 4 neighbors of n1
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let neighbor_pos = Position { x: n1_pos.x + dx, y: n1_pos.y + dy };
            if neighbor_pos == n2_pos { continue; } // Skip its own second half
            if let Some(existing_pip) = self.get_pip_at(neighbor_pos) {
                if existing_pip == n1_pip {
                    has_connection = true;
                } else {
                    return Err(format!("Pip mismatch at ({}, {}): {:?} vs {:?}", n1_pos.x, n1_pos.y, n1_pip, existing_pip));
                }
            }
        }

        // Check all 4 neighbors of n2
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let neighbor_pos = Position { x: n2_pos.x + dx, y: n2_pos.y + dy };
            if neighbor_pos == n1_pos { continue; } // Skip its own first half
            if let Some(existing_pip) = self.get_pip_at(neighbor_pos) {
                if existing_pip == n2_pip {
                    has_connection = true;
                } else {
                    return Err(format!("Pip mismatch at ({}, {}): {:?} vs {:?}", n2_pos.x, n2_pos.y, n2_pip, existing_pip));
                }
            }
        }

        if !has_connection {
            return Err("Domino must be placed adjacent to an existing one".to_string());
        }

        self.placed_dominoes.push(placed);
        Ok(())
    }

    pub fn get_pip_at(&self, pos: Position) -> Option<Pip> {
        for placed in &self.placed_dominoes {
            let (p1, p2) = self.get_occupied_cells(placed);
            if pos == p1 {
                return Some(placed.domino.first);
            }
            if pos == p2 {
                return Some(placed.domino.second);
            }
        }
        None
    }

    fn get_occupied_cells(&self, placed: &PlacedDomino) -> (Position, Position) {
        let second_pos = match placed.orientation {
            Orientation::Horizontal => Position {
                x: placed.pos.x + 1,
                y: placed.pos.y,
            },
            Orientation::Vertical => Position {
                x: placed.pos.x,
                y: placed.pos.y + 1,
            },
        };
        (placed.pos, second_pos)
    }

    fn overlaps(&self, a: &PlacedDomino, b: &PlacedDomino) -> bool {
        let (a1, a2) = self.get_occupied_cells(a);
        let (b1, b2) = self.get_occupied_cells(b);
        a1 == b1 || a1 == b2 || a2 == b1 || a2 == b2
    }

    pub fn render(&self) -> String {
        if self.placed_dominoes.is_empty() {
            return "Empty Grid".to_string();
        }

        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;

        for placed in &self.placed_dominoes {
            let (p1, p2) = self.get_occupied_cells(placed);
            min_x = min_x.min(p1.x).min(p2.x);
            max_x = max_x.max(p1.x).max(p2.x);
            min_y = min_y.min(p1.y).min(p2.y);
            max_y = max_y.max(p1.y).max(p2.y);
        }

        let mut output = String::new();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if let Some(pip) = self.get_pip_at(Position { x, y }) {
                    output.push_str(&format!(" {} ", pip as u8));
                } else {
                    output.push_str(" . ");
                }
            }
            output.push('\n');
        }
        output
    }
}