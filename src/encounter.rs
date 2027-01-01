use crate::mechanic::Mechanic;
use crate::role::Role;

pub struct Encounter {
    name: String,
    roles: Vec<Role>,
    boss: Option<String>,
    mechanics: Vec<Mechanic>,
}

impl Encounter {
    pub fn new(
        name: String,
        roles: Vec<Role>,
        boss: Option<String>,
        mechanics: Vec<Mechanic>,
    ) -> Self {
        Self {
            name,
            roles,
            boss,
            mechanics,
        }
    }

    pub fn output(&self) {
        println!("Encounter: {}, with the following roles:", self.name);
        for role in &self.roles {
            role.output();
        }
        if let Some(boss_name) = &self.boss {
            println!("With the following Boss: {}", boss_name)
        }

        println!("Including following mechanics:");
        for mechanic in &self.mechanics {
            mechanic.output();
        }
    }
}
