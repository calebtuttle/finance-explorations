use crate::onboarding::steps_for;
use crate::types::{Answer, Profile, StepId};

impl Profile {
    pub fn answer(&self, step: StepId) -> Answer {
        self.0.get(&step).copied().unwrap_or(Answer::Unsure)
    }

    pub fn yes(&self, step: StepId) -> bool {
        self.answer(step) == Answer::Yes
    }

    pub fn valid(&self) -> bool {
        steps_for(self)
            .iter()
            .filter(|step| {
                self.0
                    .get(&step.id)
                    .is_some_and(|answer| step.label(*answer).is_some())
            })
            .count()
            == self.0.len()
    }

    pub fn complete(&self) -> bool {
        self.0.len() == steps_for(self).len() && self.valid()
    }

    // Recheck scope on edits. For example, a renter's answer about their policy
    // must not become an answer about a newly purchased home.
    pub fn respond(&mut self, id: StepId, answer: Answer) {
        let before = steps_for(self);
        self.0.insert(id, answer);
        let after = steps_for(self);
        for step in before {
            if !after
                .iter()
                .any(|s| s.id == step.id && s.prompt == step.prompt)
            {
                self.0.remove(&step.id);
            }
        }
    }
}
