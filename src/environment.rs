use std::collections::HashMap;
use crate::object::Object;

#[derive(Debug, Clone)]
pub struct Environment {
    values: HashMap<String, Object>,
    parent: Option<Box<Environment>>,
}

impl Environment {
    pub fn new() -> Self {
        Environment {
            values: HashMap::new(),
            parent: None,
        }
    }

    pub fn new_with_parent(parent: Environment) -> Self {
        Environment {
            values: HashMap::new(),
            parent: Some(Box::new(parent)),
        }
    }

    pub fn define(&mut self, name: String, value: Object) {
        self.values.insert(name, value);
    }

    pub fn get(&self, name: &str) -> Result<Object, String> {
        if let Some(value) = self.values.get(name) {
            return Ok(value.clone());
        }

        if let Some(ref parent) = self.parent {
            return parent.get(name);
        }

        Err(format!("Undefined variable '{}'", name))
    }

    pub fn assign(&mut self, name: &str, value: Object) -> Result<(), String> {
        if self.values.contains_key(name) {
            self.values.insert(name.to_string(), value);
            return Ok(());
        }

        if let Some(ref mut parent) = self.parent {
            return parent.assign(name, value);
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
        let ancestor = self.ancestor_mut(distance);
        match ancestor {
            Some(env) => {
                env.values.insert(name.to_string(), value);
                Ok(())
            }
            None => Err(format!("Undefined variable '{}'", name))
        }
    }

    fn ancestor(&self, distance: usize) -> Option<&Environment> {
        let mut environment = self;
        for _ in 0..distance {
            if let Some(ref parent) = environment.parent {
                environment = parent.as_ref();
            } else {
                return None;
            }
        }
        Some(environment)
    }

    fn ancestor_mut(&mut self, distance: usize) -> Option<&mut Environment> {
        let mut environment = self;
        for _ in 0..distance {
            if let Some(ref mut parent) = environment.parent {
                environment = parent.as_mut();
            } else {
                return None;
            }
        }
        Some(environment)
    }
}