use std::sync::mpsc;
use std::{thread, time};
use std::time::Duration;
use std::io::{self, Stdout, Write, stdout};
use crossterm::{
    cursor::{MoveToColumn, MoveToRow},
    event::{DisableFocusChange, DisableMouseCapture, EnableFocusChange, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind, read},
    terminal::{self, Clear, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    style::{self, Stylize},
    execute, queue
};

use crate::utils::messaging::*;

mod utils;

fn main() -> io::Result<()> {
    let frame_time = Duration::from_micros(16_667);
    let (width, height) = terminal::size()
        .expect("Failed to get terminal size");

    const QUADS: [char; 16] = [
        ' ', '▗', '▖', '▄', '▝', '▐', '▞', '▟', 
        '▘', '▚', '▌', '▙', '▀', '▜', '▛', '█'
    ];

    // Define input and render threads
    let (input_tx, input_rx) = mpsc::channel::<Message>();
    let (kill_tx, kill_rx) = mpsc::channel::<bool>();
    let _input_thread = thread::spawn(move || -> io::Result<()> {
        loop {
            match read()? {
                Event::Key(event) => { 
                    if event.is_press() && (event.code == KeyCode::Char('q') || event.code == KeyCode::Char('c')) {
                        input_tx.send(Message::Quit).ok();
                    }
                }
                Event::FocusGained => {},
                Event::FocusLost => {},
                Event::Mouse(mouse_event) => {
                    if mouse_event.kind == MouseEventKind::Drag(MouseButton::Left) {
                        input_tx.send(Message::Pencil(ScreenCoords { x: mouse_event.column, y: mouse_event.row })).ok();
                    }
                },
                Event::Paste(_) => {},
                Event::Resize(cols, rows) => {
                    input_tx.send(Message::Resize(ScreenCoords { x: cols, y: rows })).ok();
                },
            }

            match kill_rx.try_recv() {
                Ok(value) => if value == true { break },
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => break,
            }
        }

        return Ok(());
    });

    let mut stdout = stdout();
    let mut game_state: Vec<Vec<bool>> = create_game_state(width, height);

    // ## INIT ##
    // line in center of game_state
    for x in 1..game_state.len()-1 {
        game_state[x][32] = true;
    }
    const B: u16 = mask(3);
    const S: u16 = mask(2) | mask(3);

    enable_raw_mode()?;

    // Pre-loop terminal prep
    execute!(stdout, 
        crossterm::cursor::Hide,
        EnterAlternateScreen,
        EnableMouseCapture,
        EnableFocusChange,
        )
        .expect("Failed to init terminal");

    // ## LOOP ##
    loop {
        let frame_start = time::Instant::now();

        let mut quit = false;
        // Handle messages between threads
        for value in input_rx.try_iter() {
            match value {
                Message::Resize(screen_coords) => {
                    execute!(stdout, 
                        Clear(terminal::ClearType::All),
                        MoveToColumn(0),
                        MoveToRow(0)
                        )?;
                    game_state = resize_game_state(screen_coords.x, screen_coords.y, &mut game_state);
                },
                Message::Pencil(screen_coords) => {
                    mouse_pencil(screen_coords.x, screen_coords.y, &mut game_state);
                },
                Message::Quit => { quit = true },
            }
        }
        if quit { break }

        // Perform render/update
        draw(&mut stdout, &QUADS, &game_state);
        game_state = step(B, S, &game_state);

        // Prevent calculations from impacting framerate
        let elapsed = frame_start.elapsed();
        if elapsed < frame_time {
            thread::sleep(frame_time - elapsed);
        }
    }

    // ## CLEANUP ##
    execute!(stdout, 
        crossterm::cursor::Show,
        LeaveAlternateScreen,
        DisableMouseCapture,
        DisableFocusChange,
        )
        .expect("Failed to cleanup terminal");
    disable_raw_mode()?;
    kill_tx.send(true).ok();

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
    let mut frame = String::with_capacity(game_state[0].len() * game_state.len());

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

            frame.push(chars[lookup]);
        }
    }
    queue!(stdout, crossterm::cursor::MoveTo(0, 0), style::PrintStyledContent(frame.yellow()))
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
