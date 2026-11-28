use ratatui::{
   crossterm::{event::{self, KeyCode}, execute}, layout::{Constraint, Layout, Rect}, style::{Color, Style}, widgets::{Block, Borders, Paragraph},
};
use std::rc::Rc;
use ratatui::Frame;
use ratatui::crossterm::event::{ Event, DisableMouseCapture, EnableMouseCapture, MouseEventKind};

use std::error::Error;
use std::{fs, io};

fn main() -> Result<(), Box<dyn Error>> {
    let mut command = String::new();
    let mut draw_sections = false;
    let mut scroll: u16 = 0;
    let data = fs::read("name of binary file")?;

    let hex_text: String = data
        .iter()
        .enumerate()
        .map(|(i, b)| {
            if (i + 1) % 32 == 0 {
                format!("{:02X} \n", b)
            } else {
                format!("{:02X} ", b)
            }
        })
    .collect();

    let data_str: String = data.iter().enumerate().flat_map(|(i, &c)| {
        let ch = if c.is_ascii_graphic() || c == b' ' {
            c as char
        } else {
            '.'
        };

        if (i + 1) % 32 == 0 {
            vec![ch, '\n']
        } else {
            vec![ch]
        }
    }).collect();
    ratatui::run(|terminal| {
        execute!(io::stdout(), EnableMouseCapture).unwrap();

        loop {
            terminal.draw(|frame| {
                let chunks = Layout::vertical([
                    Constraint::Min(0),
                    Constraint::Length(3),
                ]).split(frame.area());

                let hor = Layout::horizontal([
                    Constraint::Percentage(60),
                    Constraint::Percentage(40),
                ]).split(chunks[0]);
                let z = format!("> {}", command);
                let input_box = Paragraph::new(z)
                    .style(Style::default().fg(Color::Yellow))
                    .block(Block::default()
                    .borders(Borders::ALL)
                );
                frame.render_widget(input_box, chunks[1]);
                if draw_sections {
                    let _ = print_sections(frame, hor, scroll, &hex_text, &data_str);
                }
            }).unwrap();
            match event::read().unwrap() {
                Event::Key(key) => match key.code {
                    KeyCode::Char(c) => { command.push(c); }
                    KeyCode::Backspace => { command.pop(); }
                    KeyCode::PageDown => { scroll = scroll.saturating_add(1); }
                    KeyCode::PageUp => { scroll = scroll.saturating_sub(1); }
                    KeyCode::Enter => {
                        match command.as_str() {
                            "exit" => break,
                            "sections" => { draw_sections = true }
                            "clear" => { draw_sections = false }
                             _ => {},
                        }
                        command.clear();
                    }
                    _ => {}
                }
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::ScrollDown => {
                        scroll = scroll.saturating_add(1);
                    }
                    MouseEventKind::ScrollUp => {
                        scroll = scroll.saturating_sub(1);
                    }
                    _ => {}
                }
                 _ => {}
            }
        }
    });
    execute!(io::stdout(), DisableMouseCapture)?;
    Ok(())
}

fn print_sections(frame: &mut Frame, area: Rc<[Rect]>, scroll: u16, hex_text: &str, data_str: &str) -> Result<(), Box<dyn Error>> {
    let paragraph = Paragraph::new(hex_text)
        .wrap(ratatui::widgets::Wrap { trim: false })
        .block(Block::bordered().title(format!("Hex Dump (scroll: {})", scroll)))
        .scroll((scroll, 0));
    frame.render_widget(paragraph, area[0]);
    let p2 = Paragraph::new(data_str).block(Block::bordered())
        .scroll((scroll, 0));
    frame.render_widget(p2, area[1]);

    Ok(())
}