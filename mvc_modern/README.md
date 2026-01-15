This example demonstrates the MVC pattern with:
## Model (model module):

* Manages application data (tasks)
* Provides methods to manipulate data (CRUD operations)
* No knowledge of how data is displayed

## View (view module):

* Handles all user interface rendering
* Displays menus, tasks, and messages
* No business logic, only presentation

## Controller (controller module):

* Coordinates between Model and View
* Handles user input
* Contains application flow logic
* Decides when to update the model and refresh the view

The separation of concerns makes the code:

* Testable: Each component can be tested independently
* Maintainable: Changes to UI don't affect business logic
* Scalable: Easy to add new features or swap implementations
