# Dinov2api

English | [简体中文](README_zh.md)

OpenAI-compatible image embeddings gateway for NVIDIA NV-DINOv2.

- Exposes `/v1/models` and `/v1/embeddings` endpoints

- Accepts `data:image/*;base64,...` inputs

- Converts NV-DINOv2 `metadata[].embedding` into OpenAI `data[].embedding` schema

- Designed for drop-in use with OpenAI SDKs and OpenAI-compatible clients

## Docker deployment

### Option A: build from source

```bash
docker build -t dinov2api:local .
docker run --rm -p 3000:8080 dinov2api:local
```

### Option B: docker compose (recommended)

Create `docker-compose.yml`:

```yaml
services:
  dinov2api:
    build: .
    restart: unless-stopped
    environment:
      RUST_LOG: info
      # Optional, defaults to NVIDIA official endpoint in Dockerfile
      # NVAI_URL: https://ai.api.nvidia.com/v1/cv/nvidia/nv-dinov2
    ports:
      - "3000:8080"
```

Run:

```bash
docker compose up -d --build
```

### Option C: use repo `compose.yaml` (for existing Docker network)

This repository also includes `compose.yaml`, intended for attaching the service to an existing external network (e.g. your `newapi` stack).
You will likely need to adjust the external network name and/or image tag for your environment.

```bash
docker compose -f compose.yaml up -d
```

## Usage

### Endpoints

- `GET /v1/models`
- `GET /v1/models/{model}`
- `POST /v1/embeddings`

### Request example

`Authorization` is required and will be forwarded to NVIDIA upstream.

```bash
curl -sS http://127.0.0.1:3000/v1/models

curl -sS http://127.0.0.1:3000/v1/embeddings \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <YOUR_NVAPI_TOKEN>" \
  -d '{"input":"data:image/jpeg;base64,<BASE64>"}'
```

Notes:

- `input` must be a data URL in `data:image/*;base64,...` format
- The decoded image size must be <= 200KB
