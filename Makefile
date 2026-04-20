.PHONY: help proto proto-cs infra-up infra-down core-build core-run hud-mockup edge-deps

help:
	@echo "Osiris — make targets"
	@echo "  proto         generate Rust bindings (runs as part of cargo build)"
	@echo "  proto-cs      generate C# bindings into hud/Assets/Osiris/Pb"
	@echo "  infra-up      docker compose up: NATS, ClickHouse, Grafana"
	@echo "  infra-down    docker compose down"
	@echo "  core-build    cargo build --release for the Rust workspace"
	@echo "  core-run      run the Rust gateway (requires NATS running)"
	@echo "  edge-deps     pip install -r edge/requirements.txt"
	@echo "  hud-mockup    open the HUD HTML mockup in the default browser"

proto:
	cd core && cargo build

proto-cs:
	@mkdir -p hud/Assets/Osiris/Pb
	protoc --csharp_out=hud/Assets/Osiris/Pb -I proto proto/osiris.proto

infra-up:
	cd infra && docker compose up -d
	@echo "NATS: nats://localhost:4222 | ClickHouse: http://localhost:8123 | Grafana: http://localhost:3000"

infra-down:
	cd infra && docker compose down

core-build:
	cd core && cargo build --release

core-run:
	cd core && RUST_LOG=info cargo run -p osiris-gateway

edge-deps:
	pip install -r edge/requirements.txt

hud-mockup:
	@open hud/mockup/index.html 2>/dev/null || xdg-open hud/mockup/index.html

hud-scenarios:
	@open hud/mockup/scenarios.html 2>/dev/null || xdg-open hud/mockup/scenarios.html
