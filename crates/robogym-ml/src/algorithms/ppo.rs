use serde::{Deserialize, Serialize};

/// Configuration specific to PPO algorithm
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PpoConfig {
    /// Clipping parameter for policy updates
    pub clip_epsilon: f32,
    /// Number of epochs to train on each batch
    pub n_epochs: usize,
    /// Mini-batch size for updates
    pub mini_batch_size: usize,
    /// Target KL divergence for early stopping
    pub target_kl: Option<f32>,
    /// Whether to normalize advantages
    pub normalize_advantage: bool,
}

impl Default for PpoConfig {
    fn default() -> Self {
        Self {
            clip_epsilon: 0.2,
            n_epochs: 10,
            mini_batch_size: 64,
            target_kl: Some(0.01),
            normalize_advantage: true,
        }
    }
}

/// Compute the PPO surrogate loss
pub fn ppo_loss(
    ratio: f32,
    advantage: f32,
    clip_epsilon: f32,
) -> f32 {
    let clipped_ratio = ratio.clamp(1.0 - clip_epsilon, 1.0 + clip_epsilon);
    let surr1 = ratio * advantage;
    let surr2 = clipped_ratio * advantage;
    -surr1.min(surr2)
}

/// Normalize advantages (zero mean, unit variance)
pub fn normalize_advantages(advantages: &mut [f32]) {
    if advantages.is_empty() {
        return;
    }

    let mean: f32 = advantages.iter().sum::<f32>() / advantages.len() as f32;
    let var: f32 = advantages.iter().map(|a| (a - mean).powi(2)).sum::<f32>() / advantages.len() as f32;
    let std = (var + 1e-8).sqrt();

    for a in advantages.iter_mut() {
        *a = (*a - mean) / std;
    }
}
