# Build natively on the builder, including when exporting a different CPU architecture.
FROM --platform=$BUILDPLATFORM rust:1.91.1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
ARG TARGETARCH
RUN set -eu; \
    case "$TARGETARCH" in \
      amd64) target=x86_64-unknown-linux-musl ;; \
      arm64) target=aarch64-unknown-linux-musl ;; \
      *) echo "Unsupported platform: $TARGETARCH" >&2; exit 1 ;; \
    esac; \
    rustup target add "$target"; \
    RUSTFLAGS="-C linker=rust-lld" cargo build --release --locked -p wakey-bridge --features mcp --target "$target"; \
    cp "target/$target/release/wakey-bridge" /wakey-bridge

FROM scratch
COPY --from=build /wakey-bridge /usr/local/bin/wakey-bridge
ENV WAKEY_DEVICES=/etc/wakey/devices.json \
    WAKEY_TOKEN_FILE=/etc/wakey/bridge.token
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/wakey-bridge"]
