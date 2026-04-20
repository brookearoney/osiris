"""
Osiris edge pipeline — skeleton.

Wraps a DeepStream graph and publishes Detection batches to NATS.
This is a stub; real GStreamer wiring comes once the proto bindings are
generated and a Jetson is in hand.
"""
from __future__ import annotations

import argparse
import asyncio
import logging
import time

import nats  # nats-py

# Generated bindings — produced by `make proto`.
# from osiris_pb import osiris_pb2 as pb

log = logging.getLogger("osiris.edge")


async def run(source: str, camera_id: str, nats_url: str) -> None:
    nc = await nats.connect(nats_url)
    log.info("connected to %s", nats_url)

    # TODO: build DeepStream pipeline:
    #   nvurisrcbin -> nvstreammux -> nvinfer (yolov8n) -> nvtracker -> appsink
    # Attach a probe on the tracker src pad that:
    #   1. iterates NvDsObjectMeta
    #   2. builds pb.DetectionBatch
    #   3. await nc.publish(f"osiris.detections.{camera_id}", batch.SerializeToString())

    log.info("pipeline placeholder running against %s as %s", source, camera_id)

    # Heartbeat for the scaffold so the process exits cleanly under Ctrl-C.
    while True:
        await asyncio.sleep(1)
        log.debug("tick %d", int(time.time()))


def main() -> None:
    logging.basicConfig(level=logging.INFO, format="%(asctime)s %(name)s %(levelname)s %(message)s")
    p = argparse.ArgumentParser()
    p.add_argument("--source", required=True, help="RTSP URL or v4l2 device")
    p.add_argument("--camera-id", required=True)
    p.add_argument("--nats-url", default="nats://127.0.0.1:4222")
    args = p.parse_args()

    asyncio.run(run(args.source, args.camera_id, args.nats_url))


if __name__ == "__main__":
    main()
