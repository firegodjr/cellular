use std::time::Duration;
use std::io::{self, Stdout, Write, stdout};
use crossterm::cursor::{MoveToColumn, MoveToRow};
use crossterm::event::{DisableFocusChange, DisableMouseCapture, EnableFocusChange, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind, poll, read};
use crossterm::style::Stylize;
use crossterm::terminal::{ self, Clear, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode };
use crossterm::{execute, queue, style};

fn main() -> io::Result<()> {
    let (width, height) = terminal::size()
        .expect("Failed to get terminal size");
    let mut game_state: Vec<Vec<bool>> = create_game_state(width, height);
    let mut stdout = stdout();


    // line in center of game_state
    for x in 1..game_state.len()-1 {
        game_state[x][32] = true;
    }

    const QUADS: [char; 16] = [
        ' ', '▗', '▖', '▄', '▝', '▐', '▞', '▟', 
        '▘', '▚', '▌', '▙', '▀', '▜', '▛', '█'
    ];

    const B: u16 = mask(3);
    const S: u16 = mask(2) | mask(3);

    enable_raw_mode()?;
    execute!(stdout, 
        EnterAlternateScreen,
        EnableMouseCapture,
        EnableFocusChange,
        )
        .expect("Failed to init terminal");
    loop {
        draw(&mut stdout, &QUADS, &game_state);
        game_state = step(B, S, &game_state);

        // TODO: This should be in its own thread, it short-circuits on input so framerate speeds
        // up when wiggling the mouse
        if poll(Duration::from_millis(33))? {
            match read()? {
                Event::Key(event) => { 
                    if event.is_press() && (event.code == KeyCode::Char('q') || event.code == KeyCode::Char('c')) {
                        break;
                    }
                }
                Event::FocusGained => {},
                Event::FocusLost => {},
                Event::Mouse(mouse_event) => {
                    if mouse_event.kind == MouseEventKind::Drag(MouseButton::Left) {
                        mouse_pencil(mouse_event.column, mouse_event.row, &mut game_state);
                    }
                },
                Event::Paste(_) => {},
                Event::Resize(cols, rows) => {
                    // execute!(stdout, SetSize(cols, rows))?;
                    game_state = resize_game_state(cols, rows, &mut game_state);
                    println!("Resized!");
                    execute!(stdout, 
                        Clear(terminal::ClearType::All),
                        MoveToColumn(0),
                        MoveToRow(0)
                        )?;
                },
            }
        }
    }
    execute!(stdout, 
        LeaveAlternateScreen,
        DisableMouseCapture,
        DisableFocusChange,
        )
        .expect("Failed to cleanup terminal");
    disable_raw_mode()?;

    return Ok(());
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
            next_state[x][y] = (rule & mask(count)) != 0;
        }
    }

    return next_state;
}

fn draw(stdout: &mut Stdout, chars: &[char; 16], game_state: &Vec<Vec<bool>>) {
    let mut string = String::with_capacity(game_state[0].len() * game_state.len());

    for y in (1..game_state[0].len()-1).step_by(2) {
        if y > 0 { 
            // string.push('\n') 
        };
        for x in (1..game_state.len()-1).step_by(2) {
            let mut lookup = 0;
            lookup |= if game_state[x+1][y+1] {1} else {0};
            lookup |= (if game_state[x][y+1] {1} else {0}) << 1;
            lookup |= (if game_state[x+1][y] {1} else {0}) << 2;
            lookup |= (if game_state[x][y] {1} else {0}) << 3;

            string.push(chars[lookup]);
        }
    }
    queue!(stdout, terminal::Clear(terminal::ClearType::All), style::PrintStyledContent(string.yellow()))
        .expect("Failed to queue");
    stdout.flush()
        .expect("Failed to flush");
}

fn mouse_pencil(mouse_x: u16, mouse_y: u16, game_state: &mut Vec<Vec<bool>>) {
    let offsetx: usize = (mouse_x*2) as usize;
    let offsety: usize = (mouse_y*2) as usize;

    game_state[offsetx][offsety] = true;
    game_state[offsetx+1][offsety] = true;
    game_state[offsetx][offsety+1] = true;
    game_state[offsetx+1][offsety+1] = true;
}

fn create_game_state(cols: u16, rows: u16) -> Vec<Vec<bool>> {
    return vec![vec![false; (rows*2 + 2).into()]; (cols*2 + 2).into()];
}

fn resize_game_state(cols: u16, rows: u16, game_state: &mut Vec<Vec<bool>>) -> Vec<Vec<bool>> {
    let mut new_game_state: Vec<Vec<bool>> = create_game_state(cols, rows);
    game_state
        .iter()
        .zip(new_game_state.iter_mut())
        .for_each(|(old_column, new_column)| {
            old_column
                .iter()
                .zip(new_column.iter_mut())
                .for_each(|(old_cell, new_cell)| {
                    *new_cell = *old_cell;
                });
        });

    return new_game_state;
}

const fn mask(bit: u8) -> u16 {
    1 << bit
}
