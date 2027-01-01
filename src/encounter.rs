use crate::effect::Effect;
use crate::mechanic::Mechanic;
use crate::role::Role;

pub struct Encounter {
    name: String,
    roles: Vec<Role>,
    boss: Option<String>,
    mechanics: Vec<Mechanic>,
    effects: Vec<Effect>,
}

impl Encounter {
    pub fn new(
        name: String,
        roles: Vec<Role>,
        boss: Option<String>,
        mechanics: Vec<Mechanic>,
        effects: Vec<Effect>,
    ) -> Self {
        Self {
            name,
            roles,
            boss,
            mechanics,
            effects,
        }
    }

    pub fn output(&self) {
        println!("Encounter: {}, with the following roles:", self.name);
        for role in &self.roles {
            println!("{}", role.to_text());
        }
        if let Some(boss_name) = &self.boss {
            println!("With the following Boss: {}", boss_name)
        }

        println!("Including following mechanics:");
        for mechanic in &self.mechanics {
            println!("{}", mechanic.to_text());
        }

        println!("Featuring following effects:");
        for effect in &self.effects {
            println!("{}", effect.to_text());
        }
    }
}
