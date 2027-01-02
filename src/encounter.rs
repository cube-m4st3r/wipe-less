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

    pub fn to_text(&self) -> String {
        let mut wording = format!("Encounter: {}, with the following roles:", self.name);

        for role in &self.roles {
            wording.push_str(&format!("\n{}", role.to_text()));
        }

        if let Some(boss_name) = &self.boss {
            wording.push_str(&format!("\nWith the following Boss: {}", boss_name));
        }

        wording.push_str("\nIncluding following mechanics:");
        for mechanic in &self.mechanics {
            wording.push_str(&format!("\n{}", mechanic.to_text()));
        }

        wording.push_str(&format!("\nFeaturing following effects:"));
        for effect in &self.effects {
            wording.push_str(&format!("\n{}", effect.to_text()));
        }
        wording
    }
}
