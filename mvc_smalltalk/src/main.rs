// cargo run -p mvc_smalltalk

// ============================================================================
// MODEL MODULE - The central hub that notifies observers
// ============================================================================
// In classic MVC, the Model doesn't know about View or Controller,
// but provides a way for observers to be notified of changes

mod model {
    use std::collections::HashMap;

    /// Trait for objects that want to observe model changes
    /// This is the key to classic MVC: the View implements this trait
    pub trait ModelObserver {
        fn on_model_changed(&mut self);
    }

    /// Represents a single task
    #[derive(Debug, Clone)]
    pub struct Task {
        pub id: u32,
        pub title: String,
        pub completed: bool,
    }

    /// The Model holds data and notifies observers when it changes
    /// It doesn't know what the observers do with the notifications
    pub struct TodoModel {
        tasks: HashMap<u32, Task>,
        next_id: u32,
        // Observers receive a snapshot of tasks to avoid RefCell reentrant borrow
        observers: Vec<Box<dyn FnMut(Vec<Task>)>>,
    }

    impl TodoModel {
        pub fn new() -> Self {
            TodoModel {
                tasks: HashMap::new(),
                next_id: 1,
                observers: Vec::new(),
            }
        }

        /// Register a callback to be notified of changes
        /// In a real app, this would take a trait object
        pub fn add_observer<F>(&mut self, callback: F)
        where
            F: FnMut(Vec<Task>) + 'static,
        {
            self.observers.push(Box::new(callback));
        }

        /// Notify all observers that the model has changed.
        /// Instead of having observers re-borrow the Model (which would cause a RefCell
        /// reentrant borrow panic), the Model pushes a data snapshot to observers.
        /// This is actually more faithful to original Smalltalk MVC, where notifications
        /// often included the changed data rather than requiring observers to pull it.
        fn notify_observers(&mut self) {
            let tasks = self.get_all_tasks();
            for observer in &mut self.observers {
                observer(tasks.clone());
            }
        }

        /// Add a task and notify observers
        pub fn add_task(&mut self, title: String) -> u32 {
            let id = self.next_id;
            let task = Task {
                id,
                title,
                completed: false,
            };

            self.tasks.insert(id, task);
            self.next_id += 1;

            // Key difference: Model notifies observers automatically
            self.notify_observers();

            id
        }

        /// Toggle task completion and notify observers
        pub fn toggle_task(&mut self, id: u32) -> bool {
            let result = if let Some(task) = self.tasks.get_mut(&id) {
                task.completed = !task.completed;
                true
            } else {
                false
            };

            if result {
                self.notify_observers();
            }

            result
        }

        /// Remove a task and notify observers
        pub fn remove_task(&mut self, id: u32) -> bool {
            let result = self.tasks.remove(&id).is_some();

            if result {
                self.notify_observers();
            }

            result
        }

        /// Get all tasks - Views call this when notified
        pub fn get_all_tasks(&self) -> Vec<Task> {
            let mut tasks: Vec<Task> = self.tasks.values().cloned().collect();
            tasks.sort_by_key(|task| task.id);
            tasks
        }

        pub fn get_task(&self, id: u32) -> Option<&Task> {
            self.tasks.get(&id)
        }
    }
}

// ============================================================================
// VIEW MODULE - Observes the Model and displays data
// ============================================================================
// In classic MVC, the View has a reference to the Model
// It pulls data from the Model when notified of changes

mod view {
    use super::model::{Task, TodoModel};
    use std::cell::RefCell;
    use std::rc::Rc;

    /// The View observes the Model and displays its state
    /// It has a reference to the Model to pull data when needed
    pub struct TodoView {
        model: Rc<RefCell<TodoModel>>,
    }

    impl TodoView {
        /// Create a new View that observes the given Model
        /// This is the key relationship: View knows about Model
        pub fn new(model: Rc<RefCell<TodoModel>>) -> Self {
            TodoView { model }
        }

        /// Called automatically when the Model changes (receives task snapshot)
        /// This is the observer pattern in action
        pub fn refresh(&self, tasks: Vec<Task>) {
            println!("\n┌────────────────────────────────────────┐");
            println!("│ MODEL CHANGED - VIEW AUTO-REFRESHING  │");
            println!("└────────────────────────────────────────┘");
            Self::render_tasks(&tasks);
        }

        /// Display all tasks by pulling them from the Model
        pub fn display_tasks(&self) {
            let model = self.model.borrow();
            let tasks = model.get_all_tasks();
            Self::render_tasks(&tasks);
        }

        /// Render task list (used by both refresh and display_tasks)
        fn render_tasks(tasks: &[Task]) {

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

        pub fn show_menu(&self) {
            println!("\n╔════════════════════════════════════════╗");
            println!("║    CLASSIC MVC TODO APPLICATION        ║");
            println!("╚════════════════════════════════════════╝");
            println!("  1. Add a new task");
            println!("  2. Toggle task completion");
            println!("  3. Remove a task");
            println!("  4. View tasks manually");
            println!("  5. Exit");
            println!("────────────────────────────────────────");
            print!("  Enter your choice: ");
        }

        pub fn show_success(&self, message: &str) {
            println!("✓ {}", message);
        }

        pub fn show_error(&self, message: &str) {
            println!("✗ Error: {}", message);
        }

        pub fn prompt(&self, message: &str) {
            print!("  {}: ", message);
        }
    }
}

// ============================================================================
// CONTROLLER MODULE - Handles user input and updates Model
// ============================================================================
// In classic MVC, the Controller:
// - Handles user input
// - Updates the Model
// - Does NOT tell the View to update (Model does that via observers)

mod controller {
    use super::model::TodoModel;
    use super::view::TodoView;
    use std::cell::RefCell;
    use std::io::{self, Write};
    use std::rc::Rc;

    /// Controller handles user input and updates the Model
    /// It does NOT directly update the View
    /// The View updates itself when the Model notifies it
    pub struct TodoController {
        model: Rc<RefCell<TodoModel>>,
        view: TodoView,
    }

    impl TodoController {
        /// Create a new Controller
        /// Notice how we set up the observer relationship here
        pub fn new() -> Self {
            // Create the Model wrapped in Rc<RefCell<>> for shared ownership
            let model = Rc::new(RefCell::new(TodoModel::new()));

            // Create the View that observes the Model
            let view = TodoView::new(Rc::clone(&model));

            // Set up the observer callback
            // When the Model changes, it will call view.refresh() with task snapshot
            let view_for_callback = TodoView::new(Rc::clone(&model));
            model.borrow_mut().add_observer(move |tasks| {
                view_for_callback.refresh(tasks);
            });

            TodoController { model, view }
        }

        /// Main application loop
        pub fn run(&mut self) {
            // Show initial state
            self.view.display_tasks();

            loop {
                self.view.show_menu();

                let choice = self.read_line();

                match choice.trim() {
                    "1" => self.add_task(),
                    "2" => self.toggle_task(),
                    "3" => self.remove_task(),
                    "4" => self.view.display_tasks(), // Manual refresh
                    "5" => {
                        println!("\nGoodbye! 👋");
                        break;
                    }
                    _ => self.view.show_error("Invalid choice. Please try again."),
                }
            }
        }

        /// Controller updates the Model
        /// The View will automatically refresh via the observer callback
        fn add_task(&mut self) {
            self.view.prompt("Enter task title");
            io::stdout().flush().unwrap();

            let title = self.read_line();

            if title.trim().is_empty() {
                self.view.show_error("Task title cannot be empty");
                return;
            }

            // Controller tells Model to change
            // Model notifies View automatically
            let id = self.model.borrow_mut().add_task(title.trim().to_string());
            self.view
                .show_success(&format!("Task added with ID: {}", id));
        }

        fn toggle_task(&mut self) {
            self.view.prompt("Enter task ID to toggle");
            io::stdout().flush().unwrap();

            let input = self.read_line();

            match input.trim().parse::<u32>() {
                Ok(id) => {
                    // Controller updates Model
                    // View refreshes automatically via observer pattern
                    if self.model.borrow_mut().toggle_task(id) {
                        self.view.show_success(&format!("Task {} toggled", id));
                    } else {
                        self.view.show_error(&format!("Task {} not found", id));
                    }
                }
                Err(_) => self.view.show_error("Invalid ID. Please enter a number."),
            }
        }

        fn remove_task(&mut self) {
            self.view.prompt("Enter task ID to remove");
            io::stdout().flush().unwrap();

            let input = self.read_line();

            match input.trim().parse::<u32>() {
                Ok(id) => {
                    // Controller updates Model
                    // View refreshes automatically
                    if self.model.borrow_mut().remove_task(id) {
                        self.view.show_success(&format!("Task {} removed", id));
                    } else {
                        self.view.show_error(&format!("Task {} not found", id));
                    }
                }
                Err(_) => self.view.show_error("Invalid ID. Please enter a number."),
            }
        }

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

fn main() {
    println!("╔══════════════════════════════════════════════╗");
    println!("║      CLASSIC MVC PATTERN DEMONSTRATION       ║");
    println!("╠══════════════════════════════════════════════╣");
    println!("║ Notice how the View automatically refreshes ║");
    println!("║ whenever the Model changes!                  ║");
    println!("║                                              ║");
    println!("║ Model → (notifies) → View                    ║");
    println!("║ Controller → (updates) → Model               ║");
    println!("╚══════════════════════════════════════════════╝");

    let mut controller = controller::TodoController::new();
    controller.run();
}
