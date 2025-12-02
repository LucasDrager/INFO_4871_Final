/*
	This is the main entry point for the file service application. It sets up the HTTP server,
	configures routes and middleware, and starts listening for incoming requests. The service
	allows authenticated users to upload, download, and list their files using JWT authentication provided by JWKS through
	the rust backend and auth service. It also includes health check endpoints for liveness and readiness probes used in container orchestration.
*/

// This file is part of package main
package main

// Import necessary packages
import (
	"context"
	"log"
	"net/http"
	"os"
	"os/signal"
	"time"

	"github.com/gorilla/mux"
	"github.com/joho/godotenv"
)

// getenv retrieves the value of the environment variable named by the key
// If the variable is not present, it returns the default value provided
func getenv(k, d string) string {
	if v := os.Getenv(k); v != "" {
		return v
	}
	return d
}

// main is the entry point of the file service application.
func main() {
	// --- Healthcheck command support for docker-compose ---
	if len(os.Args) > 1 && os.Args[1] == "healthcheck" {
		port := getenv("PORT", "8080")
		resp, err := http.Get("http://127.0.0.1:" + port + "/healthz")
		if err != nil || resp.StatusCode != http.StatusOK {
			os.Exit(1)
		}
		os.Exit(0)
	}
	// if the first argument is "healthcheck", perform a health check by sending a GET request to /healthz
	// and exit with status 0 if successful, or status 1 if not.
	// If the check passes, the service is considered healthy. The below code will then run the main server.

	_ = godotenv.Load() // load .env if present, ignore errors

	// Configuration from environment variables
	jwtSecret := os.Getenv("JWT_SECRET") // optional if using JWKS only
	uploadDir := getenv("UPLOAD_DIR", "/uploads")
	port := getenv("PORT", "8080")

	// Ensure the upload directory exists
	if err := os.MkdirAll(uploadDir, 0755); err != nil {
		log.Fatalf("Could not create upload directory: %v", err)
	}

	// Set up the HTTP router and routes.
	r := mux.NewRouter() // main router, using gorilla/mux which is more powerful than net/http alone and supports path params

	// Liveness/readiness: no auth
	// Health check endpoint
	r.HandleFunc("/healthz", func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusOK)
		w.Write([]byte(`{"status":"ok"}`))
	}).Methods("GET")

	// Readiness probe endpoint
	r.HandleFunc("/readyz", func(w http.ResponseWriter, r *http.Request) {
		w.Write([]byte("ready"))
	}).Methods("GET")

	// Auth-protected subrouter
	api := r.PathPrefix("/api").Subrouter()
	// Apply JWT authentication middleware to the /api routes
	api.Use(JWTAuthMiddleware())
	// Define API routes for file upload, download, and listing
	api.HandleFunc("/upload", UploadHandler(uploadDir)).Methods("POST")
	// Download route with filename as a path parameter
	api.HandleFunc("/download/{filename}", DownloadHandler(uploadDir)).Methods("GET")
	// List files route
	api.HandleFunc("/list", ListFilesHandler(uploadDir)).Methods("GET")

	// Create the HTTP server
	srv := &http.Server{
		Addr:              ":" + port,
		Handler:           CORSMiddleware(r),
		ReadHeaderTimeout: 10 * time.Second,
	}

	// graceful shutdown, listen for interrupt signal to gracefully shutdown the server
	go func() {
		log.Printf("file-service listening on :%s (upload dir: %s)", port, uploadDir)
		if err := srv.ListenAndServe(); err != nil && err != http.ErrServerClosed {
			log.Fatalf("ListenAndServe: %v", err)
		}
	}() // we want a graceful shutdown so file uploads/downloads are not interrupted and corrupted.

	// stop is a channel to listen for interrupt signals
	stop := make(chan os.Signal, 1)
	// Notify the stop channel on interrupt signals
	signal.Notify(stop, os.Interrupt)
	// Block until we receive an interrupt signal
	<-stop

	// Shutdown the server gracefully with a timeout of 10 seconds.
	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	// Attempt to gracefully shutdown the server
	_ = srv.Shutdown(ctx)
	log.Println("server stopped")
	_ = jwtSecret // to avoid unused variable warning if JWT_SECRET is not used
}
