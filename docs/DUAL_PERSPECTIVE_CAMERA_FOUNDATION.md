# Dual-Perspective Camera Foundation

Status: implementation foundation; renderer backend remains non-production.

## Ownership

The Genesis Engine renderer owns reusable camera state and view construction. Game-specific input mapping, player identity, weapon presentation, combat rules, and camera preference persistence remain in the consuming game. Platform clients translate OS input events and submit frames; they do not implement a second camera or rendering engine.

## API

- `CameraMode::FirstPerson` and `CameraMode::ThirdPerson` describe the active view.
- `CameraRig` owns yaw, pitch, mode switching, and camera construction.
- `CameraRigConfig` defines eye/target height, shoulder offset, third-person distance, look sensitivity, pitch limits, field of view, and clipping planes.
- `rotate` accepts relative look deltas and rejects non-finite input.
- `toggle_mode` switches perspective without resetting orientation.
- `camera(focus)` returns the existing renderer `Camera` contract.

## Safety and deterministic behavior

Configuration values are sanitized at construction. Pitch is clamped, yaw is normalized, and non-finite look deltas are ignored. The camera rig is backend-independent and introduces no graphics API dependency.

## Genesis Chronicles target mapping

Genesis Chronicles may bind a user preference to the mode and map platform input into relative look deltas. A future combat presentation layer can select first-person weapon/aim presentation or third-person character/over-shoulder presentation. Hybrid combat and world streaming remain game/runtime concerns, not camera-rig responsibilities.

## Explicit limitations

This change does not add a DirectX 12, Vulkan, or WebGPU backend; mesh/material GPU resource upload; skeletal GPU skinning; post-processing; ray tracing; or a production asset pipeline. Existing Null/CommandBuffer backends remain test infrastructure. No photorealistic output or frame-rate target is claimed by this foundation.

## Acceptance

- Unit tests cover default third-person framing, perspective toggle, orientation preservation, pitch clamp, invalid input, and configuration sanitization.
- Existing renderer tests remain unchanged.
- Windows host integration and visual GPU validation are separate gates.
