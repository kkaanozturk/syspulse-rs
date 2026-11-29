FROM rust:1.83-slim AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN useradd -m -u 10001 syspulse
COPY --from=builder /app/target/release/syspulse /usr/local/bin/syspulse
USER syspulse
EXPOSE 9108
HEALTHCHECK --interval=30s --timeout=3s CMD ["/bin/sh", "-c", "exec 3<>/dev/tcp/127.0.0.1/9108"]
ENTRYPOINT ["/usr/local/bin/syspulse"]
CMD ["--serve", "0.0.0.0:9108"]
