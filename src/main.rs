use dominoes::{Game, Position, Orientation};

fn main() {
    println!("Starting Dominoes Game");

    let player_names = vec!["Alice", "Bob"];
    let mut game = Game::new(player_names);

    match game.start() {
        Ok(()) => {
            println!("Game started. First tile placed.");
            println!("\nGrid:\n{}", game.grid.render());

            let current = game.current_player;
            println!("Current player: {} ({})", current, game.players[current].name);

            // Try to make a move automatically for Alice/Bob
            let pip00 = game.grid.get_pip_at(Position { x: 0, y: 0 }).unwrap();
            let pip10 = game.grid.get_pip_at(Position { x: 1, y: 0 }).unwrap();

            let mut moved = false;
            let hand = game.players[current].hand.clone();
            for (i, tile) in hand.iter().enumerate() {
                if tile.second == pip00 {
                    game.play_tile(current, i, Position { x: -2, y: 0 }, Orientation::Horizontal, false).expect("Move failed");
                    moved = true;
                } else if tile.first == pip00 {
                    game.play_tile(current, i, Position { x: -2, y: 0 }, Orientation::Horizontal, true).expect("Move failed");
                    moved = true;
                } else if tile.first == pip10 {
                    game.play_tile(current, i, Position { x: 2, y: 0 }, Orientation::Horizontal, false).expect("Move failed");
                    moved = true;
                } else if tile.second == pip10 {
                    game.play_tile(current, i, Position { x: 2, y: 0 }, Orientation::Horizontal, true).expect("Move failed");
                    moved = true;
                }

                if moved {
                    println!("Player {} played {:?}", game.players[current].name, tile);
                    println!("\nUpdated Grid:\n{}", game.grid.render());
                    break;
                }
            }

            if !moved {
                println!("No valid moves for {} this turn.", game.players[current].name);
            }
        }
        Err(e) => eprintln!("Failed to start game: {}", e),
    }
}
