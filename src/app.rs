use crate::tasks::Task;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

pub struct App {
    pub tasks: Vec<Task>,
    pub selected_index: usize,
    pub show_completed: bool,
    pub mode: AppMode,
    pub input_buffer: String,
    pub input_field: InputField,
    pub message: Option<String>,
    pub message_type: MessageType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMode {
    Normal,
    AddTask,
    EditTask,
    DeleteConfirm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputField {
    Title,
    Description,
    Priority,
    DueDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageType {
    Info,
    Success,
    Error,
}

impl App {
    pub fn new() -> Self {
        let tasks = load_tasks().unwrap_or_default();
        Self {
            tasks,
            selected_index: 0,
            show_completed: true,
            mode: AppMode::Normal,
            input_buffer: String::new(),
            input_field: InputField::Title,
            message: None,
            message_type: MessageType::Info,
        }
    }

    pub fn get_visible_tasks(&self) -> Vec<&Task> {
        if self.show_completed {
            self.tasks.iter().collect()
        } else {
            self.tasks.iter().filter(|t| !t.completed).collect()
        }
    }

    pub fn get_selected_task(&self) -> Option<&Task> {
        let visible = self.get_visible_tasks();
        visible.get(self.selected_index).copied()
    }

    pub fn get_selected_task_mut(&mut self) -> Option<&mut Task> {
        let visible = self.get_visible_tasks();
        let task_id = visible.get(self.selected_index).map(|t| t.id)?;
        self.tasks.iter_mut().find(|t| t.id == task_id)
    }

    pub fn move_selection_up(&mut self) {
        let count = self.get_visible_tasks().len();
        if count > 0 {
            self.selected_index = self.selected_index.saturating_sub(1);
        }
    }

    pub fn move_selection_down(&mut self) {
        let count = self.get_visible_tasks().len();
        if count > 0 {
            self.selected_index = (self.selected_index + 1).min(count - 1);
        }
    }

    pub fn toggle_completion(&mut self) {
        if let Some(task) = self.get_selected_task_mut() {
            task.completed = !task.completed;
            self.save_tasks();
            self.set_message("Task toggled", MessageType::Success);
        }
    }

    pub fn add_task(&mut self, title: String) {
        if !title.trim().is_empty() {
            let task = Task::new(title);
            self.tasks.push(task);
            self.selected_index = self.tasks.len() - 1;
            self.save_tasks();
            self.set_message("Task added", MessageType::Success);
        }
    }

    pub fn delete_task(&mut self) {
        let visible = self.get_visible_tasks();
        if let Some(task) = visible.get(self.selected_index) {
            let id = task.id;
            self.tasks.retain(|t| t.id != id);
            if self.selected_index >= self.tasks.len() && self.selected_index > 0 {
                self.selected_index = self.tasks.len() - 1;
            }
            self.save_tasks();
            self.set_message("Task deleted", MessageType::Success);
        }
    }

    pub fn start_add_task(&mut self) {
        self.mode = AppMode::AddTask;
        self.input_buffer = String::new();
        self.input_field = InputField::Title;
    }

    pub fn start_edit_task(&mut self) {
        let title = self.get_selected_task().map(|t| t.title.clone());
        if let Some(title) = title {
            self.mode = AppMode::EditTask;
            self.input_buffer = title;
            self.input_field = InputField::Title;
        }
    }

    pub fn confirm_delete(&mut self) {
        self.mode = AppMode::DeleteConfirm;
    }

    pub fn cancel_mode(&mut self) {
        self.mode = AppMode::Normal;
        self.input_buffer.clear();
    }

    pub fn submit_input(&mut self) {
        let input = self.input_buffer.clone();
        match self.mode {
            AppMode::AddTask => {
                if !input.trim().is_empty() {
                    self.add_task(input);
                }
                self.cancel_mode();
            }
            AppMode::EditTask => {
                let task_id = self.get_selected_task().map(|t| t.id);
                if let Some(task_id) = task_id {
                    if let Some(task) = self.tasks.iter_mut().find(|t| t.id == task_id) {
                        task.title = input;
                    }
                    self.save_tasks();
                    self.set_message("Task updated", MessageType::Success);
                }
                self.cancel_mode();
            }
            _ => {}
        }
    }

    pub fn set_message(&mut self, msg: &str, msg_type: MessageType) {
        self.message = Some(msg.to_string());
        self.message_type = msg_type;
    }

    pub fn clear_message(&mut self) {
        self.message = None;
    }

    pub fn save_tasks(&self) {
        if let Err(e) = save_tasks(&self.tasks) {
            eprintln!("Failed to save tasks: {}", e);
        }
    }
}

fn get_data_dir() -> Option<PathBuf> {
    ProjectDirs::from("com", "tui2026", "tasks")
        .map(|dirs| dirs.data_dir().to_path_buf())
}

fn load_tasks() -> Result<Vec<Task>, Box<dyn std::error::Error>> {
    let path = get_data_dir()
        .unwrap_or_else(|| PathBuf::from("tasks.json"));
    
    if !path.exists() {
        return Ok(Vec::new());
    }
    
    let content = fs::read_to_string(&path)?;
    let tasks: Vec<Task> = serde_json::from_str(&content)?;
    Ok(tasks)
}

fn save_tasks(tasks: &[Task]) -> Result<(), Box<dyn std::error::Error>> {
    let path = get_data_dir()
        .unwrap_or_else(|| PathBuf::from("tasks.json"));
    
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    
    let content = serde_json::to_string_pretty(tasks)?;
    fs::write(&path, content)?;
    Ok(())
}
