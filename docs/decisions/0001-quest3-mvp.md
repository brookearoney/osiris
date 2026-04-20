# ADR-0001: Quest 3 passthrough for MVP

**Status:** Accepted · 2026-04-19

## Decision
Build the Osiris HUD MVP for Meta Quest 3 using camera passthrough only.
External camera (e.g. ZED 2i) is a fast-follow after the MVP demo lands.

## Why
- **Procurement:** Quest 3 is available off-the-shelf today. Magic Leap 2 has
  longer lead time and gated dev programs.
- **Iteration speed:** Quest 3 has the most mature Unity + OpenXR + WebRTC
  toolchain. Same-day build-deploy cycle.
- **Cost:** ~$500 vs. $3.3k+ for ML2.
- **Demo credibility:** Passthrough is "good enough" to read overlays anchored
  to real-world targets indoors at MVP scale.

## Trade-offs accepted
- Passthrough latency on Quest 3 (~30-40ms) eats into the 150ms end-to-end
  budget. We accept this for MVP and revisit on dedicated AR hardware.
- Detection range is bounded by the Quest 3 cameras' resolution and FOV. The
  external-sensor follow-up is the answer.
- Aesthetic fidelity is constrained by passthrough color/contrast. Visual
  language compensates with high-contrast, no-fill overlays.

## Revisit when
- An ML2 dev kit becomes available, OR
- A field demo requires >5m reliable detection range, OR
- Apple Vision Pro Enterprise gets passthrough APIs we can use.
