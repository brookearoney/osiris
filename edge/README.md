# Osiris Edge

DeepStream 7 pipeline that turns a camera feed into a `DetectionBatch` stream
on NATS.

## Hardware target
- Jetson Orin NX (16GB) for production
- x86 + RTX 4060+ for dev (CUDA 12, TensorRT 10)

## Pipeline
```
camera (RTSP / USB)
  → nvstreammux
  → nvinfer  (YOLOv8n, INT8 calibrated)
  → nvtracker (NvDCF, ByteTrack-equivalent)
  → probe → Protobuf encode → NATS publish (osiris.detections.<camera_id>)
```

Target: 30 FPS, end-to-end <50 ms on Orin NX.

## Files
- `pipeline.py` — DeepStream graph
- `models/` — TRT engines (gitignored, downloaded by `make models`)

## Run
```bash
export NATS_URL=nats://host.docker.internal:4222
python pipeline.py --source rtsp://... --camera-id cam-01
```
