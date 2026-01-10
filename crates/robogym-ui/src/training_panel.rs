use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use robogym_ml::{Trainer, TrainerConfig};

/// Plugin for the training control panel
pub struct TrainingPanelPlugin;

impl Plugin for TrainingPanelPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(TrainerState::default())
            .add_systems(Update, training_panel_ui);
    }
}

/// Resource holding the trainer state
#[derive(Resource, Default)]
pub struct TrainerState {
    pub trainer: Option<Trainer>,
    pub reward_history: Vec<f32>,
}

impl TrainerState {
    pub fn init(&mut self) {
        self.trainer = Some(Trainer::new(TrainerConfig::default()));
    }

    pub fn record_reward(&mut self, reward: f32) {
        self.reward_history.push(reward);
        if self.reward_history.len() > 100 {
            self.reward_history.remove(0);
        }
    }
}

fn training_panel_ui(mut contexts: EguiContexts, mut state: ResMut<TrainerState>) {
    // Initialize trainer if needed
    if state.trainer.is_none() {
        state.init();
    }

    // Clone data we need to display to avoid borrow issues
    let reward_history = state.reward_history.clone();
    let trainer_data = state.trainer.as_ref().map(|t| {
        (
            t.is_training,
            t.stats.episode,
            t.stats.total_steps,
            t.stats.episode_reward,
            t.stats.avg_reward,
            t.config.learning_rate,
            t.config.gamma,
            t.config.clip_epsilon,
        )
    });

    egui::Window::new("Training")
        .default_pos([10.0, 10.0])
        .default_width(250.0)
        .show(contexts.ctx_mut(), |ui| {
            if let Some((
                is_training,
                episode,
                total_steps,
                episode_reward,
                avg_reward,
                learning_rate,
                gamma,
                clip_epsilon,
            )) = trainer_data
            {
                // Training toggle
                let button_text = if is_training {
                    "Stop Training"
                } else {
                    "Start Training"
                };
                if ui.button(button_text).clicked() {
                    if let Some(trainer) = &mut state.trainer {
                        trainer.toggle();
                    }
                }

                ui.separator();

                // Stats display
                ui.heading("Statistics");
                ui.label(format!("Episode: {}", episode));
                ui.label(format!("Total Steps: {}", total_steps));
                ui.label(format!("Episode Reward: {:.2}", episode_reward));
                ui.label(format!("Avg Reward: {:.2}", avg_reward));

                ui.separator();

                // Simple reward history display (ASCII sparkline)
                ui.heading("Reward History");
                if !reward_history.is_empty() {
                    let min = reward_history
                        .iter()
                        .cloned()
                        .fold(f32::INFINITY, f32::min);
                    let max = reward_history
                        .iter()
                        .cloned()
                        .fold(f32::NEG_INFINITY, f32::max);
                    let range = (max - min).max(0.001);

                    // Simple bar visualization
                    let bars: String = reward_history
                        .iter()
                        .rev()
                        .take(20)
                        .map(|&r| {
                            let normalized = (r - min) / range;
                            match (normalized * 8.0) as u8 {
                                0 => '▁',
                                1 => '▂',
                                2 => '▃',
                                3 => '▄',
                                4 => '▅',
                                5 => '▆',
                                6 => '▇',
                                _ => '█',
                            }
                        })
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect();

                    ui.monospace(bars);
                    ui.label(format!("Range: [{:.1}, {:.1}]", min, max));
                } else {
                    ui.label("No data yet");
                }

                ui.separator();

                // Config display
                ui.collapsing("Config", |ui| {
                    ui.label(format!("Learning Rate: {}", learning_rate));
                    ui.label(format!("Gamma: {}", gamma));
                    ui.label(format!("Clip Epsilon: {}", clip_epsilon));
                });
            }
        });
}
