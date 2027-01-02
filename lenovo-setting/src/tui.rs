//! Interactive screen: settings on one side, live readings on the other.
//!
//! Changes are staged first and written together on Enter, so that one batch
//! needs at most one password prompt.

use std::collections::BTreeMap;
use std::io;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{Clear, ClearType};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use crate::device::{Change, Control, Device, Kind};
use crate::elevate;
use crate::monitor::{self, Model, Snapshot};

const MONITOR_INTERVAL: Duration = Duration::from_secs(2);
const INPUT_POLL: Duration = Duration::from_millis(200);
const BIG_STEP: i64 = 5;

struct App {
    device: Device,
    model: Model,
    controls: Vec<Control>,
    staged: BTreeMap<&'static str, String>,
    selected: usize,
    snapshot: Option<Snapshot>,
    message: Option<Message>,
}

enum Message {
    Info(String),
    Error(String),
}

enum Action {
    None,
    Quit,
    Apply,
}

pub fn run(device: Device) -> Result<()> {
    let monitor = spawn_monitor(&device);
    let mut app = App::new(device);
    let mut terminal = ratatui::init();
    let result = app.event_loop(&mut terminal, &monitor);
    ratatui::restore();
    result
}

/// Samples in the background because `nvidia-smi` can take a while.
fn spawn_monitor(device: &Device) -> Receiver<Snapshot> {
    let (sender, receiver) = mpsc::channel();
    let sys = device.sys.clone();
    thread::spawn(move || {
        while sender.send(monitor::snapshot(&sys)).is_ok() {
            thread::sleep(MONITOR_INTERVAL);
        }
    });
    receiver
}

impl App {
    fn new(device: Device) -> Self {
        Self {
            model: monitor::model(&device.sys),
            controls: device.controls(),
            device,
            staged: BTreeMap::new(),
            selected: 0,
            snapshot: None,
            message: None,
        }
    }

    fn event_loop(
        &mut self,
        terminal: &mut DefaultTerminal,
        monitor: &Receiver<Snapshot>,
    ) -> Result<()> {
        loop {
            if let Some(snapshot) = monitor.try_iter().last() {
                self.take_snapshot(snapshot);
            }
            terminal.draw(|frame| self.draw(frame))?;
            if !event::poll(INPUT_POLL)? {
                continue;
            }
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind == KeyEventKind::Release {
                continue;
            }
            match self.on_key(key) {
                Action::None => {}
                Action::Quit => return Ok(()),
                Action::Apply => self.apply(terminal)?,
            }
        }
    }

    /// The profile can change behind our back through Fn+Q.
    fn take_snapshot(&mut self, snapshot: Snapshot) {
        if let Some(control) = self.controls.iter_mut().find(|c| c.id == "profile") {
            control.value.clone_from(&snapshot.profile);
        }
        self.snapshot = Some(snapshot);
        self.drop_obsolete();
    }

    fn on_key(&mut self, key: KeyEvent) -> Action {
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let arrow_step = if shift { BIG_STEP } else { 1 };
        match key.code {
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                return Action::Quit;
            }
            KeyCode::Char('q') => return Action::Quit,
            KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => {
                self.selected = (self.selected + 1).min(self.controls.len().saturating_sub(1));
            }
            KeyCode::Left => self.step(-arrow_step),
            KeyCode::Right => self.step(arrow_step),
            KeyCode::Char('h') => self.step(-1),
            KeyCode::Char('l') => self.step(1),
            KeyCode::Char('H') => self.step(-BIG_STEP),
            KeyCode::Char('L') => self.step(BIG_STEP),
            KeyCode::Char('d') => self.stage_default(),
            KeyCode::Char('r') => {
                self.controls = self.device.controls();
                self.drop_obsolete();
                self.message = Some(Message::Info("Reloaded.".into()));
            }
            KeyCode::Esc => {
                self.staged.clear();
                self.message = None;
            }
            KeyCode::Enter if !self.staged.is_empty() => return Action::Apply,
            _ => {}
        }
        Action::None
    }

    /// Staged value if there is one, otherwise the current one.
    fn effective(&self, control: &Control) -> Option<String> {
        self.staged
            .get(control.id)
            .cloned()
            .or_else(|| control.value.clone())
    }

    fn custom_active(&self) -> bool {
        self.controls
            .iter()
            .find(|c| c.id == "profile")
            .and_then(|c| self.effective(c))
            .as_deref()
            == Some("custom")
    }

    fn step(&mut self, delta: i64) {
        let Some(control) = self.controls.get(self.selected) else {
            return;
        };
        let next = stepped(control, self.effective(control).as_deref(), delta);
        self.stage(next);
    }

    fn stage_default(&mut self) {
        if let Some(Control {
            kind:
                Kind::Range {
                    default: Some(default),
                    ..
                },
            ..
        }) = self.controls.get(self.selected)
        {
            self.stage(default.to_string());
        }
    }

    fn stage(&mut self, value: String) {
        let Some(control) = self.controls.get(self.selected) else {
            return;
        };
        if control.custom_only && !self.custom_active() {
            self.message = Some(Message::Error(
                "Limits are only adjustable in the custom profile. Set the profile to custom first."
                    .into(),
            ));
            return;
        }
        self.message = None;
        if control.value.as_ref() == Some(&value) {
            self.staged.remove(control.id);
        } else {
            self.staged.insert(control.id, value);
        }
        self.drop_obsolete();
    }

    /// Forgets staged values that are already set or can no longer be applied.
    fn drop_obsolete(&mut self) {
        let custom = self.custom_active();
        let controls = &self.controls;
        self.staged.retain(|id, value| {
            controls.iter().any(|c| {
                c.id == *id && c.value.as_ref() != Some(value) && (custom || !c.custom_only)
            })
        });
    }

    fn apply(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        let pairs: Vec<(String, String)> = self
            .staged
            .iter()
            .map(|(id, value)| ((*id).to_owned(), value.clone()))
            .collect();
        let result = match self.device.plan(&pairs) {
            Ok(changes) if crate::needs_elevation(&self.device) => {
                ratatui::restore();
                let result = apply_elevated(&changes);
                *terminal = ratatui::init();
                // Not every terminal starts the alternate screen empty.
                // `Terminal::clear` would ask for the cursor position, which can fail.
                execute!(io::stdout(), Clear(ClearType::All))?;
                result
            }
            Ok(changes) => crate::apply_all(&self.device, &changes, |_| {}),
            Err(error) => Err(error),
        };
        self.controls = self.device.controls();
        match result {
            Ok(()) => {
                self.staged.clear();
                self.message = Some(Message::Info("Applied.".into()));
            }
            Err(error) => {
                self.drop_obsolete();
                self.message = Some(Message::Error(format!("{error:#}")));
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let [header, body, detail, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(5),
            Constraint::Length(4),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let title = Line::from(vec![
            Span::from(format!(" {} ", self.model.name)).bold(),
            Span::from(format!("BIOS {}", self.model.bios)).dim(),
        ]);
        frame.render_widget(title, header);

        let monitor = self.monitor_lines();
        let [settings_area, monitor_area] = if body.width >= 100 {
            Layout::horizontal([Constraint::Min(56), Constraint::Length(44)]).areas(body)
        } else {
            let height = monitor.len() as u16 + 2;
            Layout::vertical([Constraint::Min(6), Constraint::Length(height)]).areas(body)
        };
        self.draw_settings(frame, settings_area);
        frame.render_widget(
            Paragraph::new(monitor).block(Block::bordered().title(" Monitor ")),
            monitor_area,
        );
        self.draw_detail(frame, detail);

        let keys = " ↑↓ select  ←→ change  Shift+←→ by 5  d default  Enter apply  Esc discard  r reload  q quit";
        frame.render_widget(Line::from(keys).dim(), footer);
    }

    fn draw_settings(&self, frame: &mut Frame, area: Rect) {
        let custom = self.custom_active();
        let mut rows = Vec::new();
        let mut selected_row = 0;
        let mut group = "";
        for (index, control) in self.controls.iter().enumerate() {
            if control.group != group {
                group = control.group;
                rows.push(ListItem::new(Line::from(group).bold().cyan()));
            }
            if index == self.selected {
                selected_row = rows.len();
            }
            rows.push(ListItem::new(self.setting_line(control, custom)));
        }
        if rows.is_empty() {
            rows.push(ListItem::new("No supported Lenovo controls found."));
        }

        let title = match self.staged.len() {
            0 => " Settings ".to_owned(),
            count => format!(" Settings ({count} not applied) "),
        };
        let list = List::new(rows)
            .block(Block::bordered().title(title))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED));
        let mut state = ListState::default().with_selected(Some(selected_row));
        frame.render_stateful_widget(list, area, &mut state);
    }

    fn setting_line(&self, control: &Control, custom: bool) -> Line<'static> {
        let show = |value: &str| format!("{value}{}", control.unit());
        let current = control.value.as_deref().map_or("?".to_owned(), show);
        let mut spans = vec![Span::from(format!("  {:<26}{current}", control.label))];
        if let Some(staged) = self.staged.get(control.id) {
            spans.push(Span::from(format!(" → {}", show(staged))).fg(Color::Yellow));
        }
        let line = Line::from(spans);
        if control.custom_only && !custom {
            line.dim()
        } else {
            line
        }
    }

    fn monitor_lines(&self) -> Vec<Line<'static>> {
        let Some(snapshot) = &self.snapshot else {
            return vec![Line::from("Reading sensors…").dim()];
        };
        snapshot
            .lines()
            .into_iter()
            .map(|(label, text)| {
                Line::from(vec![Span::from(format!("{label:<15}")).dim(), text.into()])
            })
            .collect()
    }

    fn draw_detail(&self, frame: &mut Frame, area: Rect) {
        let mut lines = Vec::new();
        if let Some(control) = self.controls.get(self.selected) {
            lines.push(Line::from(control.help));
            lines.push(Line::from(format!("{}: {}", control.id, control.allowed())).dim());
        }
        match &self.message {
            Some(Message::Info(text)) => lines.push(Line::from(text.clone()).green()),
            Some(Message::Error(text)) => lines.push(Line::from(text.clone()).red()),
            None => {}
        }
        let detail = Paragraph::new(lines).wrap(Wrap { trim: true });
        let [_, area] = Layout::horizontal([Constraint::Length(1), Constraint::Min(0)]).areas(area);
        frame.render_widget(detail, area);
    }
}

/// Runs on the normal screen so that the password prompt is usable.
fn apply_elevated(changes: &[Change]) -> Result<()> {
    let status = elevate::set(changes)?;
    if !status.success() {
        println!("\nNot everything was applied. Press Enter to return.");
        io::stdin().read_line(&mut String::new())?;
        anyhow::bail!("not everything was applied");
    }
    Ok(())
}

fn stepped(control: &Control, current: Option<&str>, delta: i64) -> String {
    match &control.kind {
        Kind::Choice(choices) => {
            let index = current.and_then(|now| choices.iter().position(|c| c == now));
            let next = match index {
                // One at a time, whatever the step size.
                Some(i) => (i as i64 + delta.signum()).rem_euclid(choices.len() as i64) as usize,
                None => 0,
            };
            choices.get(next).cloned().unwrap_or_default()
        }
        Kind::Range { min, max, .. } => {
            let next = match current.and_then(|now| now.parse::<i64>().ok()) {
                Some(now) => (now + delta).clamp(*min, *max),
                None if delta > 0 => *min,
                None => *max,
            };
            next.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sysfs::Sysfs;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use std::fs;
    use tempfile::TempDir;

    fn app(profile: &str) -> (TempDir, App) {
        let root = TempDir::new().unwrap();
        let limit = "sys/class/firmware-attributes/lenovo-wmi-other-0/attributes/ppt_pl1_spl";
        for (path, text) in [
            ("sys/firmware/acpi/platform_profile".to_owned(), profile),
            (
                "sys/firmware/acpi/platform_profile_choices".to_owned(),
                "balanced performance custom",
            ),
            (format!("{limit}/current_value"), "70"),
            (format!("{limit}/default_value"), "70"),
            (format!("{limit}/min_value"), "50"),
            (format!("{limit}/max_value"), "105"),
        ] {
            let path = root.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let app = App::new(Device::new(Sysfs::new(root.path())));
        (root, app)
    }

    fn press(app: &mut App, code: KeyCode) -> Action {
        app.on_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn screen(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| app.draw(frame)).unwrap();
        terminal.backend().to_string()
    }

    #[test]
    fn limits_are_locked_until_custom_is_staged() {
        let (_root, mut app) = app("performance");
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Right);
        assert!(app.staged.is_empty());
        assert!(matches!(app.message, Some(Message::Error(_))));

        press(&mut app, KeyCode::Up);
        press(&mut app, KeyCode::Right);
        assert_eq!(app.staged["profile"], "custom");
        press(&mut app, KeyCode::Down);
        press(&mut app, KeyCode::Char('L'));
        assert_eq!(app.staged["cpu-pl1"], "75");

        // Moving away from custom takes the limit with it.
        press(&mut app, KeyCode::Up);
        press(&mut app, KeyCode::Left);
        assert!(app.staged.is_empty());
    }

    #[test]
    fn values_stop_at_the_range_and_return_to_unstaged() {
        let (_root, mut app) = app("custom");
        press(&mut app, KeyCode::Down);
        for _ in 0..20 {
            press(&mut app, KeyCode::Char('L'));
        }
        assert_eq!(app.staged["cpu-pl1"], "105");
        press(&mut app, KeyCode::Char('d'));
        assert!(app.staged.is_empty());
    }

    #[test]
    fn enter_only_applies_when_something_is_staged() {
        let (_root, mut app) = app("custom");
        assert!(matches!(press(&mut app, KeyCode::Enter), Action::None));
        press(&mut app, KeyCode::Right);
        assert!(matches!(press(&mut app, KeyCode::Enter), Action::Apply));
        press(&mut app, KeyCode::Esc);
        assert!(app.staged.is_empty());
    }

    #[test]
    fn draws_staged_changes_at_any_size() {
        let (_root, mut app) = app("performance");
        press(&mut app, KeyCode::Right);
        let text = screen(&app, 120, 30);
        assert!(text.contains("performance → custom"), "{text}");
        assert!(text.contains("1 not applied"), "{text}");
        for (width, height) in [(80, 24), (40, 10), (10, 3), (1, 1)] {
            screen(&app, width, height);
        }
    }

    #[test]
    fn survives_a_machine_without_controls() {
        let root = TempDir::new().unwrap();
        let mut app = App::new(Device::new(Sysfs::new(root.path())));
        for code in [
            KeyCode::Down,
            KeyCode::Right,
            KeyCode::Char('d'),
            KeyCode::Enter,
        ] {
            press(&mut app, code);
        }
        assert!(screen(&app, 80, 24).contains("No supported Lenovo controls"));
    }
}
