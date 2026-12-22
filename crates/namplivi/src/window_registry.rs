//! What the application's windows other than the main one give while they are open, each found by its
//! window.

use std::cell::RefCell;
use std::thread::LocalKey;

/// What each open window gives, by its handle.
pub struct Registry<T>(RefCell<Vec<(usize, T)>>);

impl<T> Registry<T> {
    pub const fn new() -> Registry<T> {
        Registry(RefCell::new(Vec::new()))
    }

    /// Whether the window `root` gives something.
    pub fn has(&self, root: usize) -> bool {
        self.0.borrow().iter().any(|(one, _)| *one == root)
    }

    /// The windows that give something.
    pub fn roots(&self) -> Vec<usize> {
        self.0.borrow().iter().map(|(one, _)| *one).collect()
    }

    /// What the window `root` gives, read outside the borrow: using it may open a window that
    /// registers in turn.
    pub fn of(&self, root: usize) -> Option<T>
    where
        T: Clone,
    {
        let given = self.0.borrow();
        let found = given.iter().find(|(one, _)| *one == root);
        found.map(|(_, given)| given.clone())
    }

    fn forget(&self, root: usize) {
        self.0.borrow_mut().retain(|(one, _)| *one != root);
    }
}

/// What a window gives while it is open; dropping it takes it away.
#[must_use = "what the window gives goes as soon as this is dropped"]
pub struct Registered<T: 'static> {
    registry: &'static LocalKey<Registry<T>>,
    root: usize,
}

impl<T> Registered<T> {
    /// The window `root` gives `given`, in place of what a former window of the same handle gave.
    pub fn new(registry: &'static LocalKey<Registry<T>>, root: usize, given: T) -> Registered<T> {
        registry.with(|all| {
            all.forget(root);
            all.0.borrow_mut().push((root, given));
        });
        Registered { registry, root }
    }
}

impl<T> Drop for Registered<T> {
    fn drop(&mut self) {
        self.registry.with(|all| all.forget(self.root));
    }
}
