use std::collections::HashMap;
use std::{io};

use ratatui::crossterm::{event::EnableMouseCapture, execute};
use ratatui::layout::{Constraint, Position};
use ratatui::layout::Layout;
use ratatui::widgets::Paragraph;
use ratatui::style::Color;
use ratatui::widgets::Block;
use ratatui::style::Style;
use ratatui::widgets::Borders;
use ratatui::crossterm::event::KeyCode;
use ratatui::crossterm::event::{MouseEventKind, DisableMouseCapture};
use ratatui::crossterm::event::Event;
use ratatui::crossterm::event;
use ratatui::layout::Rect;
use ratatui::crossterm::cursor::SetCursorStyle;


use std::rc::Rc;
use ratatui::Frame;
use std::error::Error;
use std::fs;


enum AppError {
    NoneFile,
    WrongPath,
}

impl AppError {
    fn as_text(&self) -> &'static str {
        match self {
            AppError::NoneFile => { "Don't have a file to analyze" },
            AppError::WrongPath => { "Wrong path" },
        }
    }
}

pub struct App {
    pub file_name: Option<String>,
    pub data: Option<Vec<u8>>,
}

impl App {
    pub fn new() -> Self {
        Self { file_name: None, data: None }
    }

    pub fn run(mut self) {
        let mut command = String::new();
        let mut draw_sections: HashMap<&str, bool> = HashMap::new();
        let mut scroll: u16 = 0;
        let mut errors: Vec<AppError> = Vec::new();
        if self.file_name == None {
            errors.push(AppError::NoneFile);
        }

        ratatui::run(|terminal| {
            execute!(io::stdout(), EnableMouseCapture).unwrap();
            execute!(io::stdout(), SetCursorStyle::BlinkingUnderScore).unwrap();
            //Don't setup specific color of cursor under score because,
            //i dont't know how to get color of original system cursor color
            //to setup it back.
            //write!(stdout(), "\x1b]12;#c47e00\x07").unwrap();
            loop {
                terminal.draw(|frame| { 
                    let chunks = Self::init_basic_layout(frame, &command);
                    if !errors.is_empty() {
                        App::print_error(&errors, chunks[0], frame);
                    }

                    if !draw_sections.is_empty() {
                        if draw_sections["draw_sections"] == true {
                            if let Some(data) = &self.data {
                                let _ = App::print_sections(frame, chunks[0], scroll, data);
                            }
                        }
                    }
                }).unwrap();

                let ret = self.match_event(event::read(), &mut command, &mut scroll, &mut draw_sections, &mut errors);
                if ret == 1 {
                    break
                }

                //All events wait in queue are just ignore
                while event::poll(std::time::Duration::ZERO).unwrap() {
                    let _ = event::read().unwrap();
                }
            }
        })
    }

    fn print_error(err: &Vec<AppError>, chunk: Rect, frame: &mut Frame) {
        let cut = Layout::vertical([
            Constraint::Length(err.len() as u16),
            Constraint::Min(0),
        ]).split(chunk);

        let mut p: Paragraph<'_>;
        for (i, e) in err.iter().enumerate() {
            p = Paragraph::new(e.as_text());
            frame.render_widget(p, cut[i]);
        }
    }

    fn init_basic_layout(frame: &mut Frame, command: &String) -> Rc<[Rect]> {
        let chunks = Layout::vertical([
            Constraint::Min(0),
            Constraint::Length(3),
        ]).split(frame.area());
        let z = format!("> {}", command);
        let input_box = Paragraph::new(z)
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default()
            .borders(Borders::ALL)
        );
        let x = chunks[1].x + command.chars().count() as u16 + 2;
        let y = chunks[1].y + 1;
        frame.set_cursor_position(Position::new(x, y));
        frame.render_widget(input_box, chunks[1]);
        chunks
    }

    fn match_event(&mut self, event: std::io::Result<Event>, command: &mut String, scroll: &mut u16, draw_sections: &mut HashMap<&str, bool>,
    errors: &mut Vec<AppError>) -> u16 {
        match event.unwrap() {
            Event::Key(key) => match key.code {
                KeyCode::Char(c) => { command.push(c); }
                KeyCode::Backspace => { command.pop(); }
                KeyCode::PageDown => { *scroll = scroll.saturating_add(1); }
                KeyCode::PageUp => { *scroll = scroll.saturating_sub(1); }
                KeyCode::Enter => {
                    match command.as_str() {
                        "exit" => {
                            execute!(io::stdout(), DisableMouseCapture).unwrap();
                            execute!(io::stdout(), SetCursorStyle::DefaultUserShape).unwrap();
                            return 1;
                        },
                        "sections" => { draw_sections.insert("draw_sections", true);  }
                        "clear" => { draw_sections.insert("draw_sections", false);  }
                        cmd if cmd.starts_with("open") => {
                            let path = cmd.strip_prefix("open").unwrap().trim();
                            match fs::read(path) {
                                Ok(data) => {
                                    self.data = Some(data);
                                    errors.clear();
                                },
                                Err(_) => {
                                    if !errors.iter().any(|e| matches!(e, AppError::WrongPath)) {
                                        errors.push(AppError::WrongPath);
                                    }
                                },
                            }
                        },
                        _ => {},
                    }
                    command.clear();
                }
                _ => {}
            }
            Event::Mouse(mouse) => match mouse.kind {
                MouseEventKind::ScrollDown => {
                    *scroll = scroll.saturating_add(1);
                }
                MouseEventKind::ScrollUp => {
                    *scroll = scroll.saturating_sub(1);
                }
                _ => {}
            }
            _ => {}
        }
        0
    }

    fn print_sections(frame: &mut Frame, chunk: Rect, scroll: u16, data: &Vec<u8>) -> Result<(), Box<dyn Error>> {
        let height = chunk.height;
        let mut start = scroll*32;
        let mut end = start + height*32;
        if end > data.len() as u16 {
            start = data.len() as u16 - height*32;
            end = data.len() as u16;
        }
        let undata: Vec<u8> = data[start as usize..end as usize].to_vec();
        let hex_text: String = undata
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
        let data_str: String = undata.iter().enumerate().flat_map(|(i, &c)| {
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
        let cut = Layout::horizontal([
            Constraint::Percentage(60),
            Constraint::Percentage(40),
        ]).split(chunk);
        let paragraph = Paragraph::new(hex_text)
            .wrap(ratatui::widgets::Wrap { trim: false })
            .block(Block::bordered().title(format!("Hex Dump (scroll: {})", scroll)));
            //.scroll((scroll, 0));
        frame.render_widget(paragraph, cut[0]);
        let p2 = Paragraph::new(data_str).block(Block::bordered());
            //.scroll((scroll, 0));
        frame.render_widget(p2, cut[1]);

        Ok(())
    }
}