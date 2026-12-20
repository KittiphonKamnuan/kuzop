# syntax=docker/dockerfile:1
# Build: docker build -t kuzop-api backend/

FROM rust:1.100-slim-trixie AS build
WORKDIR /src
# Cache dependencies separately from application code.
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && echo '' > src/lib.rs \
    && cargo build --release --locked \
    && rm -rf src target/release/deps/kuzop_api* target/release/deps/libkuzop_api* \
       target/release/.fingerprint/kuzop-api-* target/release/kuzop-api*
COPY migrations ./migrations
COPY src ./src
# touch: COPY keeps host mtimes, which can be older than the dummy build.
RUN touch src/main.rs src/lib.rs && cargo build --release --locked \
    && cp target/release/kuzop-api /kuzop-api && /kuzop-api --version

# Distroless: glibc + CA certificates, no shell, runs as uid 65532.
FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /kuzop-api /usr/local/bin/kuzop-api
USER nonroot:nonroot
ENV BIND_ADDR=0.0.0.0:8080 \
    HEALTHCHECK_ADDR=127.0.0.1:8080
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ["/usr/local/bin/kuzop-api", "healthcheck"]
ENTRYPOINT ["/usr/local/bin/kuzop-api"]
CMD ["serve"]
