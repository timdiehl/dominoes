use dominoes::{Domino, Pip, Grid, PlacedDomino, Position, Orientation};

fn main() {
    println!("Starting Dominos");
    let mut grid = Grid::new();

    let d1 = Domino::new(Pip::One, Pip::Six);
    let p1 = PlacedDomino {
        domino: d1,
        pos: Position { x: 0, y: 0 },
        orientation: Orientation::Horizontal,
    };
    println!("Placing first domino: {:?}", d1);
    grid.place(p1).unwrap();
    println!("{}", grid.render());

    // d1 is at (0,0) [1] and (1,0) [6]
    // Let's connect a (6,3) domino to the (1,0) [6] end.
    // We can place it at (2,0) Horizontal, so its cells are (2,0) [6] and (3,0) [3]
    let d2 = Domino::new(Pip::Six, Pip::Three);
    let p2 = PlacedDomino {
        domino: d2,
        pos: Position { x: 2, y: 0 },
        orientation: Orientation::Horizontal,
    };
    println!("Placing second domino: {:?}", d2);
    grid.place(p2).unwrap();
    println!("{}", grid.render());

    // Now we have (0,0) [1], (1,0) [6], (2,0) [6], (3,0) [3]
    // Let's connect a (3,2) domino to the (3,0) [3] end.
    // We can place it at (3,1) Vertical, so its cells are (3,1) [3] and (3,2) [2]
    let d3 = Domino::new(Pip::Three, Pip::Two);
    let p3 = PlacedDomino {
        domino: d3,
        pos: Position { x: 3, y: 1 },
        orientation: Orientation::Vertical,
    };
    println!("Placing third domino: {:?}", d3);
    grid.place(p3).unwrap();
    println!("{}", grid.render());
}
