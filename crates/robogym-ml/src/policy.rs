use burn::nn::{Linear, LinearConfig, Relu};
use burn::prelude::*;
use robogym_core::{Action, Observation};

/// Trait for policies that map observations to actions
pub trait Policy: Send + Sync {
    /// Select an action given an observation
    fn act(&self, observation: &Observation) -> Action;

    /// Get the action with exploration noise (for training)
    fn act_stochastic(&self, observation: &Observation) -> (Action, f32);
}

/// Simple MLP policy network
#[derive(Module, Debug)]
pub struct PolicyNetwork<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
    fc3: Linear<B>,
    activation: Relu,
}

impl<B: Backend> PolicyNetwork<B> {
    pub fn new(device: &B::Device, obs_dim: usize, action_dim: usize, hidden_dim: usize) -> Self {
        Self {
            fc1: LinearConfig::new(obs_dim, hidden_dim).init(device),
            fc2: LinearConfig::new(hidden_dim, hidden_dim).init(device),
            fc3: LinearConfig::new(hidden_dim, action_dim).init(device),
            activation: Relu::new(),
        }
    }

    pub fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.fc1.forward(x);
        let x = self.activation.forward(x);
        let x = self.fc2.forward(x);
        let x = self.activation.forward(x);
        let x = self.fc3.forward(x);
        // Tanh to bound outputs to [-1, 1]
        x.tanh()
    }
}

/// Value network for estimating state values
#[derive(Module, Debug)]
pub struct ValueNetwork<B: Backend> {
    fc1: Linear<B>,
    fc2: Linear<B>,
    fc3: Linear<B>,
    activation: Relu,
}

impl<B: Backend> ValueNetwork<B> {
    pub fn new(device: &B::Device, obs_dim: usize, hidden_dim: usize) -> Self {
        Self {
            fc1: LinearConfig::new(obs_dim, hidden_dim).init(device),
            fc2: LinearConfig::new(hidden_dim, hidden_dim).init(device),
            fc3: LinearConfig::new(hidden_dim, 1).init(device),
            activation: Relu::new(),
        }
    }

    pub fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let x = self.fc1.forward(x);
        let x = self.activation.forward(x);
        let x = self.fc2.forward(x);
        let x = self.activation.forward(x);
        self.fc3.forward(x)
    }
}
