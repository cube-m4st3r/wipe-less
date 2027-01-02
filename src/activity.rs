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

    pub fn to_text(&self) -> String {
        let activity_kind: &str = match self.kind {
            ActivityKind::Dungeon => "Dungeon",
            ActivityKind::Raid => "Raid",
        };

        let encounter_wording: &str = if self.encounters.len() > 1 {
            "Encounters"
        } else {
            "Encounter"
        };
        let mut wording = format!(
            "{}: {}, with the following {}:",
            activity_kind, self.name, encounter_wording
        );
        for encounter in &self.encounters {
            wording.push_str(&format!("{}", encounter.to_text()));
        }
        wording
    }
}
