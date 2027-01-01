pub struct Mechanic {
    name: String,
    description: String,
    role_names: Vec<String>,
}

impl Mechanic {
    pub fn new(name: String, description: String, role_names: Vec<String>) -> Self {
        Self {
            name,
            description,
            role_names,
        }
    }

    pub fn output(&self) {
        println!("Mechanic: {}, {}", self.name, self.description);
        if !self.role_names.is_empty() {
            println!("With designated roles: {}", &self.role_names.join(", "));
        }
    }
}
