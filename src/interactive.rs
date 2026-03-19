use crate::semantic_index::SemanticIndex;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::{Layout, Rect};
use ratatui::widgets::{List, Widget};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use ratatui::layout::Constraint::{Fill, Length};

pub fn run_interactive(index: SemanticIndex) -> std::io::Result<()> {
    ratatui::run(|terminal| App::new(index).run(terminal))
}

struct SearchResult {
    query: String,
    ordered_matches: Vec<String>,
}

struct App {
    index: SemanticIndex,
    query: String,
    result: SearchResult,
    exit: bool,
}

impl App {
    pub fn new(index: SemanticIndex) -> Self {
        let first_list = index.search("").unwrap();
        Self {
            index,
            query: "".into(),
            exit: false,
            result: SearchResult { query: "".into(), ordered_matches: first_list },
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        loop {
            if self.exit {
                break Ok(());
            }
            terminal.draw(|frame| self.draw(frame))?;
            let event = ratatui::crossterm::event::read()?;
            if event.is_key_press() {
                self.handle_key_event(event.as_key_press_event().unwrap());
            }
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        if key_event.code == KeyCode::Char('c') && key_event.modifiers == KeyModifiers::CONTROL {
            self.exit = true;
        }
        match key_event.code {
            KeyCode::Char(c) => {
                self.query.push(c);
            }
            KeyCode::Backspace => {
                self.query.pop();
            }
            KeyCode::Enter => {
                let closest_three = self.index.search(self.query.as_str()).unwrap();
                self.result = SearchResult { query: self.query.clone(), ordered_matches: closest_three };
                self.query = "".into();
            },
            _ => {}
        };
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::vertical([Length(3), Fill(1)]);
        let [top, bottom] = layout.areas(area);
        let input = Block::bordered();
        let search = Paragraph::new(format!("Query: {}", self.query)).block(input);
        search.render(top, buf);

        let result = Block::bordered().title(format!("Result '{}'", self.result.query));
        let list = List::new(self.result.ordered_matches.iter().map(|x| x.as_str()));
        list.block(result).render(bottom, buf);
    }
}
