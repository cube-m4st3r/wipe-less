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

    pub fn to_text(&self) -> String {
        let mut wording = format!("Mechanic: {}, {}.", self.name, self.description);
        if !self.role_names.is_empty() {
            wording.push_str(&format!(
                "\nWith designated roles: {}",
                self.role_names.join(", ")
            ));
        }
        return wording;
    }
}
