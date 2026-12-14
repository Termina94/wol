FROM rust:1.90-bookworm AS builder
RUN rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli --version 0.2.130 --locked
WORKDIR /app
COPY . .
RUN mkdir -p /tmp/site/pkg \
    && cargo build --lib --target wasm32-unknown-unknown --release --no-default-features --features hydrate \
    && wasm-bindgen target/wasm32-unknown-unknown/release/wol.wasm --target web --out-dir /tmp/site/pkg \
    && cp /tmp/site/pkg/wol_bg.wasm /tmp/site/pkg/wol.wasm \
    && mkdir -p /tmp/site/style \
    && cp style/main.css /tmp/site/style/main.css \
    && cargo build --release --features ssr

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/wol /app/wol
COPY --from=builder /tmp/site /app/site
COPY data/pcs.json /data/pcs.json
RUN mkdir -p /data
VOLUME ["/data"]
EXPOSE 3000
ENV LEPTOS_SITE_ROOT=/app/site
ENV LEPTOS_OUTPUT_NAME=wol
ENV LEPTOS_SITE_ADDR=0.0.0.0:3000
CMD ["/app/wol"]
