# Dinov2api

[English](README.md) | 简体中文

面向 OpenAI 生态的 NV-DINOv2 图像向量化网关

- 面向 OpenAI 生态的 NV-DINOv2 图像向量化网关。

- 提供 `/v1/models`、`/v1/embeddings` 兼容接口

- 支持 `data:image/*;base64,...` 方式上传图片

- 将 NV 返回的 `metadata[].embedding` 转换为 OpenAI `data[].embedding`

## Docker 部署

### 方式 A：源码构建

```bash
docker build -t dinov2api:local .
docker run --rm -p 3000:8080 dinov2api:local
```

### 方式 B：docker compose（推荐）

新建 `docker-compose.yml`：

```yaml
services:
  dinov2api:
    build: .
    restart: unless-stopped
    environment:
      RUST_LOG: info
      # 可选：不填则使用 Dockerfile 内置默认值（NVIDIA 官方 endpoint）
      # NVAI_URL: https://ai.api.nvidia.com/v1/cv/nvidia/nv-dinov2
    ports:
      - "3000:8080"
```

启动：

```bash
docker compose up -d --build
```

### 方式 C：使用仓库自带 `compose.yaml`（接入现有 Docker 网络）

仓库自带 `compose.yaml`，主要用于把服务挂到一个已有的 external network（例如你的 `newapi` 编排网络）里。
你大概率需要按自己的环境调整 external network 名称以及镜像 tag。

```bash
docker compose -f compose.yaml up -d
```

## 使用方法

### 接口

- `GET /v1/models`
- `GET /v1/models/{model}`
- `POST /v1/embeddings`

### 请求示例

需要在请求里携带 `Authorization`，服务会将该 header 转发给 NVIDIA 上游。

```bash
curl -sS http://127.0.0.1:3000/v1/models

curl -sS http://127.0.0.1:3000/v1/embeddings \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer <你的_nvapi_token>" \
  -d '{"input":"data:image/jpeg;base64,<BASE64>"}'
```

注意：

- `input` 必须是 `data:image/*;base64,...` 格式的 data URL
- 图片解码后的大小需 <= 200KB
