use crate::client;
use crossterm::event::{self, Event, KeyCode};
use crossterm::event::{DisableMouseCapture, EnableMouseCapture, MouseButton, MouseEventKind};
use crossterm::execute;
use ratatui::Frame;
use ratatui::layout::Position;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::BorderType;
use ratatui::widgets::{Block, Borders, Paragraph};
use reqwest::Client;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

const COLOR_TRUE: Color = Color::Rgb(25, 137, 27);
const COLOR_FALSE: Color = Color::Rgb(165, 18, 44);
const COLOR_INACTIVE: Color = Color::Rgb(65, 65, 65);

const COLOR_CONTROL: Color = Color::Rgb(158, 193, 210);
const COLOR_RESET: Color = Color::Rgb(177, 47, 59);
pub struct App {
    is_opened: bool,
    is_closed: bool,
    is_motor_ready: bool,
    is_motor_on: bool,
    has_motor_error: bool,
}

struct Hitboxes {
    open: Rect,
    close: Rect,
    reset: Rect,
}

impl App {
    pub fn new() -> Self {
        Self {
            is_opened: false,
            is_closed: false,
            is_motor_ready: false,
            is_motor_on: false,
            has_motor_error: false,
        }
    }

    pub async fn initialize(&mut self, http_client: &Client) {
        if let Ok(value) = client::get_door_is_opened(http_client).await {
            self.set_opened(value);
        }

        if let Ok(value) = client::get_door_is_closed(http_client).await {
            self.set_closed(value);
        }

        if let Ok(value) = client::get_motor_is_ready(http_client).await {
            self.set_motor_ready(value);
        }

        if let Ok(value) = client::get_motor_is_on(http_client).await {
            self.set_motor_on(value);
        }

        if let Ok(value) = client::get_motor_has_error(http_client).await {
            self.set_motor_error(value);
        }
    }

    pub fn set_opened(&mut self, value: bool) {
        self.is_opened = value;
    }

    pub fn set_closed(&mut self, value: bool) {
        self.is_closed = value;
    }

    pub fn set_motor_ready(&mut self, value: bool) {
        self.is_motor_ready = value;
    }

    pub fn set_motor_on(&mut self, value: bool) {
        self.is_motor_on = value;
    }

    pub fn set_motor_error(&mut self, value: bool) {
        self.has_motor_error = value;
    }
}

pub async fn run(app: Arc<Mutex<App>>, http_client: Client) -> std::io::Result<()> {
    let mut terminal = ratatui::init();

    execute!(std::io::stdout(), EnableMouseCapture)?;

    'main_loop: loop {
        let mut hitboxes = Hitboxes {
            open: Rect::default(),
            close: Rect::default(),
            reset: Rect::default(),
        };

        {
            let app_guard = app.lock().await;

            terminal.draw(|frame| {
                hitboxes = render(frame, &app_guard);
            })?;
        }

        while event::poll(Duration::ZERO)? {
            match event::read()? {
                Event::Key(key) => {
                    if key.code == KeyCode::Char('q') {
                        break 'main_loop;
                    }
                }

                Event::Mouse(mouse) => {
                    if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
                        let position = Position::new(mouse.column, mouse.row);

                        if hitboxes.open.contains(position) {
                            let client = http_client.clone();

                            tokio::spawn(async move {
                                client::open_door(&client).await;
                            });
                        } else if hitboxes.close.contains(position) {
                            let client = http_client.clone();

                            tokio::spawn(async move {
                                client::close_door(&client).await;
                            });
                        } else if hitboxes.reset.contains(position) {
                            let client = http_client.clone();

                            tokio::spawn(async move {
                                client::reset_simulation(&client).await;
                            });
                        }
                    }
                }

                _ => {}
            }
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    execute!(std::io::stdout(), DisableMouseCapture)?;

    ratatui::restore();

    Ok(())
}

fn render(frame: &mut Frame, app: &App) -> Hitboxes {
    let opened_area = Rect::new(4, 2, 30, 5);
    let closed_area = Rect::new(4, 8, 30, 5);

    render_bool_indicator(frame, opened_area, " is_door_opened ", app.is_opened);

    render_bool_indicator(frame, closed_area, " is_door_closed ", app.is_closed);

    render_bool_indicator(
        frame,
        Rect::new(38, 2, 30, 5),
        " is_motor_ready ",
        app.is_motor_ready,
    );

    render_bool_indicator(
        frame,
        Rect::new(38, 8, 30, 5),
        " is_motor_on ",
        app.is_motor_on,
    );

    render_bool_indicator(
        frame,
        Rect::new(38, 14, 30, 5),
        " has_motor_error ",
        app.has_motor_error,
    );
    let controls_area = Rect::new(4, 16, 24, 11);

    let mut hitboxes = render_door_controls(frame, controls_area);

    let reset_area = Rect::new(38, 20, 24, 7);
    let block = Block::default()
        .title(" Simulator Reset ")
        .borders(Borders::ALL)
        .border_type(BorderType::Plain);

    let inner = block.inner(reset_area);
    frame.render_widget(block, reset_area);

    let buttons = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3)])
        .margin(1)
        .split(inner);

    render_button(frame, buttons[0], "RESET", COLOR_RESET);
    hitboxes.reset = buttons[0];

    hitboxes
}

fn render_bool_indicator(frame: &mut Frame, area: Rect, title: &str, value: bool) {
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Plain);

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .margin(1)
        .spacing(1)
        .split(inner);

    let true_indicator = Paragraph::new("TRUE").alignment(Alignment::Center).style(
        Style::default()
            .bg(if value { COLOR_TRUE } else { COLOR_INACTIVE })
            .fg(Color::White),
    );

    let false_indicator = Paragraph::new("FALSE").alignment(Alignment::Center).style(
        Style::default()
            .bg(if !value { COLOR_FALSE } else { COLOR_INACTIVE })
            .fg(Color::White),
    );

    frame.render_widget(true_indicator, columns[0]);
    frame.render_widget(false_indicator, columns[1]);
}

fn render_button(frame: &mut Frame, area: Rect, label: &str, color: Color) {
    let button = Paragraph::new(format!("\n{}\n", label))
        .alignment(Alignment::Center)
        .style(Style::default().bg(color).fg(Color::Black));

    frame.render_widget(button, area);
}

fn render_door_controls(frame: &mut Frame, area: Rect) -> Hitboxes {
    let block = Block::default()
        .title(" Door Controls ")
        .borders(Borders::ALL)
        .border_type(BorderType::Plain);

    let inner = block.inner(area);

    frame.render_widget(block, area);

    let buttons = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(3)])
        .margin(1)
        .spacing(1)
        .split(inner);

    render_button(frame, buttons[0], "CLOSE", COLOR_CONTROL);
    render_button(frame, buttons[1], "OPEN", COLOR_CONTROL);

    Hitboxes {
        open: buttons[1],
        close: buttons[0],
        reset: Rect::default(),
    }
}
