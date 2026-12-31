FROM --platform=$BUILDPLATFORM rust:slim@sha256:80ef3a39857119e38e07dec5b547e64e0834a0454a94786fd3b4addf82d18f97 AS build

ARG BUILDPLATFORM

WORKDIR /app

ENV CARGO_HOME=/var/cache/cargo

RUN --mount=type=cache,target=/var/cache/apt,sharing=locked \
    --mount=type=cache,target=/var/lib/apt,sharing=locked \
    dpkg --add-architecture arm64 && \
    dpkg --add-architecture amd64 && \
    apt-get update && \
    apt-get install -y --no-install-recommends \
        musl-dev:amd64 \
        musl-dev:arm64 \
        musl-tools:amd64 && \
    rm -rf /var/lib/apt/lists/* && \
    mkdir /out && \
    rustup target add aarch64-unknown-linux-musl x86_64-unknown-linux-musl

COPY Cargo.toml Cargo.lock ./
# cargo fetch complains of no source
RUN mkdir -p src && \
    echo "fn main() {}" > src/main.rs

RUN --mount=type=cache,target=/var/cache/cargo \
    cargo fetch

COPY . .
RUN --mount=type=cache,target=/var/cache/cargo \
    --mount=type=cache,target=/app/target/ \
    cargo build --release --target aarch64-unknown-linux-musl --target x86_64-unknown-linux-musl && \
    cp /app/target/x86_64-unknown-linux-musl/release/vic-fuel-price-exporter /out/amd64 && \
    cp /app/target/aarch64-unknown-linux-musl/release/vic-fuel-price-exporter /out/arm64

FROM scratch AS final

ARG TARGETARCH

USER 65534:65534

WORKDIR /app
COPY --chown=65534: --from=build /out/$TARGETARCH vic-fuel-price-exporter

EXPOSE 3000

ENTRYPOINT ["/app/vic-fuel-price-exporter"]

HEALTHCHECK CMD [ "/app/vic-fuel-price-exporter", "healthcheck" ]
