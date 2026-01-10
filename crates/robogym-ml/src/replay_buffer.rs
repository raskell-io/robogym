use robogym_core::{Action, Observation};

/// A single transition in the environment
#[derive(Clone)]
pub struct Transition {
    pub observation: Observation,
    pub action: Action,
    pub reward: f32,
    pub next_observation: Observation,
    pub done: bool,
    pub log_prob: f32,
    pub value: f32,
}

/// Buffer for storing experience during training
pub struct ReplayBuffer {
    transitions: Vec<Transition>,
    capacity: usize,
}

impl ReplayBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            transitions: Vec::with_capacity(capacity),
            capacity,
        }
    }

    pub fn push(&mut self, transition: Transition) {
        if self.transitions.len() >= self.capacity {
            self.transitions.remove(0);
        }
        self.transitions.push(transition);
    }

    pub fn clear(&mut self) {
        self.transitions.clear();
    }

    pub fn len(&self) -> usize {
        self.transitions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.transitions.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Transition> {
        self.transitions.iter()
    }

    /// Compute returns and advantages using GAE
    pub fn compute_returns(&self, gamma: f32, gae_lambda: f32) -> (Vec<f32>, Vec<f32>) {
        let n = self.transitions.len();
        let mut returns = vec![0.0; n];
        let mut advantages = vec![0.0; n];

        let mut last_gae = 0.0;
        let mut last_return = 0.0;

        for i in (0..n).rev() {
            let t = &self.transitions[i];
            let next_value = if i == n - 1 || t.done {
                0.0
            } else {
                self.transitions[i + 1].value
            };

            let delta = t.reward + gamma * next_value * (1.0 - t.done as i32 as f32) - t.value;
            last_gae = delta + gamma * gae_lambda * (1.0 - t.done as i32 as f32) * last_gae;
            advantages[i] = last_gae;

            last_return = t.reward + gamma * (1.0 - t.done as i32 as f32) * last_return;
            returns[i] = last_return;
        }

        (returns, advantages)
    }

    /// Get all transitions as vectors for batch processing
    pub fn get_batch(&self) -> (&[Transition], Vec<f32>, Vec<f32>) {
        let (returns, advantages) = self.compute_returns(0.99, 0.95);
        (&self.transitions, returns, advantages)
    }
}
