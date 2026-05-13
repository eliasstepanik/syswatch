mod app;
mod ui;

use std::io::{self, Stdout};
use std::time::Duration;

use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use app::App;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run()
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout: Stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend: CrosstermBackend<Stdout> = CrosstermBackend::new(stdout);
    let mut terminal: Terminal<CrosstermBackend<Stdout>> = Terminal::new(backend)?;

    // Create app and run
    let mut app: App = App::new();

    // Spawn background thread for Docker and LLM data
    let remote_arc = std::sync::Arc::clone(&app.remote);
    std::thread::spawn(move || {
        loop {
            let (docker_status, docker_containers) = app::fetch_docker_data();
            let llm_servers = app::fetch_llm_data();
            if let Ok(mut remote) = remote_arc.lock() {
                remote.docker_status = docker_status;
                remote.docker_containers = docker_containers;
                remote.llm_servers = llm_servers;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    });

    let result: Result<(), Box<dyn std::error::Error>> = loop {
        app.refresh();
        terminal.draw(|f| ui::draw(f, &app))?;

        // Poll for events with 1 second timeout
         if event::poll(Duration::from_millis(1000))? {
             match event::read()? {
                 Event::Key(key) => {
                     if key.code == KeyCode::Char('q') {
                         app.should_quit = true;
                     } else if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
                         app.should_quit = true;
                     }
                 }
                 Event::Resize(_, _) => {
                     terminal.clear()?;
                 }
                 _ => {}
             }
         }

        if app.should_quit {
            break Ok(());
        }
    };

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}
