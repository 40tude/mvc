// cargo run -p mvc_modern

// ============================================================================
// MODEL MODULE
// ============================================================================
// The Model represents the data and business logic of the application.
// It's responsible for managing the state and notifying observers of changes.

mod model {
    use std::collections::HashMap;

    /// Represents a single task in our to-do list application
    #[derive(Debug, Clone)]
    pub struct Task {
        pub id: u32,
        pub title: String,
        pub completed: bool,
    }

    /// The main model that holds all application data
    /// In a real application, this would handle database operations,
    /// validation, and business rules
    pub struct TodoModel {
        tasks: HashMap<u32, Task>,
        next_id: u32,
    }

    impl TodoModel {
        /// Creates a new empty model
        pub fn new() -> Self {
            TodoModel {
                tasks: HashMap::new(),
                next_id: 1,
            }
        }

        /// Adds a new task to the model
        /// Returns the ID of the newly created task
        pub fn add_task(&mut self, title: String) -> u32 {
            let id = self.next_id;
            let task = Task {
                id,
                title,
                completed: false,
            };

            self.tasks.insert(id, task);
            self.next_id += 1;

            id
        }

        /// Marks a task as completed or uncompleted
        /// Returns true if the task was found and updated
        pub fn toggle_task(&mut self, id: u32) -> bool {
            if let Some(task) = self.tasks.get_mut(&id) {
                task.completed = !task.completed;
                true
            } else {
                false
            }
        }

        /// Removes a task from the model
        /// Returns true if the task was found and removed
        pub fn remove_task(&mut self, id: u32) -> bool {
            self.tasks.remove(&id).is_some()
        }

        /// Gets all tasks as a vector
        /// Tasks are sorted by ID for consistent display
        pub fn get_all_tasks(&self) -> Vec<Task> {
            let mut tasks: Vec<Task> = self.tasks.values().cloned().collect();
            tasks.sort_by_key(|task| task.id);
            tasks
        }

        /// Gets a single task by ID
        pub fn get_task(&self, id: u32) -> Option<&Task> {
            self.tasks.get(&id)
        }
    }
}

// ============================================================================
// VIEW MODULE
// ============================================================================
// The View is responsible for presenting data to the user.
// It should not contain business logic, only presentation logic.

mod view {
    use super::model::Task;

    /// Handles all user interface rendering
    /// In a real application, this might use a GUI framework or web templates
    pub struct TodoView;

    impl TodoView {
        pub fn new() -> Self {
            TodoView
        }

        /// Displays the main menu options to the user
        pub fn show_menu(&self) {
            println!("\n╔════════════════════════════════════════╗");
            println!("║        TODO LIST APPLICATION           ║");
            println!("╚════════════════════════════════════════╝");
            println!("  1. View all tasks");
            println!("  2. Add a new task");
            println!("  3. Toggle task completion");
            println!("  4. Remove a task");
            println!("  5. Exit");
            println!("────────────────────────────────────────");
            print!("  Enter your choice: ");
        }

        /// Displays all tasks in a formatted list
        pub fn display_tasks(&self, tasks: &[Task]) {
            println!("\n╔════════════════════════════════════════╗");
            println!("║           YOUR TASKS                   ║");
            println!("╚════════════════════════════════════════╝");

            if tasks.is_empty() {
                println!("  No tasks yet! Add one to get started.");
            } else {
                for task in tasks {
                    let status = if task.completed { "✓" } else { " " };
                    println!("  [{}] {} - {}", status, task.id, task.title);
                }
            }
            println!("────────────────────────────────────────");
        }

        /// Displays a success message
        pub fn show_success(&self, message: &str) {
            println!("✓ {}", message);
        }

        /// Displays an error message
        pub fn show_error(&self, message: &str) {
            println!("✗ Error: {}", message);
        }

        /// Prompts the user for input with a custom message
        pub fn prompt(&self, message: &str) {
            print!("  {}: ", message);
        }
    }
}

// ============================================================================
// CONTROLLER MODULE
// ============================================================================
// The Controller handles user input and coordinates between Model and View.
// It contains the application logic that ties everything together.

mod controller {
    use super::model::TodoModel;
    use super::view::TodoView;
    use std::io::{self, Write};

    /// The main controller that orchestrates the MVC pattern
    /// It owns both the model and the view, and handles user interactions
    pub struct TodoController {
        model: TodoModel,
        view: TodoView,
    }

    impl TodoController {
        /// Creates a new controller with an empty model and view
        pub fn new() -> Self {
            TodoController {
                model: TodoModel::new(),
                view: TodoView::new(),
            }
        }

        /// Main application loop
        /// Continues until the user chooses to exit
        pub fn run(&mut self) {
            loop {
                self.view.show_menu();

                // Get user input
                let choice = self.read_line();

                // Process the user's choice
                match choice.trim() {
                    "1" => self.view_tasks(),
                    "2" => self.add_task(),
                    "3" => self.toggle_task(),
                    "4" => self.remove_task(),
                    "5" => {
                        println!("\nGoodbye! 👋");
                        break;
                    }
                    _ => self.view.show_error("Invalid choice. Please try again."),
                }
            }
        }

        /// Handles the "view all tasks" action
        /// Retrieves tasks from the model and passes them to the view
        fn view_tasks(&mut self) {
            let tasks = self.model.get_all_tasks();
            self.view.display_tasks(&tasks);
        }

        /// Handles the "add task" action
        /// Gets input from user, validates it, and updates the model
        fn add_task(&mut self) {
            self.view.prompt("Enter task title");
            io::stdout().flush().unwrap(); // Ensure prompt is displayed

            let title = self.read_line();

            if title.trim().is_empty() {
                self.view.show_error("Task title cannot be empty");
                return;
            }

            let id = self.model.add_task(title.trim().to_string());
            self.view
                .show_success(&format!("Task added with ID: {}", id));
        }

        /// Handles the "toggle task" action
        /// Gets task ID from user and updates its completion status
        fn toggle_task(&mut self) {
            self.view.prompt("Enter task ID to toggle");
            io::stdout().flush().unwrap();

            let input = self.read_line();

            match input.trim().parse::<u32>() {
                Ok(id) => {
                    if self.model.toggle_task(id) {
                        self.view.show_success(&format!("Task {} toggled", id));
                    } else {
                        self.view.show_error(&format!("Task {} not found", id));
                    }
                }
                Err(_) => self.view.show_error("Invalid ID. Please enter a number."),
            }
        }

        /// Handles the "remove task" action
        /// Gets task ID from user and removes it from the model
        fn remove_task(&mut self) {
            self.view.prompt("Enter task ID to remove");
            io::stdout().flush().unwrap();

            let input = self.read_line();

            match input.trim().parse::<u32>() {
                Ok(id) => {
                    if self.model.remove_task(id) {
                        self.view.show_success(&format!("Task {} removed", id));
                    } else {
                        self.view.show_error(&format!("Task {} not found", id));
                    }
                }
                Err(_) => self.view.show_error("Invalid ID. Please enter a number."),
            }
        }

        /// Helper function to read a line from standard input
        /// In a real application, you might want more sophisticated input handling
        fn read_line(&self) -> String {
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");
            input
        }
    }
}

// ============================================================================
// MAIN FUNCTION
// ============================================================================
// Entry point that creates the controller and starts the application

fn main() {
    // Create a new controller (which internally creates the model and view)
    let mut controller = controller::TodoController::new();

    // Start the application loop
    // The controller handles all user interactions and coordinates
    // between the model (data) and view (presentation)
    controller.run();
}
