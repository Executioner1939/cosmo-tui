use std::time::Duration;

use color_eyre::eyre::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::DefaultTerminal;

use crate::action::{Action, Panel};
use crate::config::Config;
use crate::event::{Event, EventLoop};
use crate::ui;

pub struct App {
    #[allow(dead_code)]
    pub cfg: Config,
    pub should_quit: bool,
    pub focus: Panel,
    pub tick: u64,
    pub last_message: Option<String>,
}

impl App {
    pub fn new(cfg: Config) -> Self {
        Self {
            cfg,
            should_quit: false,
            focus: Panel::Map,
            tick: 0,
            last_message: None,
        }
    }

    pub async fn run(mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let mut events = EventLoop::new(
            Duration::from_secs(1),
            Duration::from_millis(50),
        );

        terminal.draw(|f| ui::view(&self, f))?;

        while !self.should_quit {
            let Some(event) = events.next().await else { break };
            for action in self.dispatch(event) {
                self.update(action, terminal)?;
            }
        }
        Ok(())
    }

    fn dispatch(&self, event: Event) -> Vec<Action> {
        match event {
            Event::Tick => vec![Action::Tick],
            Event::Render => vec![Action::Render],
            Event::Key(k) => self.on_key(k),
            Event::Resize(_, _) => vec![Action::Render],
            Event::Crossterm(_) => vec![],
        }
    }

    fn on_key(&self, k: KeyEvent) -> Vec<Action> {
        match (k.code, k.modifiers) {
            (KeyCode::Char('c' | 'C'), KeyModifiers::CONTROL) => vec![Action::Quit],
            (KeyCode::Char('q'), _) => vec![Action::Quit],
            (KeyCode::Char('r'), _) => vec![Action::Refresh],
            (KeyCode::Char('?'), _) => vec![Action::Help],
            (KeyCode::Char('1'), _) => vec![Action::FocusPanel(Panel::Map)],
            (KeyCode::Char('2'), _) => vec![Action::FocusPanel(Panel::Events)],
            (KeyCode::Char('3'), _) => vec![Action::FocusPanel(Panel::Tabs)],
            _ => vec![],
        }
    }

    fn update(&mut self, action: Action, terminal: &mut DefaultTerminal) -> Result<()> {
        match action {
            Action::Tick => self.tick = self.tick.wrapping_add(1),
            Action::Render => {
                terminal.draw(|f| ui::view(self, f))?;
            }
            Action::Quit => {
                tracing::info!("quit requested");
                self.should_quit = true;
            }
            Action::Refresh => {
                tracing::info!("refresh requested");
                self.last_message = Some(
                    "refresh requested — NasaClient wiring lands in phase 2".into(),
                );
            }
            Action::FocusPanel(p) => {
                self.focus = p;
                self.last_message = Some(format!("focus → {:?}", p));
            }
            Action::Help => {
                self.last_message = Some(
                    "q quit · r refresh · 1 map · 2 events · 3 tabs · ? help".into(),
                );
            }
        }
        Ok(())
    }
}
