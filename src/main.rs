use std::{collections::HashSet, thread::sleep, time};
use console::Term;

fn main() {
    let term = Term::stdout();
    let (height, width) = Term::size(&term);
    let mut game_state: Vec<Vec<bool>> = vec![vec![false; (height*2 + 2 - 4).into()]; (width*2 + 2).into()];

    // line in center of game_state
    for x in 1..game_state.len()-1 {
        game_state[x][32] = true;
    }

    const QUADS: [char; 16] = [
        ' ', '▗', '▖', '▄', '▝', '▐', '▞', '▟', 
        '▘', '▚', '▌', '▙', '▀', '▜', '▛', '█'
    ];

    const B: u16 = MASK(3);
    const S: u16 = MASK(2) | MASK(3);

    loop {
        draw(&term, &QUADS, &game_state);
        // term.read_key()
        //     .expect("Failed to read key");
        // sleep(time::Duration::from_millis(17));
        game_state = step(B, S, &game_state);
    }

}

fn step(b: u16, s: u16, game_state: &Vec<Vec<bool>>) -> Vec<Vec<bool>> {
    let mut next_state: Vec<Vec<bool>> = vec![vec![false; game_state[0].len()]; game_state.len()];
    for y in 1..game_state[0].len()-1 {
        for x in 1..game_state.len()-1 {
            let mut count: u8 = 0;
            if game_state[x-1][y-1] { count += 1 }
            if game_state[x][y-1] { count += 1 }
            if game_state[x+1][y-1] { count += 1 }
            if game_state[x-1][y] { count += 1 }
            if game_state[x+1][y] { count += 1 }
            if game_state[x-1][y+1] { count += 1 }
            if game_state[x][y+1] { count += 1 }
            if game_state[x+1][y+1] { count += 1 }

            // Compare 
            let rule = if game_state[x][y] { s } else { b };
            next_state[x][y] = (rule & MASK(count)) != 0;
        }
    }

    next_state
}

fn draw(term: &Term, chars: &[char; 16], game_state: &Vec<Vec<bool>>) {
    let mut string = String::with_capacity(game_state[0].len() * game_state.len());

    for y in (1..game_state[0].len()-1).step_by(2) {
        if y > 0 { 
            string.push('\n') 
        };
        for x in (1..game_state.len()-1).step_by(2) {
            let mut lookup = 0;
            lookup |= (if game_state[x+1][y+1] {1} else {0});
            lookup |= (if game_state[x][y+1] {1} else {0}) << 1;
            lookup |= (if game_state[x+1][y] {1} else {0}) << 2;
            lookup |= (if game_state[x][y] {1} else {0}) << 3;

            string.push(chars[lookup]);
        }
    }
    term.clear_screen()
        .expect("Failed to clear screen");
    term.write_line(&string)
        .expect("Failed to write to terminal");
}

const fn MASK(bit: u8) -> u16 {
    1 << bit
}
