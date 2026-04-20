# Osiris

Real-time AI decision layer for video and HUD-based monitoring systems.

> Cuts through raw data. Surfaces interpreted reality. Guides action.

## MVP target

| Layer | Stack | Status |
|---|---|---|
| Edge perception | Jetson Orin · DeepStream 7 · YOLOv8 · ByteTrack | scaffolded |
| Decision core | Rust · Tokio · NATS · Claude Sonnet 4.6 | scaffolded |
| HUD client | Quest 3 passthrough · Unity 6 · MRTK3 · WebRTC | scaffolded |
| Telemetry | ClickHouse · Grafana | scaffolded |

External camera (ZED 2i or similar) is a fast-follow after MVP.

## Repo layout

```
osiris/
  proto/      # Protobuf contracts — single source of truth for events
  core/       # Rust workspace: gateway, rules engine, LLM escalation
  edge/       # DeepStream pipeline (Python glue around CUDA + TensorRT)
  hud/        # Unity 6 project + HTML mockup that drives the design spec
  infra/      # docker-compose for NATS, ClickHouse, Grafana
  docs/       # Decision records, latency budgets, threat model
```

## First runs

```bash
make proto       # generate Rust + C# bindings from proto/
make infra-up    # start NATS + ClickHouse + Grafana
make core-run    # run the Rust gateway against a synthetic event stream
make hud-mockup  # open the HTML HUD mockup in your browser
```

## Latency budget

End-to-end target: **< 150 ms p95** from photon → HUD overlay update.

| Stage | Budget |
|---|---|
| Camera capture → detection | 50 ms |
| Detection → decision | 30 ms |
| Decision → WebRTC delivery | 30 ms |
| HUD render | 40 ms |

LLM escalation runs **out of band** with a 300 ms cap; rule-only verdict ships first.

## States & color language

| State | Color | Meaning |
|---|---|---|
| `nominal` | `#C3FFB7` (visor green) | Tracked, low risk |
| `monitor` | `#7DFFA0` | Watch — no action yet |
| `track` | `#FFB547` (amber) | Active interest, follow movement |
| `investigate` | `#FF7A47` (deep amber) | Operator should look |
| `alert` | `#FF3D3D` (red) | Immediate attention |

No gradients. No drop shadows except the visor edge glow. SDF type only.
