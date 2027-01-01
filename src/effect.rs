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

    pub fn output(&self) {
        let effect_kind: &str = match self.kind {
            EffectKind::Buff => "Buff",
            EffectKind::Debuff => "Debuff",
        };

        println!("{}: {}, {}", effect_kind, self.name, self.description);
    }
}
