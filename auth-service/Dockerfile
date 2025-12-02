# For Rust-based auth service we have to use a multi-stage build to compile the Rust code and then copy the binary to a smaller image.
# This is a common pattern for Rust applications in Docker. It's also a secure way to build and run Rust applications in production.
# The first stage (builder) uses the official Rust image to compile the application.
# The second stage (runtime) uses a smaller Debian image to run the compiled binary.
# The reason for using Debian instead of a distroless image is that Rust applications often require certain system libraries to run, which are not included in distroless images.
# https://hub.docker.com/_/rust
# https://dev.to/rogertorres/first-steps-with-docker-rust-30oi

# ===== builder =====
# We use the latest Rust image to build our application. This image includes all the necessary tools to compile Rust code.
FROM rust:latest AS builder
# Set the working directory inside the container
WORKDIR /app

# Pre-cache deps
COPY Cargo.toml ./
# Create a dummy src to build deps
RUN mkdir src && echo "fn main(){}" > src/main.rs
# Build to cache dependencies
RUN cargo build --release && rm -rf target/release/deps/* && rm -rf src
# Now copy real source and build
COPY . .
RUN cargo build --release

# ===== runtime =====
FROM debian:bookworm-slim AS runtime
# install needed runtime libs for Rust
RUN apt-get update && apt-get install -y curl && rm -rf /var/lib/apt/lists/*
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app

# Copy the binary from the builder. Adjust the name to your bin (package) name.
COPY --from=builder /app/target/release/auth-service /usr/local/bin/auth-service

# Set environment variables for the application
ENV RUST_LOG=info
# Run the application
CMD ["auth-service"]
