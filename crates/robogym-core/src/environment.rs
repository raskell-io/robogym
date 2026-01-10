use crate::{Action, ActionSpace, Observation, ObservationSpace};
use serde::{Deserialize, Serialize};

/// Configuration for an environment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentConfig {
    pub name: String,
    pub max_steps: usize,
    pub arena_size: f32,
    pub num_obstacles: usize,
}

impl Default for EnvironmentConfig {
    fn default() -> Self {
        Self {
            name: "navigation".to_string(),
            max_steps: 1000,
            arena_size: 10.0,
            num_obstacles: 5,
        }
    }
}

/// Result of taking a step in the environment
#[derive(Debug, Clone)]
pub struct StepResult {
    pub observation: Observation,
    pub reward: f32,
    pub terminated: bool,
    pub truncated: bool,
    pub info: StepInfo,
}

/// Additional information from a step
#[derive(Debug, Clone, Default)]
pub struct StepInfo {
    pub distance_to_goal: Option<f32>,
    pub collision: bool,
    pub goal_reached: bool,
}

/// Trait for environments
pub trait Environment: Send + Sync {
    /// Get the observation space
    fn observation_space(&self) -> &ObservationSpace;

    /// Get the action space
    fn action_space(&self) -> &ActionSpace;

    /// Reset the environment and return initial observation
    fn reset(&mut self) -> Observation;

    /// Take a step with the given action
    fn step(&mut self, action: &Action) -> StepResult;

    /// Get the current step count
    fn current_step(&self) -> usize;

    /// Check if episode is done
    fn is_done(&self) -> bool;
}
