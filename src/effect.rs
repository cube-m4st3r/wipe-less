#[derive(Debug)]
pub enum EffectKind {
    Buff,
    Debuff,
}

pub struct Effect {
    name: String,
    description: String,
    kind: EffectKind,
}

impl Effect {
    pub fn new(name: String, description: String, kind: EffectKind) -> Self {
        Self {
            name,
            description,
            kind,
        }
    }

    pub fn to_text(&self) -> String {
        let effect_kind: &str = match self.kind {
            EffectKind::Buff => "Buff",
            EffectKind::Debuff => "Debuff",
        };

        format!("{}: {}, {}", effect_kind, self.name, self.description)
    }
}
