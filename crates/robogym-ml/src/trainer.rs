use serde::{Deserialize, Serialize};

/// Configuration for training
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainerConfig {
    pub learning_rate: f32,
    pub gamma: f32,
    pub gae_lambda: f32,
    pub clip_epsilon: f32,
    pub entropy_coef: f32,
    pub value_coef: f32,
    pub max_grad_norm: f32,
    pub batch_size: usize,
    pub n_epochs: usize,
    pub n_steps: usize,
}

impl Default for TrainerConfig {
    fn default() -> Self {
        Self {
            learning_rate: 3e-4,
            gamma: 0.99,
            gae_lambda: 0.95,
            clip_epsilon: 0.2,
            entropy_coef: 0.01,
            value_coef: 0.5,
            max_grad_norm: 0.5,
            batch_size: 64,
            n_epochs: 10,
            n_steps: 2048,
        }
    }
}

/// Statistics from training
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrainingStats {
    pub episode: usize,
    pub total_steps: usize,
    pub episode_reward: f32,
    pub episode_length: usize,
    pub policy_loss: f32,
    pub value_loss: f32,
    pub entropy: f32,
    pub avg_reward: f32,
}

impl TrainingStats {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_episode(&mut self, reward: f32, length: usize) {
        self.episode += 1;
        self.episode_reward = reward;
        self.episode_length = length;
        self.total_steps += length;
        // Running average
        self.avg_reward = self.avg_reward * 0.99 + reward * 0.01;
    }
}

/// Trainer state machine
pub struct Trainer {
    pub config: TrainerConfig,
    pub stats: TrainingStats,
    pub is_training: bool,
}

impl Trainer {
    pub fn new(config: TrainerConfig) -> Self {
        Self {
            config,
            stats: TrainingStats::new(),
            is_training: false,
        }
    }

    pub fn start(&mut self) {
        self.is_training = true;
    }

    pub fn stop(&mut self) {
        self.is_training = false;
    }

    pub fn toggle(&mut self) {
        self.is_training = !self.is_training;
    }
}
