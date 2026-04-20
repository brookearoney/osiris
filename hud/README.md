# Osiris HUD (Quest 3 — passthrough)

## Setup
1. Install **Unity Hub** + **Unity 6.0 LTS** with Android Build Support (NDK + SDK + JDK).
2. Open this folder in Unity Hub → "Add project from disk" → `hud/`.
3. In Package Manager, install:
   - `com.unity.xr.openxr` (with Meta XR feature group)
   - `com.unity.xr.interaction.toolkit` (or MRTK3 via UPM)
   - `com.unity.webrtc`
4. Generate C# bindings: `make proto-cs` from repo root.

## Architecture

```
WebRTC datachannel  ──▶  DecisionFeed (subscribes osiris.decisions.v1)
                              │
                              ▼
                       OverlayDirector
                              │
            ┌─────────────────┼─────────────────┐
            ▼                 ▼                 ▼
      BoundingMarker    CalloutLabel      StatusStrip
       (per track)      (per critical)    (edge of vision)
```

All overlays are children of an XR Origin → Camera world-space canvas. Markers
are positioned by re-projecting the (normalized) BBox through the camera
intrinsics + pose at the timestamp the frame was captured.

## Visual rules (must match `hud/mockup/index.html`)

- **No fills.** Bounding markers are angular SDF corner brackets only.
- **No motion** on label position. Fade in 120 ms, fade out 80 ms.
- **Type:** `Rajdhani` for labels, `JetBrains Mono` for telemetry.
- **Color** per `Action` enum (see `proto/osiris.proto`).
- **Visor frame** uses `assets/HUD Frame.svg` as the field-of-view mask.

## Mockup-first workflow

The HTML mockup at `hud/mockup/index.html` is the **source of truth** for the
visual design. When changing the look, update the mockup first, get sign-off,
then mirror it in Unity. Do not invent new visual states in Unity.
