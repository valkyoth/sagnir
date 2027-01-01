ARG RUST_VERSION=1.101.0
ARG SAGNIR_RUST_VERSION=1.101.0
FROM docker.io/library/rust:1.101.0-bookworm@sha256:2c873f08f668851095c2df73442a1a3097ba696d5a3ad46b05b52b69cf6b2e19 AS build
ARG SAGNIR_RUST_VERSION

RUN rustup toolchain install "${SAGNIR_RUST_VERSION}" --profile minimal \
        --component clippy --component rustfmt \
    && rustup default "${SAGNIR_RUST_VERSION}" \
    && rustc +"${SAGNIR_RUST_VERSION}" --version \
        | grep -F "rustc ${SAGNIR_RUST_VERSION} "

WORKDIR /src/sagnir
COPY Cargo.toml Cargo.lock README.md rust-toolchain.toml ./
COPY .cargo/config.toml .cargo/config.toml
COPY crates/ crates/
COPY tools/ tools/
RUN cargo build --locked --release -p sagnir-cli --bin saga

FROM docker.io/library/debian:stable-slim@sha256:09afc6087a444deec19abd798c3329eb75ced50e45e37455e4fe638ef4bc84db
LABEL org.opencontainers.image.title="Sagnir"
LABEL org.opencontainers.image.licenses="EUPL-1.2"

RUN groupadd --gid 10001 sagnir \
    && useradd --uid 10001 --gid 10001 --create-home --no-log-init --shell /usr/sbin/nologin sagnir
COPY --from=build /src/sagnir/target/release/saga /usr/local/bin/saga
USER 10001:10001
WORKDIR /home/sagnir
ENTRYPOINT ["saga"]
