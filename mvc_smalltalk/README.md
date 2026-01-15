## 1. Classic MVC (Smalltalk-style) - What you're describing:

* View observes Model directly
* Controller updates Model
* Model notifies View of changes
* View and Controller are separate

## 2. Modern MVC (what I implemented) - More common in applications:

* Controller owns both Model and View
* Controller is the mediator between them
* View never talks to Model directly
* This is closer to MVP (Model-View-Presenter)


## Key differences in Classic MVC:

1. View has a reference to Model (Rc<RefCell<TodoModel>>)
1. Model notifies observers when it changes (Observer pattern)
1. Controller only updates Model, never tells View to refresh
1. View automatically refreshes when Model notifies it

Relationships:

* Model ← Controller (Controller updates Model)
* Model → View (Model notifies View)
* View → Model (View reads from Model)
* Controller and View are independent




