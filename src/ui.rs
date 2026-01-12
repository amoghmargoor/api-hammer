use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph, Tabs},
    Terminal,
};
use std::io;
use crate::{collection, environment, history, http_client, models};

enum AppTab {
    Request,
    Collections,
    History,
    Environment,
}

struct App {
    current_tab: AppTab,
    request_method: String,
    request_url: String,
    request_body: String,
    collections: Vec<models::Collection>,
    selected_collection: usize,
    history_entries: Vec<models::HistoryEntry>,
    environments: Vec<models::Environment>,
    selected_environment: usize,
    input_mode: InputMode,
    response: Option<models::Response>,
}

enum InputMode {
    Normal,
    EditingUrl,
    EditingBody,
}

impl App {
    fn new() -> Result<Self> {
        let collections = collection::list_collections()?
            .into_iter()
            .filter_map(|path| collection::load_collection(&path).ok())
            .collect();

        let history_entries = history::get_history(20).unwrap_or_default();

        let environments = environment::list_environments()?
            .into_iter()
            .filter_map(|path| environment::load_environment(&path).ok())
            .collect();

        Ok(App {
            current_tab: AppTab::Request,
            request_method: "GET".to_string(),
            request_url: "https://api.github.com/users/github".to_string(),
            request_body: String::new(),
            collections,
            selected_collection: 0,
            history_entries,
            environments,
            selected_environment: 0,
            input_mode: InputMode::Normal,
            response: None,
        })
    }

    fn cycle_method(&mut self) {
        self.request_method = match self.request_method.as_str() {
            "GET" => "POST",
            "POST" => "PUT",
            "PUT" => "PATCH",
            "PATCH" => "DELETE",
            "DELETE" => "HEAD",
            "HEAD" => "OPTIONS",
            _ => "GET",
        }.to_string();
    }
}

pub async fn run_tui() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut app = App::new()?;

    // Main loop
    let res = run_app(&mut terminal, &mut app).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Error: {}", err);
    }

    Ok(())
}

async fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if let Event::Key(key) = event::read()? {
            match app.input_mode {
                InputMode::Normal => match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Tab => {
                        app.current_tab = match app.current_tab {
                            AppTab::Request => AppTab::Collections,
                            AppTab::Collections => AppTab::History,
                            AppTab::History => AppTab::Environment,
                            AppTab::Environment => AppTab::Request,
                        };
                    }
                    KeyCode::Char('u') if matches!(app.current_tab, AppTab::Request) => {
                        app.input_mode = InputMode::EditingUrl;
                    }
                    KeyCode::Char('b') if matches!(app.current_tab, AppTab::Request) => {
                        app.input_mode = InputMode::EditingBody;
                    }
                    KeyCode::Char('m') if matches!(app.current_tab, AppTab::Request) => {
                        app.cycle_method();
                    }
                    KeyCode::Enter if matches!(app.current_tab, AppTab::Request) => {
                        // Send request
                        let client = http_client::HttpClient::new()?;
                        if let Ok(response) = client.execute_raw(
                            &app.request_method,
                            &app.request_url,
                            vec![],
                            if app.request_body.is_empty() { None } else { Some(app.request_body.clone()) },
                        ).await {
                            app.response = Some(response);
                        }
                    }
                    KeyCode::Down => {
                        match app.current_tab {
                            AppTab::Collections => {
                                if app.selected_collection < app.collections.len().saturating_sub(1) {
                                    app.selected_collection += 1;
                                }
                            }
                            AppTab::Environment => {
                                if app.selected_environment < app.environments.len().saturating_sub(1) {
                                    app.selected_environment += 1;
                                }
                            }
                            _ => {}
                        }
                    }
                    KeyCode::Up => {
                        match app.current_tab {
                            AppTab::Collections => {
                                if app.selected_collection > 0 {
                                    app.selected_collection -= 1;
                                }
                            }
                            AppTab::Environment => {
                                if app.selected_environment > 0 {
                                    app.selected_environment -= 1;
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                },
                InputMode::EditingUrl => match key.code {
                    KeyCode::Esc => app.input_mode = InputMode::Normal,
                    KeyCode::Enter => app.input_mode = InputMode::Normal,
                    KeyCode::Char(c) => app.request_url.push(c),
                    KeyCode::Backspace => { app.request_url.pop(); }
                    _ => {}
                },
                InputMode::EditingBody => match key.code {
                    KeyCode::Esc => app.input_mode = InputMode::Normal,
                    KeyCode::Enter => app.request_body.push('\n'),
                    KeyCode::Char(c) => app.request_body.push(c),
                    KeyCode::Backspace => { app.request_body.pop(); }
                    _ => {}
                },
            }
        }
    }
}

fn ui(f: &mut ratatui::Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(f.size());

    // Tabs
    let tab_titles = vec!["Request [Tab]", "Collections", "History", "Environment"];
    let tab_index = match app.current_tab {
        AppTab::Request => 0,
        AppTab::Collections => 1,
        AppTab::History => 2,
        AppTab::Environment => 3,
    };

    let tabs = Tabs::new(tab_titles)
        .block(Block::default().borders(Borders::ALL).title("API Hammer"))
        .select(tab_index)
        .style(Style::default().fg(Color::Cyan))
        .highlight_style(
            Style::default()
                .add_modifier(Modifier::BOLD)
                .bg(Color::Black)
                .fg(Color::Green),
        );

    f.render_widget(tabs, chunks[0]);

    // Content area
    match app.current_tab {
        AppTab::Request => render_request_tab(f, app, chunks[1]),
        AppTab::Collections => render_collections_tab(f, app, chunks[1]),
        AppTab::History => render_history_tab(f, app, chunks[1]),
        AppTab::Environment => render_environment_tab(f, app, chunks[1]),
    }
}

fn render_request_tab(f: &mut ratatui::Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Method + URL
            Constraint::Length(5),  // Body
            Constraint::Min(0),      // Response
        ])
        .split(area);

    // Method and URL
    let url_style = match app.input_mode {
        InputMode::EditingUrl => Style::default().fg(Color::Yellow),
        _ => Style::default(),
    };

    let url_block = Block::default()
        .borders(Borders::ALL)
        .title(format!("{} Request [m]ethod [u]rl [Enter] send", app.request_method))
        .border_style(url_style);

    let url_text = Paragraph::new(app.request_url.as_str())
        .style(url_style)
        .block(url_block);

    f.render_widget(url_text, chunks[0]);

    // Body
    let body_style = match app.input_mode {
        InputMode::EditingBody => Style::default().fg(Color::Yellow),
        _ => Style::default(),
    };

    let body_block = Block::default()
        .borders(Borders::ALL)
        .title("Body [b]")
        .border_style(body_style);

    let body_text = Paragraph::new(app.request_body.as_str())
        .style(body_style)
        .block(body_block);

    f.render_widget(body_text, chunks[1]);

    // Response
    if let Some(response) = &app.response {
        let response_text = format!(
            "Status: {}\nTime: {}ms\nSize: {} bytes\n\n{}",
            response.status,
            response.time_ms,
            response.size_bytes,
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&response.body) {
                serde_json::to_string_pretty(&json).unwrap_or(response.body.clone())
            } else {
                response.body.clone()
            }
        );

        let response_widget = Paragraph::new(response_text)
            .block(Block::default().borders(Borders::ALL).title("Response"))
            .style(Style::default().fg(Color::Green));

        f.render_widget(response_widget, chunks[2]);
    } else {
        let help = Paragraph::new("Press Enter to send request")
            .block(Block::default().borders(Borders::ALL).title("Response"))
            .style(Style::default().fg(Color::DarkGray));

        f.render_widget(help, chunks[2]);
    }
}

fn render_collections_tab(f: &mut ratatui::Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app.collections
        .iter()
        .map(|c| {
            let content = format!("{} ({} requests)", c.name, c.requests.len());
            ListItem::new(content)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Collections"))
        .highlight_style(Style::default().add_modifier(Modifier::BOLD))
        .highlight_symbol("> ");

    f.render_stateful_widget(list, area, &mut ratatui::widgets::ListState::default().with_selected(Some(app.selected_collection)));
}

fn render_history_tab(f: &mut ratatui::Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app.history_entries
        .iter()
        .map(|e| {
            let content = format!(
                "{} {} {} - {}ms",
                e.timestamp.format("%H:%M:%S"),
                e.method,
                e.url,
                e.time_ms
            );
            ListItem::new(content)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("History"));

    f.render_widget(list, area);
}

fn render_environment_tab(f: &mut ratatui::Frame, app: &App, area: Rect) {
    let items: Vec<ListItem> = app.environments
        .iter()
        .map(|e| {
            let content = format!("{} ({} variables)", e.name, e.variables.len());
            ListItem::new(content)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Environments"))
        .highlight_style(Style::default().add_modifier(Modifier::BOLD))
        .highlight_symbol("> ");

    f.render_stateful_widget(list, area, &mut ratatui::widgets::ListState::default().with_selected(Some(app.selected_environment)));
}