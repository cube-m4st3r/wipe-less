use crate::encounter::Encounter;

pub enum ActivityKind {
    Raid,
    Dungeon,
}

pub struct Activity {
    name: String,
    encounters: Vec<Encounter>,
    kind: ActivityKind,
}

impl Activity {
    pub fn new(name: String, encounters: Vec<Encounter>, kind: ActivityKind) -> Self {
        Self {
            name,
            encounters,
            kind,
        }
    }

    pub fn output(&self) {
        let activity_kind: &str = match self.kind {
            ActivityKind::Dungeon => "Dungeon",
            ActivityKind::Raid => "Raid",
        };

        let encounter_wording: &str = if self.encounters.len() > 1 {
            "Encounters"
        } else {
            "Encounter"
        };
        println!(
            "{}: {}, with the following {}:",
            activity_kind, self.name, encounter_wording
        );
        for encounter in &self.encounters {
            println!("{}", encounter.to_text());
        }
    }
}
