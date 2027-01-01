FROM rust:1.100-bookworm AS build
WORKDIR /app
RUN rustup target add wasm32-unknown-unknown \
    && cargo install cargo-leptos --locked
COPY . .
RUN cargo leptos build --release

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /app/target/release/whole-risk /app/whole-risk
COPY --from=build /app/target/site /app/site
ENV LEPTOS_SITE_ROOT=/app/site
ENV LEPTOS_SITE_PKG_DIR=pkg
ENV LEPTOS_OUTPUT_NAME=whole-risk
EXPOSE 3000
CMD ["/app/whole-risk"]
