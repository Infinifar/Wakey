FROM rust:1.91.1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
RUN cargo build --release --locked -p wakey-bridge --features mcp

FROM debian:bookworm-slim
COPY --from=build /src/target/release/wakey-bridge /usr/local/bin/
ENV WAKEY_DEVICES=/etc/wakey/devices.json \
    WAKEY_TOKEN_FILE=/etc/wakey/bridge.token
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/wakey-bridge"]
