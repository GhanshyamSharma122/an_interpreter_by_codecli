use std::collections::HashMap;
use std::rc::Rc;
use std::cell::RefCell;
use crate::object::Object;

#[derive(Debug, Clone, PartialEq)]
pub struct Environment {
    values: HashMap<String, Object>,
    pub parent: Option<Rc<RefCell<Environment>>>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            values: HashMap::new(),
            parent: None,
        }
    }

    pub fn new_rc() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self::new()))
    }

    pub fn new_with_parent(parent: Rc<RefCell<Environment>>) -> Self {
        Environment {
            values: HashMap::new(),
            parent: Some(parent),
        }
    }

    pub fn new_with_parent_rc(parent: Rc<RefCell<Environment>>) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self::new_with_parent(parent)))
    }

    pub fn define(&mut self, name: String, value: Object) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &str) -> Result<Object, String> {
        if let Some(value) = self.values.get(name) {
            return Ok(value.clone());
        }

        if let Some(ref parent) = self.parent {
            return parent.borrow().get(name);
        }

        Err(format!("Undefined variable '{}'", name))
    }

    pub fn assign(&mut self, name: &str, value: Object) -> Result<(), String> {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            return Ok(());
        }

        if let Some(ref mut parent) = self.parent {
            return parent.borrow_mut().assign(name, value);
        }

        Err(format!("Undefined variable '{}'", name))
    }

    pub fn get_at(&self, distance: usize, name: &str) -> Result<Object, String> {
        let ancestor = self.ancestor(distance);
        match ancestor {
            Some(env) => {
                env.values.get(name)
                    .cloned()
                    .ok_or_else(|| format!("Undefined variable '{}'", name))
            }
            None => Err(format!("Undefined variable '{}'", name))
        }
    }

    pub fn assign_at(&mut self, distance: usize, name: &str, value: Object) -> Result<(), String> {
        // Need to be careful with ancestor_mut and RefCell
        // For simplicity in this interpreter, we can use the distance-based approach
        // if we have a way to traverse the Rc chain.
        let ancestor = self.ancestor_rc(distance);
        match ancestor {
            Some(env_rc) => {
                env_rc.borrow_mut().values.insert(name.to_string(), value);
                Ok(())
            }
            None => Err(format!("Undefined variable '{}'", name))
        }
    }

    fn ancestor(&self, distance: usize) -> Option<Environment> {
        // This is tricky because we can't easily return a reference into a RefCell
        // So we return a clone, but that's only for reading.
        // For writing, we need ancestor_rc.
        let mut current = self.clone();
        for _ in 0..distance {
            if let Some(parent) = current.parent {
                current = parent.borrow().clone();
            } else {
                return None;
            }
        }
        Some(current)
    }
    
    fn ancestor_rc(&self, distance: usize) -> Option<Rc<RefCell<Environment>>> {
        // We can't easily get an Rc to "self" if we only have &self.
        // But for this interpreter, distance 0 is usually not called or handled specially.
        if distance == 0 {
            return None; // Should be handled by the caller who has the Rc
        }
        
        let mut current = self.parent.clone();
        for _ in 1..distance {
            if let Some(env_rc) = current {
                current = env_rc.borrow().parent.clone();
            } else {
                return None;
            }
        }
        current
    }
}
