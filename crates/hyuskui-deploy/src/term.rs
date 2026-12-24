//! Terminal output. Everything deploy shows goes through here, in one of two modes:
//!
//! - plain: lines printed as they happen, for CI, pipes, `--non-interactive` and dumb terminals;
//! - live: a ratatui inline view under the prompt, with a spinner on the running step, the tail
//!   of its tool's log, an upload progress bar, and a review panel before anything is sent.
//!
//! Finished lines are pushed above the live view, so the scrollback reads like plain mode once the
//! command ends.

use std::collections::VecDeque;
use std::io::{BufRead, IsTerminal, Stdout, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::crossterm::{cursor, execute, terminal};
use ratatui::layout::Rect;
use ratatui::prelude::CrosstermBackend;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use ratatui::{Terminal, TerminalOptions, Viewport};

fn paint(code: &str, text: &str) -> String {
    if std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none() {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

pub fn green(text: &str) -> String {
    paint("32", text)
}
pub fn yellow(text: &str) -> String {
    paint("33", text)
}
pub fn red(text: &str) -> String {
    paint("31", text)
}
pub fn dim(text: &str) -> String {
    paint("2", text)
}
pub fn bold(text: &str) -> String {
    paint("1", text)
}

/// Shows a size the way people read it: `38.2 MB`.
pub fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / 1_000_000.0)
}

// ---- the live view ----

const TAIL: usize = 6;
/// The running step, its log tail and the progress row.
const LIVE_HEIGHT: u16 = 1 + TAIL as u16 + 1;
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const FRAME: Duration = Duration::from_millis(80);

type Term = Terminal<CrosstermBackend<Stdout>>;

struct Live {
    terminal: Term,
    step: Option<(String, Instant)>,
    tail: VecDeque<String>,
    progress: Option<(u64, u64)>,
    /// `dev`'s status and keys, pinned under everything else.
    footer: Vec<String>,
    drawn: Instant,
}

/// Rows `dev` keeps for its footer.
const FOOTER_HEIGHT: u16 = 3;

static LIVE: Mutex<Option<Live>> = Mutex::new(None);
/// Whether live mode was chosen for this run; stays true while a panel briefly owns the terminal.
static LIVE_MODE: AtomicBool = AtomicBool::new(false);

/// Whether this run can draw a live view: a real terminal on both ends, nobody asked for plain
/// output, and not CI.
fn live_allowed(non_interactive: bool) -> bool {
    !non_interactive
        && std::io::stdout().is_terminal()
        && std::io::stdin().is_terminal()
        && std::env::var_os("CI").is_none()
        && std::env::var_os("HYUSKUI_PLAIN").is_none()
        && std::env::var("TERM").map_or(true, |t| t != "dumb")
}

/// Picks the mode for a submit. Falls back to plain if the terminal won't report its cursor.
pub fn start(non_interactive: bool) {
    if !live_allowed(non_interactive) {
        return;
    }
    install_restore_hooks();
    if open_live(LIVE_HEIGHT) {
        start_ticker();
    }
}

/// Live mode for `dev`: the view gets a footer, and raw mode delivers single keys. Returns false
/// when there is no terminal to draw on.
pub fn start_dev() -> bool {
    if !live_allowed(false) {
        return false;
    }
    install_restore_hooks();
    if !open_live(LIVE_HEIGHT + FOOTER_HEIGHT) {
        return false;
    }
    if terminal::enable_raw_mode().is_err() {
        close_live();
        return false;
    }
    start_ticker();
    true
}

/// Replaces `dev`'s footer.
pub fn footer(lines: Vec<String>) {
    with_live(|live| {
        live.footer = lines;
        live.draw(true);
    });
}

fn start_ticker() {
    LIVE_MODE.store(true, Ordering::SeqCst);
    // Keeps the spinner turning while the main thread waits on a network call or a tool.
    std::thread::spawn(|| {
        while LIVE_MODE.load(Ordering::SeqCst) {
            std::thread::sleep(FRAME);
            tick();
        }
    });
}

fn open_live(height: u16) -> bool {
    let options = TerminalOptions {
        viewport: Viewport::Inline(height),
    };
    match Terminal::with_options(CrosstermBackend::new(std::io::stdout()), options) {
        Ok(terminal) => {
            *LIVE.lock().unwrap() = Some(Live {
                terminal,
                step: None,
                tail: VecDeque::new(),
                progress: None,
                footer: Vec::new(),
                drawn: Instant::now() - FRAME,
            });
            true
        }
        Err(_) => false,
    }
}

pub fn is_live() -> bool {
    LIVE_MODE.load(Ordering::SeqCst)
}

/// Clears the live view and gives the terminal back. Called before an error is printed, and at exit.
pub fn finish() {
    close_live();
    if LIVE_MODE.swap(false, Ordering::SeqCst) {
        let _ = terminal::disable_raw_mode();
    }
}

fn close_live() {
    if let Some(mut live) = LIVE.lock().unwrap().take() {
        let _ = live.terminal.clear();
        let area = live.terminal.get_frame().area();
        let _ = live.terminal.set_cursor_position((0, area.y));
        let _ = live.terminal.show_cursor();
    }
}

/// Puts the cursor back and leaves raw mode on Ctrl-C and on a panic, whatever state the view is in.
fn install_restore_hooks() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = ctrlc::set_handler(|| {
            restore();
            println!();
            std::process::exit(130);
        });
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore();
            previous(info);
        }));
    });
}

fn restore() {
    let _ = terminal::disable_raw_mode();
    let _ = execute!(std::io::stdout(), cursor::Show);
}

fn with_live(f: impl FnOnce(&mut Live)) -> bool {
    match LIVE.lock().unwrap().as_mut() {
        Some(live) => {
            f(live);
            true
        }
        None => false,
    }
}

/// Prints a line: above the live view when there is one, else to stdout.
pub fn line(text: &str) {
    let pushed = with_live(|live| {
        let line = parse_painted(text);
        let _ = live
            .terminal
            .insert_before(1, |buf| Paragraph::new(line).render(buf.area, buf));
        live.draw(true);
    });
    if !pushed {
        println!("{text}");
    }
}

/// A finished step: `  ✓ cargo build --release`.
pub fn step(text: &str) {
    with_live(|live| {
        live.step = None;
        live.tail.clear();
        live.progress = None;
    });
    line(&format!("  {} {text}", green("✓")));
}

/// A step that is about to run and may take a while: a spinner in live mode, `  … text` in plain.
pub fn doing(text: &str) {
    let shown = with_live(|live| {
        live.step = Some((text.to_string(), Instant::now()));
        live.tail.clear();
        live.progress = None;
        live.draw(true);
    });
    if !shown {
        println!("  {} {text}", dim("…"));
    }
}

/// Clears the spinner without printing a step, when the rows above already say what happened.
pub fn step_done() {
    with_live(|live| {
        live.step = None;
        live.tail.clear();
        live.progress = None;
        live.draw(true);
    });
}

/// One line of the running tool's output, for the tail. Plain mode lets tools print directly.
pub fn log(text: &str) {
    with_live(|live| {
        // Tools indent their own output; the tail has its own margin.
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        if live.tail.len() == TAIL {
            live.tail.pop_front();
        }
        live.tail.push_back(text.to_string());
        live.draw(false);
    });
}

/// Bytes sent so far of an upload.
pub fn progress(done: u64, total: u64) {
    with_live(|live| {
        live.progress = Some((done, total));
        live.draw(false);
    });
}

/// Keeps the spinner turning while nothing else happens.
pub fn tick() {
    with_live(|live| live.draw(false));
}

impl Live {
    fn draw(&mut self, now: bool) {
        if !now && self.drawn.elapsed() < FRAME {
            return;
        }
        self.drawn = Instant::now();
        let step = self.step.clone();
        let tail: Vec<String> = self.tail.iter().cloned().collect();
        let progress = self.progress;
        let footer: Vec<Line> = self.footer.iter().map(|f| parse_painted(f)).collect();
        let _ = self.terminal.draw(|frame| {
            let mut area = frame.area();
            if !footer.is_empty() {
                let rows = (footer.len() as u16).min(area.height);
                let bottom = Rect {
                    y: area.y + area.height - rows,
                    height: rows,
                    ..area
                };
                frame.render_widget(Paragraph::new(footer.clone()), bottom);
                area.height -= rows;
            }
            let mut lines = Vec::new();
            if let Some((text, since)) = &step {
                let spin = SPINNER[(since.elapsed().as_millis() / FRAME.as_millis()) as usize % SPINNER.len()];
                lines.push(Line::from(vec![
                    Span::raw("  "),
                    Span::styled(spin, Style::new().fg(Color::Cyan)),
                    Span::raw(format!(" {text}  ")),
                    Span::styled(elapsed(since.elapsed()), Style::new().add_modifier(Modifier::DIM)),
                ]));
            }
            for t in &tail {
                lines.push(Line::styled(
                    format!("    │ {t}"),
                    Style::new().add_modifier(Modifier::DIM),
                ));
            }
            if let Some((done, total)) = progress {
                lines.push(progress_line(done, total, area.width));
            }
            frame.render_widget(Paragraph::new(lines), area);
        });
    }
}

fn elapsed(d: Duration) -> String {
    let s = d.as_secs();
    if s < 60 {
        format!("{s}s")
    } else {
        format!("{}m {:02}s", s / 60, s % 60)
    }
}

fn progress_line(done: u64, total: u64, width: u16) -> Line<'static> {
    if total > 0 && done >= total {
        return Line::styled(
            "    sent; waiting for Google Play to take it",
            Style::new().add_modifier(Modifier::DIM),
        );
    }
    let label = format!(
        " {:>3}%  {} of {}",
        done * 100 / total.max(1),
        megabytes(done),
        megabytes(total)
    );
    let bar = (width as usize).saturating_sub(4 + label.len() + 2).clamp(10, 40);
    let filled = (bar as u64 * done / total.max(1)) as usize;
    Line::from(vec![
        Span::raw("    "),
        Span::styled("━".repeat(filled), Style::new().fg(Color::Cyan)),
        Span::styled("━".repeat(bar - filled), Style::new().add_modifier(Modifier::DIM)),
        Span::raw(label),
    ])
}

/// Turns the few SGR codes [`paint`] writes into ratatui styles, so call sites stay the same.
fn parse_painted(text: &str) -> Line<'static> {
    let mut spans = Vec::new();
    let mut style = Style::new();
    let mut rest = text;
    while let Some(start) = rest.find("\x1b[") {
        if start > 0 {
            spans.push(Span::styled(rest[..start].to_string(), style));
        }
        let after = &rest[start + 2..];
        let Some(end) = after.find('m') else { break };
        for code in after[..end].split(';') {
            style = match code {
                "0" | "" => Style::new(),
                "1" => style.add_modifier(Modifier::BOLD),
                "2" => style.add_modifier(Modifier::DIM),
                "31" => style.fg(Color::Red),
                "32" => style.fg(Color::Green),
                "33" => style.fg(Color::Yellow),
                _ => style,
            };
        }
        rest = &after[end + 1..];
    }
    if !rest.is_empty() {
        spans.push(Span::styled(rest.to_string(), style));
    }
    Line::from(spans)
}

/// Drops colour and cursor codes from a tool's output, so the tail shows text only.
pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            if !c.is_control() || c == '\t' {
                out.push(c);
            }
            continue;
        }
        match chars.next() {
            Some('[') => {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == '\x07' || (c == '\x1b' && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

// ---- the review panel ----

/// One row of the review: fixed (app, file, version) or editable (track, status, rollout).
pub struct Field {
    pub label: &'static str,
    pub value: String,
    /// Values ←/→ cycles through; `e` can still type any value.
    pub choices: Vec<String>,
    pub editable: bool,
}

impl Field {
    pub fn fixed(label: &'static str, value: impl Into<String>) -> Field {
        Field {
            label,
            value: value.into(),
            choices: Vec::new(),
            editable: false,
        }
    }
    pub fn editable(label: &'static str, value: impl Into<String>, choices: &[&str]) -> Field {
        Field {
            label,
            value: value.into(),
            choices: choices.iter().map(|c| c.to_string()).collect(),
            editable: true,
        }
    }
}

/// What the current values mean: the question to ask, and whether it reaches users.
pub struct Check {
    pub title: String,
    pub warning: Option<String>,
    pub to_users: bool,
}

pub enum Answer {
    Upload(Vec<String>),
    Cancel,
}

/// Shows what is about to be sent and asks. Live mode is a panel where the editable rows can be
/// changed, each change run through `check`; plain mode prints the rows and asks yes or no.
/// A release that reaches users never goes on Enter alone: plain defaults to No, the panel wants `y`.
/// A dry run only shows the rows.
pub fn review(
    mut fields: Vec<Field>,
    check: impl Fn(&[String]) -> Result<Check>,
    dry_run: bool,
    non_interactive: bool,
) -> Result<Answer> {
    let values = |f: &[Field]| f.iter().map(|f| f.value.clone()).collect::<Vec<_>>();
    if is_live() && !dry_run {
        close_live();
        let answer = panel(&mut fields, &check);
        let reopened = open_live(LIVE_HEIGHT);
        let answer = answer?;
        if !reopened {
            LIVE_MODE.store(false, Ordering::SeqCst);
        }
        let current = check(&values(&fields))?;
        print_rows(&current, &fields);
        match &answer {
            Answer::Upload(_) => line(&format!("  {} upload", green("✓"))),
            Answer::Cancel => {}
        }
        return Ok(answer);
    }
    let current = check(&values(&fields))?;
    print_rows(&current, &fields);
    if dry_run {
        return Ok(Answer::Upload(values(&fields)));
    }
    if confirm("Upload?", !current.to_users, non_interactive)? {
        Ok(Answer::Upload(values(&fields)))
    } else {
        Ok(Answer::Cancel)
    }
}

fn label_width(fields: &[Field]) -> usize {
    fields.iter().map(|f| f.label.len()).max().unwrap_or(0)
}

fn shown(value: &str) -> &str {
    if value.is_empty() { "none" } else { value }
}

fn print_rows(check: &Check, fields: &[Field]) {
    let w = label_width(fields);
    line("");
    line(&format!("  {}", bold(&check.title)));
    for f in fields {
        line(&format!("    {}  {}", dim(&format!("{:w$}", f.label)), shown(&f.value)));
    }
    if let Some(warning) = &check.warning {
        line(&format!("    {}", yellow(warning)));
    }
}

/// Asks yes or no in plain mode. `--non-interactive` answers yes.
fn confirm(question: &str, default_yes: bool, non_interactive: bool) -> Result<bool> {
    if non_interactive {
        return Ok(true);
    }
    if !std::io::stdin().is_terminal() {
        bail!("there's no terminal to ask on; pass --non-interactive to upload without asking");
    }
    let hint = if default_yes { "[Y/n]" } else { "[y/N]" };
    print!("\n  {} {hint} ", bold(question));
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    Ok(match answer.trim().to_lowercase().as_str() {
        "" => default_yes,
        "y" | "yes" => true,
        _ => false,
    })
}

/// Panel state, kept apart from the terminal so it can be tested.
pub struct PanelState {
    pub selected: usize,
    /// The text being typed into the selected row, while editing.
    pub editing: Option<String>,
    pub message: Option<(String, bool)>,
}

pub enum Step {
    Stay,
    Done(Answer),
}

impl PanelState {
    pub fn new(fields: &[Field]) -> PanelState {
        PanelState {
            selected: fields.iter().position(|f| f.editable).unwrap_or(0),
            editing: None,
            message: None,
        }
    }

    /// Applies one key. `check` validates the values after any change.
    pub fn key(
        &mut self,
        fields: &mut [Field],
        code: KeyCode,
        ctrl: bool,
        check: &dyn Fn(&[String]) -> Result<Check>,
    ) -> Step {
        let values = |f: &[Field]| f.iter().map(|f| f.value.clone()).collect::<Vec<_>>();
        if ctrl && code == KeyCode::Char('c') {
            return Step::Done(Answer::Cancel);
        }
        if let Some(text) = &mut self.editing {
            match code {
                KeyCode::Enter => {
                    fields[self.selected].value = text.trim().to_string();
                    self.editing = None;
                }
                KeyCode::Esc => self.editing = None,
                KeyCode::Backspace => {
                    text.pop();
                }
                KeyCode::Char(c) => text.push(c),
                _ => {}
            }
            self.message = None;
            return Step::Stay;
        }
        let editable: Vec<usize> = (0..fields.len()).filter(|&i| fields[i].editable).collect();
        let at = editable.iter().position(|&i| i == self.selected);
        self.message = None;
        match code {
            KeyCode::Char('q') | KeyCode::Esc => return Step::Done(Answer::Cancel),
            KeyCode::Up | KeyCode::Char('k') => {
                if let Some(at) = at {
                    self.selected = editable[at.saturating_sub(1)];
                }
            }
            KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => {
                if let Some(at) = at {
                    self.selected = editable[(at + 1).min(editable.len() - 1)];
                }
            }
            KeyCode::Left | KeyCode::Right => {
                let f = &mut fields[self.selected];
                if f.editable && !f.choices.is_empty() {
                    let n = f.choices.len();
                    let i = f.choices.iter().position(|c| *c == f.value).unwrap_or(0);
                    let next = if code == KeyCode::Right {
                        (i + 1) % n
                    } else {
                        (i + n - 1) % n
                    };
                    f.value = f.choices[next].clone();
                }
            }
            KeyCode::Char('e') => {
                if fields[self.selected].editable {
                    self.editing = Some(fields[self.selected].value.clone());
                }
            }
            KeyCode::Enter | KeyCode::Char('y') => match check(&values(fields)) {
                Err(e) => self.message = Some((format!("{e:#}"), true)),
                Ok(c) if c.to_users && code == KeyCode::Enter => {
                    self.message = Some(("this reaches users: press y to upload".into(), false));
                }
                Ok(_) => return Step::Done(Answer::Upload(values(fields))),
            },
            _ => {}
        }
        Step::Stay
    }

    pub fn lines(&self, fields: &[Field], check: &dyn Fn(&[String]) -> Result<Check>) -> Vec<Line<'static>> {
        let values: Vec<String> = fields.iter().map(|f| f.value.clone()).collect();
        let checked = check(&values);
        let w = label_width(fields);
        let dimmed = Style::new().add_modifier(Modifier::DIM);
        let mut lines = vec![Line::raw("")];
        let title = match &checked {
            Ok(c) => c.title.clone(),
            Err(_) => "Upload?".into(),
        };
        lines.push(Line::styled(
            format!("  {title}"),
            Style::new().add_modifier(Modifier::BOLD),
        ));
        for (i, f) in fields.iter().enumerate() {
            let here = i == self.selected && f.editable;
            let marker = if here {
                Span::styled("  › ", Style::new().fg(Color::Cyan))
            } else {
                Span::raw("    ")
            };
            let value = match (&self.editing, here) {
                (Some(text), true) => Span::styled(format!("{text}▏"), Style::new().add_modifier(Modifier::UNDERLINED)),
                _ if here => Span::styled(shown(&f.value).to_string(), Style::new().fg(Color::Cyan)),
                _ if f.editable => Span::raw(shown(&f.value).to_string()),
                _ => Span::raw(f.value.clone()),
            };
            let mut spans = vec![marker, Span::styled(format!("{:w$}  ", f.label), dimmed), value];
            if here && self.editing.is_none() && !f.choices.is_empty() {
                spans.push(Span::styled("  ←/→", dimmed));
            }
            lines.push(Line::from(spans));
        }
        match (&self.message, &checked) {
            (Some((m, true)), _) => lines.push(Line::styled(format!("    {m}"), Style::new().fg(Color::Red))),
            (Some((m, false)), _) => lines.push(Line::styled(format!("    {m}"), Style::new().fg(Color::Yellow))),
            (None, Err(e)) => lines.push(Line::styled(format!("    {e:#}"), Style::new().fg(Color::Red))),
            (None, Ok(c)) => match &c.warning {
                Some(wn) => lines.push(Line::styled(format!("    {wn}"), Style::new().fg(Color::Yellow))),
                None => lines.push(Line::raw("")),
            },
        }
        let keys = if self.editing.is_some() {
            "Enter keep · Esc undo".to_string()
        } else {
            let upload = match &checked {
                Ok(c) if c.to_users => "y upload",
                _ => "Enter upload",
            };
            if fields.iter().any(|f| f.editable) {
                format!("{upload} · ↑/↓ choose · e edit · q cancel")
            } else {
                format!("{upload} · q cancel")
            }
        };
        lines.push(Line::raw(""));
        lines.push(Line::styled(format!("  {keys}"), dimmed));
        lines
    }
}

fn panel(fields: &mut [Field], check: &dyn Fn(&[String]) -> Result<Check>) -> Result<Answer> {
    let height = fields.len() as u16 + 6;
    let mut term = Terminal::with_options(
        CrosstermBackend::new(std::io::stdout()),
        TerminalOptions {
            viewport: Viewport::Inline(height),
        },
    )?;
    terminal::enable_raw_mode()?;
    let mut state = PanelState::new(fields);
    let result = (|| -> Result<Answer> {
        loop {
            let lines = state.lines(fields, check);
            term.draw(|frame| {
                let area = frame.area();
                frame.render_widget(
                    Paragraph::new(lines),
                    Rect {
                        height: area.height,
                        ..area
                    },
                );
            })?;
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
                && let Step::Done(answer) =
                    state.key(fields, key.code, key.modifiers.contains(KeyModifiers::CONTROL), check)
            {
                return Ok(answer);
            }
        }
    })();
    terminal::disable_raw_mode()?;
    term.clear()?;
    let area = term.get_frame().area();
    term.set_cursor_position((0, area.y))?;
    term.show_cursor()?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> Vec<Field> {
        vec![
            Field::fixed("app", "com.example"),
            Field::editable("track", "internal", &["internal", "beta", "production"]),
            Field::editable("rollout", "", &[]),
        ]
    }

    fn check(v: &[String]) -> Result<Check> {
        if !v[2].is_empty() && v[2].parse::<f64>().is_err() {
            bail!("rollout is a fraction");
        }
        Ok(Check {
            title: format!("Upload to {}?", v[1]),
            warning: None,
            to_users: v[1] == "production",
        })
    }

    fn press(s: &mut PanelState, f: &mut [Field], code: KeyCode) -> Option<Answer> {
        match s.key(f, code, false, &check) {
            Step::Done(a) => Some(a),
            Step::Stay => None,
        }
    }

    #[test]
    fn enter_uploads_an_internal_release() {
        let mut f = fields();
        let mut s = PanelState::new(&f);
        assert_eq!(s.selected, 1, "starts on the first editable row");
        assert!(matches!(press(&mut s, &mut f, KeyCode::Enter), Some(Answer::Upload(_))));
    }

    #[test]
    fn a_release_to_users_needs_y_not_enter() {
        let mut f = fields();
        let mut s = PanelState::new(&f);
        press(&mut s, &mut f, KeyCode::Left); // internal → production
        assert_eq!(f[1].value, "production");
        assert!(press(&mut s, &mut f, KeyCode::Enter).is_none());
        assert!(s.message.is_some());
        match press(&mut s, &mut f, KeyCode::Char('y')) {
            Some(Answer::Upload(v)) => assert_eq!(v[1], "production"),
            _ => panic!("y should upload"),
        }
    }

    #[test]
    fn an_invalid_edit_blocks_the_upload() {
        let mut f = fields();
        let mut s = PanelState::new(&f);
        press(&mut s, &mut f, KeyCode::Down);
        press(&mut s, &mut f, KeyCode::Char('e'));
        for c in "half".chars() {
            press(&mut s, &mut f, KeyCode::Char(c));
        }
        press(&mut s, &mut f, KeyCode::Enter);
        assert_eq!(f[2].value, "half");
        assert!(press(&mut s, &mut f, KeyCode::Enter).is_none());
        assert!(matches!(&s.message, Some((_, true))));
        // Esc while editing undoes the edit instead of cancelling.
        press(&mut s, &mut f, KeyCode::Char('e'));
        assert!(press(&mut s, &mut f, KeyCode::Esc).is_none());
        assert!(matches!(
            press(&mut s, &mut f, KeyCode::Char('q')),
            Some(Answer::Cancel)
        ));
    }

    #[test]
    fn ctrl_c_cancels() {
        let mut f = fields();
        let mut s = PanelState::new(&f);
        assert!(matches!(
            s.key(&mut f, KeyCode::Char('c'), true, &check),
            Step::Done(Answer::Cancel)
        ));
    }

    #[test]
    fn strips_colour_and_cursor_codes() {
        assert_eq!(
            strip_ansi("\x1b[1m\x1b[32mCompiling\x1b[0m foo\x1b]0;title\x07"),
            "Compiling foo"
        );
    }

    #[test]
    fn keeps_the_colours_deploy_paints() {
        let line = parse_painted("  \x1b[32m✓\x1b[0m done");
        let text: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
        assert_eq!(text, "  ✓ done");
        assert_eq!(line.spans[1].style.fg, Some(Color::Green));
    }
}
