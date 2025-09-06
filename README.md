# Bevy Picking Examples

A Bevy game engine example demonstrating custom ray-triangle intersection and bevy built-in picking systems.

(for Bevy version 0.16.1 as of inital commit)

This is probably not a great example to follow, but creating it has helped me to understand more about rust\bevy and particullarly how to use and/or implement mesh picking (probalby not useful for UI stuff).

## Project Structure

```bash
src/
├── lib.rs              # Library root with public API
├── main.rs             # Binary entry point
├── components.rs       # Game components (EphemeralMarker, HittableTarget)
├── resources.rs        # Game resources (UiState, PickingMode)
├── utils.rs            # Utility functions (ray intersection, wireframe generation)
└── systems/            # Game systems organized by functionality
    ├── mod.rs          # Systems module root
    ├── setup.rs        # Scene setup system
    ├── ui.rs           # UI system using egui
    ├── raycast.rs      # Custom raycasting system
    ├── despawn.rs      # Marker cleanup system
    └── picking.rs      # Built-in picking system

tests/                  # Integration and unit tests
├── unit_tests.rs       # Basic unit tests
└── wireframe_tests.rs  # Wireframe generation tests
```

## Features

- **Custom Raycasting**: Triangle-level ray intersection using the Moller-Trumbore algorithm
- **Built-in Picking**: Integration with Bevy's picking system
- **Visual Debugging**: Red sphere markers show hit points
- **Wireframe Rendering**: Automatic wireframe overlay generation
- **Interactive UI**: Minimal egui-based debug controls

## Building and Running

```bash
# Run the application
cargo run
```

```bash
# Run tests
cargo test
```

```bash
# Build documentation
cargo doc --open
```

## Usage

The application displays a 3D scene with 5 cubes, a translucent sphere with a wireframe overlay and a non-pickable Plane3d mesh in the background.

### Use the debug panel to

- Toggle raycast visualization
- Switch between custom and built-in picking modes
- Adjust marker duration
- Test a couple of common UI controls

Click on objects to see intersection markers appear at hit points.

## Architecture

### Components

- `EphemeralMarker`: Marks temporary entities with cleanup timers
- `HittableTarget`: Marks entities that can be hit by rays (only required by the custom picking system)

### Resources

- `UiState`: Contains UI state and picking configuration
- `PickingMode`: Enum for switching between custom and built-in picking

### Systems

- **Setup**: Creates the 3D scene with cameras, lights, and test objects
- **UI**: Manages the egui debug interface
- **Raycast**: Performs custom ray-triangle intersection
- **Despawn**: Cleans up expired marker entities
- **Picking**: Handles built-in Bevy picking events

### Utilities

- Ray-triangle intersection mathematics
- Triangle processing for indexed and non-indexed meshes
- Wireframe mesh generation from solid meshes

## License

Licensed under either of

- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)

- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
