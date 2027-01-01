pub struct Mechanic {
    name: String,
    description: String,
}

impl Mechanic {
    pub fn new(name: String, description: String) -> Self {
        Self { name, description }
    }

    pub fn output(&self) {
        println!("Mechanic: {}, {}", self.name, self.description);
    }
}
