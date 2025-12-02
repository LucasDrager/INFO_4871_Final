/*
This file contains middleware for CORS handling and JWT authentication
using JWKS in the file service application. The CORS middleware adds necessary
headers to support cross-origin requests, while the JWT authentication middleware
validates incoming requests using JSON Web Tokens signed with keys obtained from
a JWKS endpoint. More simply put the middleware talks to the auth service to verify
JWTs presented by clients.
*/

// This file is part of package main
package main

// Import necessary packages
import (
	"context"
	"log"
	"net/http"
	"os"
	"strings"
	"time"

	keyfunc "github.com/MicahParks/keyfunc"
	"github.com/golang-jwt/jwt/v4"
)

// Define a custom type for context keys to avoid collisions.
type ctxKey string

// userKey is the context key used to store user information in the request context.
const userKey ctxKey = "user"

// CORSMiddleware adds CORS headers and answers OPTIONS preflights.
// CORS is needed since the frontend runs on a different origin.
func CORSMiddleware(next http.Handler) http.Handler {
	// Allow override from env
	allowedOrigin := os.Getenv("CORS_ORIGIN")
	if allowedOrigin == "" { // if not set, default to localhost:5173 for local dev
		allowedOrigin = "http://localhost:5173"
	}

	// Return the middleware handler function.
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		w.Header().Set("Access-Control-Allow-Origin", allowedOrigin)                  // set allowed origin
		w.Header().Set("Vary", "Origin")                                              // vary by origin (Used for caching proxies)
		w.Header().Set("Access-Control-Allow-Credentials", "true")                    // allow cookies
		w.Header().Set("Access-Control-Allow-Headers", "Authorization, Content-Type") // set allowed headers
		w.Header().Set("Access-Control-Allow-Methods", "GET, POST, OPTIONS")          // set allowed methods

		// If this is a preflight OPTIONS request, respond with 204 No Content.
		if r.Method == http.MethodOptions {
			w.WriteHeader(http.StatusNoContent)
			return
		}

		// For other requests, call the next handler in the chain
		next.ServeHTTP(w, r)
	})
}

// JWTAuthMiddleware validates Authorization headers using JWKS.
func JWTAuthMiddleware() func(http.Handler) http.Handler {
	// Get the JWKS URL from environment variable. (This is the auth service endpoint)
	jwksURL := os.Getenv("JWKS_URL")
	if jwksURL == "" {
		log.Fatal("JWKS_URL must be set")
	}

	// Create the JWKS from the resource at the given URL.
	jwks, err := keyfunc.Get(jwksURL, keyfunc.Options{
		RefreshErrorHandler: func(err error) { log.Printf("JWKS refresh error: %v", err) },
		RefreshInterval:     10 * time.Minute, // refresh JWKS every 10 minutes
		RefreshTimeout:      10 * time.Second, // timeout for refresh requests
		RefreshUnknownKID:   true,             // refresh JWKS if KID not found
	})
	// If there was an error creating the JWKS, log and exit.
	if err != nil {
		log.Fatalf("Failed to init JWKS: %v", err)
	}

	// Return the middleware function.
	return func(next http.Handler) http.Handler {
		// Return the handler function.
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			// Allow health endpoints through even if middleware is attached higher up
			if r.URL.Path == "/healthz" || r.URL.Path == "/readyz" {
				next.ServeHTTP(w, r)
				return
			}

			// Let OPTIONS pass; CORSMiddleware already answered preflight.
			if r.Method == http.MethodOptions {
				next.ServeHTTP(w, r)
				return
			}

			// Get the Authorization header.
			auth := r.Header.Get("Authorization")
			// If the Authorization header is missing or not a Bearer token, return unauthorized.
			if !strings.HasPrefix(auth, "Bearer ") {
				http.Error(w, "Missing bearer token", http.StatusUnauthorized)
				return
			}
			// Parse and validate the JWT using the JWKS.
			raw := strings.TrimPrefix(auth, "Bearer ")

			// Parse the token with the JWKS keyfunc and validate its signature and claims.
			token, err := jwt.Parse(raw, jwks.Keyfunc, jwt.WithValidMethods([]string{"RS256"}))
			if err != nil || !token.Valid {
				http.Error(w, "Invalid token", http.StatusUnauthorized)
				return
			}

			// Extract claims and store them in the request context.
			claims, ok := token.Claims.(jwt.MapClaims)
			if !ok {
				http.Error(w, "Bad claims", http.StatusUnauthorized)
				return
			}
			// Store the claims in the request context for use in handlers.
			ctx := context.WithValue(r.Context(), userKey, claims)
			// Call the next handler with the updated context.
			next.ServeHTTP(w, r.WithContext(ctx))
		})
	}
}
