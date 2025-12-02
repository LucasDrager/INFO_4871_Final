# To run go as a service, we use a multi-stage build to keep the final image small.
# The first stage builds the binary, and the second stage runs it in a minimal distroless image.
# This logic is similar to the one used in the auth-service Dockerfile.
# The reason for using distroless is that Go binaries are statically compiled and do not require additional system libraries to run.
# We don't need a full OS to run a Go binary so doing it this way is a best practice. It also improves security by reducing the attack surface.

# build stage
FROM golang:latest AS build
# Set the working directory inside the container
WORKDIR /app
# Pre-cache dependencies
COPY go.mod go.sum ./
# Download dependencies
RUN go mod download
# Now copy the source code
COPY . .
# Build the Go application with optimizations for a smaller binary
RUN CGO_ENABLED=0 GOOS=linux go build -ldflags="-s -w" -o /file-service .

# run stage
FROM gcr.io/distroless/base-debian12
# Set the working directory inside the container
WORKDIR /app
# Copy the binary from the build stage
COPY --from=build /file-service /usr/local/bin/file-service
# Run the application
ENTRYPOINT ["/usr/local/bin/file-service"]
