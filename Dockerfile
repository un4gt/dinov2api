ARG RUST_VERSION=1.88
FROM rust:${RUST_VERSION}-slim-bookworm AS builder

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        pkg-config \
        libssl-dev \
        ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked


FROM debian:bookworm-slim AS runtime

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        libssl3 \
        libcap2-bin \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/dinov2api /usr/local/bin/dinov2api

RUN setcap 'cap_net_bind_service=+ep' /usr/local/bin/dinov2api \
    && useradd --system --uid 10001 --create-home app

USER app

ENV HOST=0.0.0.0 \
    PORT=8080 \
    NVAI_URL=https://ai.api.nvidia.com/v1/cv/nvidia/nv-dinov2 \
    RUST_LOG=info

EXPOSE 8080

CMD ["dinov2api"]
