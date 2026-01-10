use serde::{Deserialize, Serialize};

/// Defines the shape and bounds of observations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservationSpace {
    /// Dimension of the observation vector
    pub dimension: usize,
    /// Optional bounds for each dimension [low, high]
    pub bounds: Option<Vec<(f32, f32)>>,
}

impl ObservationSpace {
    pub fn new(dimension: usize) -> Self {
        Self {
            dimension,
            bounds: None,
        }
    }

    pub fn with_bounds(mut self, bounds: Vec<(f32, f32)>) -> Self {
        assert_eq!(bounds.len(), self.dimension);
        self.bounds = Some(bounds);
        self
    }
}

/// Defines the shape and bounds of actions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionSpace {
    /// Dimension of the action vector
    pub dimension: usize,
    /// Bounds for each dimension [low, high]
    pub bounds: Vec<(f32, f32)>,
}

impl ActionSpace {
    pub fn new(dimension: usize) -> Self {
        Self {
            dimension,
            bounds: vec![(-1.0, 1.0); dimension],
        }
    }

    pub fn with_bounds(mut self, bounds: Vec<(f32, f32)>) -> Self {
        assert_eq!(bounds.len(), self.dimension);
        self.bounds = bounds;
        self
    }

    /// Clip an action to the bounds
    pub fn clip(&self, action: &[f32]) -> Vec<f32> {
        action
            .iter()
            .zip(&self.bounds)
            .map(|(&a, &(low, high))| a.clamp(low, high))
            .collect()
    }
}

/// An observation from the environment
#[derive(Debug, Clone)]
pub struct Observation {
    pub data: Vec<f32>,
}

impl Observation {
    pub fn new(data: Vec<f32>) -> Self {
        Self { data }
    }

    pub fn zeros(dimension: usize) -> Self {
        Self {
            data: vec![0.0; dimension],
        }
    }
}

/// An action to take in the environment
#[derive(Debug, Clone)]
pub struct Action {
    pub data: Vec<f32>,
}

impl Action {
    pub fn new(data: Vec<f32>) -> Self {
        Self { data }
    }

    pub fn zeros(dimension: usize) -> Self {
        Self {
            data: vec![0.0; dimension],
        }
    }
}
