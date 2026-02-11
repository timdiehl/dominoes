use dominoes::Game;

fn main() {
    println!("Starting Dominoes Game");

    let player_names = vec!["Alice", "Bob"];
    let mut game = Game::new(player_names);

    match game.start() {
        Ok(()) => {
            println!("Game started. First tile placed. Current player index: {}", game.current_player);
            println!("\nGrid:\n{}", game.grid.render());
        }
        Err(e) => eprintln!("Failed to start game: {}", e),
    }
}
