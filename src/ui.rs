use crate::app::{App, AppMode};
use crate::tasks::Priority;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
    Frame, Terminal,
};

pub fn run() -> color_eyre::Result<()> {
    color_eyre::install()?;
    
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.hide_cursor()?;
    
    let result = run_app(&mut terminal);
    
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    
    result
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>) -> color_eyre::Result<()> {
    let mut app = App::new();
    
    loop {
        terminal.draw(|f| {
            render(f, &app);
        })?;
        
        if let Event::Key(key) = event::read()? {
            match app.mode {
                AppMode::Normal => handle_normal_mode(&mut app, key.code)?,
                AppMode::AddTask | AppMode::EditTask => handle_input_mode(&mut app, key.code)?,
                AppMode::DeleteConfirm => handle_delete_confirm(&mut app, key.code)?,
            }
        }
        
        app.clear_message();
    }
}

fn handle_normal_mode(app: &mut App, code: KeyCode) -> color_eyre::Result<()> {
    match code {
        KeyCode::Char('q') => std::process::exit(0),
        KeyCode::Char('n') => {
            app.start_add_task();
        }
        KeyCode::Char('e') => {
            app.start_edit_task();
        }
        KeyCode::Char('d') => {
            app.confirm_delete();
        }
        KeyCode::Char(' ') => {
            app.toggle_completion();
        }
        KeyCode::Char('h') => {
            app.show_completed = !app.show_completed;
            app.selected_index = 0;
        }
        KeyCode::Char('j') | KeyCode::Down => {
            app.move_selection_down();
        }
        KeyCode::Char('k') | KeyCode::Up => {
            app.move_selection_up();
        }
        _ => {}
    }
    Ok(())
}

fn handle_input_mode(app: &mut App, code: KeyCode) -> color_eyre::Result<()> {
    match code {
        KeyCode::Enter => {
            app.submit_input();
        }
        KeyCode::Esc => {
            app.cancel_mode();
        }
        KeyCode::Backspace => {
            app.input_buffer.pop();
        }
        KeyCode::Char(c) => {
            app.input_buffer.push(c);
        }
        _ => {}
    }
    Ok(())
}

fn handle_delete_confirm(app: &mut App, code: KeyCode) -> color_eyre::Result<()> {
    match code {
        KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
            app.delete_task();
            app.cancel_mode();
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            app.cancel_mode();
        }
        _ => {}
    }
    Ok(())
}

fn render(f: &mut Frame, app: &App) {
    let area = f.size();
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),
            Constraint::Length(3),
        ])
        .split(area);
    
    render_main(f, app, chunks[0]);
    render_status_bar(f, app, chunks[1]);
}

fn render_main(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ])
        .split(area);
    
    render_task_list(f, app, chunks[0]);
    render_task_details(f, app, chunks[1]);
}

fn render_task_list(f: &mut Frame, app: &App, area: Rect) {
    let tasks = app.get_visible_tasks();
    let title = format!(
        " Tasks ({}/{}) ",
        tasks.iter().filter(|t| !t.completed).count(),
        tasks.len()
    );
    
    let items: Vec<ListItem> = tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            let status = if task.completed { "[x]" } else { "[ ]" };
            let priority = match task.priority {
                Priority::High => "!",
                Priority::Medium => "~",
                Priority::Low => " ",
            };
            let text = format!("{} {} {}", status, priority, task.title);
            
            let style = if i == app.selected_index {
                Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD)
            } else if task.completed {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default()
            };
            
            ListItem::new(text).style(style)
        })
        .collect();
    
    let list = List::new(items)
        .block(Block::bordered()
            .title(title)
            .border_type(BorderType::Rounded))
        .highlight_style(Style::default().bg(Color::Blue).add_modifier(Modifier::BOLD));
    
    f.render_widget(list, area);
}

fn render_task_details(f: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered()
        .title(" Details ")
        .border_type(BorderType::Rounded);
    
    f.render_widget(block, area);
    
    let inner = Rect::new(area.x + 1, area.y + 1, area.width - 2, area.height - 2);
    
    match app.mode {
        AppMode::AddTask | AppMode::EditTask => {
            render_input_form(f, app, inner);
        }
        AppMode::DeleteConfirm => {
            render_delete_confirm(f, inner);
        }
        AppMode::Normal => {
            if let Some(task) = app.get_selected_task() {
                render_task_info(f, task, inner);
            } else {
                let empty = Paragraph::new("No task selected")
                    .style(Style::default().fg(Color::DarkGray));
                f.render_widget(empty, inner);
            }
        }
    }
}

fn render_task_info(f: &mut Frame, task: &crate::tasks::Task, area: Rect) {
    let created = task.created_at.format("%Y-%m-%d %H:%M").to_string();
    let due = task.due_date
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "Not set".to_string());
    
    let content = vec![
        Line::from(vec![
            Span::raw("Title: "),
            Span::styled(&task.title, Style::default().add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Priority: "),
            Span::raw(task.priority.to_str()),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Due: "),
            Span::raw(due),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Status: "),
            Span::raw(if task.completed { "Completed" } else { "Pending" }),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Created: "),
            Span::raw(created),
        ]),
    ];
    
    let paragraph = Paragraph::new(content)
        .wrap(ratatui::widgets::Wrap { trim: true });
    f.render_widget(paragraph, area);
}

fn render_input_form(f: &mut Frame, app: &App, area: Rect) {
    let mode_label = match app.mode {
        AppMode::AddTask => "Add New Task",
        AppMode::EditTask => "Edit Task",
        _ => "",
    };
    
    let cursor = if app.input_buffer.is_empty() { "▋" } else { "" };
    
    let content = vec![
        Line::from(vec![
            Span::styled(mode_label, Style::default().add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("Title: "),
            Span::raw(&app.input_buffer),
            Span::raw(cursor),
        ]),
        Line::from(""),
        Line::from("Press Enter to save, Esc to cancel"),
    ];
    
    let paragraph = Paragraph::new(content)
        .wrap(ratatui::widgets::Wrap { trim: true });
    f.render_widget(paragraph, area);
}

fn render_delete_confirm(f: &mut Frame, area: Rect) {
    let content = vec![
        Line::from(vec![
            Span::styled("Delete Task?", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("Press Y/y or Enter to confirm"),
        Line::from("Press N/n or Esc to cancel"),
    ];
    
    let paragraph = Paragraph::new(content)
        .wrap(ratatui::widgets::Wrap { trim: true });
    f.render_widget(paragraph, area);
}

fn render_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let hints = match app.mode {
        AppMode::Normal => "↑↓:Navigate  Space:Toggle  n:New  e:Edit  d:Delete  h:HideCompleted  q:Quit",
        AppMode::AddTask => "Enter:Save  Esc:Cancel",
        AppMode::EditTask => "Enter:Save  Esc:Cancel",
        AppMode::DeleteConfirm => "Y/N:Confirm  Esc:Cancel",
    };
    
    let style = Style::default()
        .bg(Color::Blue)
        .fg(Color::White);
    
    let paragraph = Paragraph::new(hints)
        .style(style)
        .block(Block::bordered().borders(Borders::NONE));
    
    f.render_widget(paragraph, area);
}
