# Once more using a multi-stage build for smaller image sizes since we only need the built files and not the full Node environment
# Build stage
FROM node:20-alpine AS build
WORKDIR /app

# Copy package files
COPY package.json package-lock.json* ./
# Install dependencies
RUN npm install

# Copy source and build
COPY . .
RUN npm run build

# Runtime: serve static files with nginx
FROM nginx:alpine

# Copy build output to nginx html dir
COPY --from=build /app/dist /usr/share/nginx/html

# Run nginx in the foreground
CMD ["nginx", "-g", "daemon off;"]

# We use niginx here to serve the built frontend files because it is a lightweight web server optimized for serving static content efficiently.
# This results in faster load times and better performance for the frontend application compared to using a Node.js server.
# Additionally, nginx can handle concurrent connections well, making it suitable for production environments where multiple users may access the frontend simultaneously.
# Nginx is also widely used and has a small footprint, which helps keep the overall Docker image size smaller while providing robust performance.
