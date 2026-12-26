// TODO: aaaaaaaaaaaaaa
use std::io;
use crate::db::Book;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame, buffer::Buffer, layout::{Constraint, Rect}, style::{Style, Stylize}, symbols::border, text::Line, widgets::{Block, Cell, Padding, Paragraph, Row, Table, TableState, Widget},
};


pub struct App {
    books: Vec<Book>,
    table_state: TableState,
    exit: bool
}

impl App {
    pub fn new(books: Vec<Book>)-> Self {
        Self {
            books,
            table_state: TableState::default(),
            exit: false
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let area = frame.area();

        let width = area.width.min(60);
        let height = area.height.min(20);

        let x = area.x + (area.width - width) / 2;
        let y = area.y + (area.height - height) / 2;

        let popup = Rect::new(x, y, width, height);
        frame.render_widget(self, popup);
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()?  {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }

            _ => {}
        };

        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Down | KeyCode::Char('j') => self.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.select_previous(),
            _ => {}
        }
    }

    fn select_next(&mut self) {
        if self.books.is_empty() {
            return;
        }

        let next = match self.table_state.selected() {
            None => 0,
            Some(i) => (i + 1).min(self.books.len() - 1),
        };

        self.table_state.select(Some(next));
    }

    fn select_previous(&mut self) {
        if self.books.is_empty() {
            return;
        }

        let prev = match self.table_state.selected() {
            None => 0,
            Some(i) => i.saturating_sub(1)
        };

        self.table_state.select(Some(prev));

    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(vec![
            " ".into(),
            "My Library".bold(),
            " ".into(),
            format!("({})", self.books.len()).gray(),
            " ".into()
        ]);

        let instructions = Line::from(vec![
            " ".into(),
            "Quit".into(),
            " ".into(),
            "<Q>".blue().bold(),
            " ".into(),
        ]);

        let widths = [
            Constraint::Length(3),   // number
            Constraint::Fill(1),     // title
            Constraint::Length(30),  // progress
            Constraint::Length(6)    // %
        ];

        let rows: Vec<Row> = if self.books.is_empty() {
            vec![Row::new(vec![Cell::from("No books found..")])]
        } else {
            self.books
                .iter()
                .enumerate()
                .map(|(i, book)| {
                    let bar_len = 25;

                    let filled = (((book.progress / 100.0) * bar_len as f64)
                        .round() as usize)
                        .min(bar_len);
                    
                    // TODO: colorize
                    let bar = format!(
                        "[{}{}]",
                        "━".repeat(filled),
                        "─".repeat(bar_len - filled)
                    );

                    Row::new(vec![
                        Cell::from((i + 1).to_string().gray()),
                        Cell::from(book.title.clone().bold()),
                        Cell::from(bar),
                        Cell::from(format!("{:>4.0}%", book.progress))
                    ])
                }).collect()
        };

        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::ROUNDED)
            .padding(Padding::new(2, 2, 1, 1));

        let table = Table::new(rows, widths)
            .block(block)
            .column_spacing(1)
            .highlight_symbol("> ")
            .row_highlight_style(Style::new().reversed().bold());
        
        ratatui::widgets::StatefulWidget::render(table, area, buf, &mut self.table_state);
    }
}
