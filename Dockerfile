# ---------- Tahap 1: build frontend Vue ----------
FROM node:20-alpine AS client-build
WORKDIR /app
COPY client/package.json client/package-lock.json ./client/
RUN npm --prefix client ci
COPY client ./client
RUN npm --prefix client run build

# ---------- Tahap 2: builder Rust ----------
FROM rust:1-slim-bookworm AS rust-build
WORKDIR /app
# ring/rustls butuh compiler C
RUN apt-get update && apt-get install -y --no-install-recommends build-essential pkg-config \
    && rm -rf /var/lib/apt/lists/*
COPY server-rust/Cargo.toml server-rust/Cargo.lock ./server-rust/
COPY server-rust/src ./server-rust/src
RUN cd server-rust && cargo build --release --bin our-little-world-server --bin olw-bootstrap

# ---------- Tahap 3: runtime ----------
FROM debian:bookworm-slim
ENV PORT=4000
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY --from=rust-build /app/server-rust/target/release/our-little-world-server ./our-little-world-server
COPY --from=rust-build /app/server-rust/target/release/olw-bootstrap ./olw-bootstrap
COPY --from=client-build /app/client/dist ./client/dist
EXPOSE 4000
CMD ["./our-little-world-server"]
