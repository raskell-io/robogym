<p align="center">
  <img src=".github/brand/robogym-icon.svg" alt="" width="96" height="96">
</p>

<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/brand/robogym-wordmark-dark.svg">
    <img alt="robogym" src=".github/brand/robogym-wordmark-light.svg" height="56">
  </picture>
</h1>

<p align="center">
  <em>Train robotic agents in your browser.</em>
</p>

robogym is a robotics training simulator written in Rust with Bevy, compiled to WebAssembly and
installable as a PWA. Build a robot, drop it into an environment, and train a policy on it, all on
your own machine. The goal is to make robotics something anyone can try without a lab.

> Early scaffold. Expect most things to be missing or to move.

## Layout

| Crate | What it holds |
| --- | --- |
| `robogym-core` | robots, actuators, sensors, observations, environments |
| `robogym-physics` | the physics world and bodies, on Rapier |
| `robogym-ml` | policies, a replay buffer, the trainer, PPO (on Burn) |
| `robogym-ui` | the robot builder, environment view and training panel (egui) |

The app itself is in `src/`, and the PWA shell (`index.html`, manifest, service worker) is in `web/`.

## Run

```bash
cargo run --release
```

## License

MIT OR Apache-2.0
