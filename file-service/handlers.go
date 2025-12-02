/*
This file is how the HTTP handlers are implemented for file upload, download, and listing.
It uses JWT authentication to ensure that only authorized users can access their files.
Each user has a separate directory under the main upload directory. Which is stored in the docker volume.
*/

// This tells Go that this file is part of the main package.
package main

// Import necessary packages for file handling, HTTP requests, and JWT processing.
import (
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"os"
	"path/filepath"

	"github.com/golang-jwt/jwt/v4"
	"github.com/gorilla/mux"
)

// Define a maximum upload size of 50 MiB. Since this is a demo, this should be sufficient.
const maxUploadBytes = 50 << 20 // 50 MiB, adjust as needed

// Helper function to extract user ID from the request context.
func getUserID(r *http.Request) (string, bool) {
	// Extract JWT claims from context and get the "sub" (subject) claim as user ID.
	claims, ok := r.Context().Value(userKey).(jwt.MapClaims)
	// If claims are not present or invalid, return false.
	if !ok {
		return "", false
	}
	// Get the "sub" claim which represents the user ID.
	sub, _ := claims["sub"].(string)
	// Return the user ID and true indicating success.
	return sub, sub != ""
}

// UploadHandler handles file uploads for authenticated users.
func UploadHandler(uploadBase string) http.HandlerFunc {
	// Return an HTTP handler function.
	return func(w http.ResponseWriter, r *http.Request) {
		// Extract user ID from the request context.
		userID, ok := getUserID(r)
		// If user ID is not found, return unauthorized error.
		if !ok {
			// Return an unauthorized error response.
			http.Error(w, "unauthorized", http.StatusUnauthorized)
			return
		}

		// Get or create the user's directory.
		dir, err := userDir(uploadBase, userID)
		// If there is an error creating the directory, return an internal server error.
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}

		// Limit the size of the request body to prevent large uploads.
		r.Body = http.MaxBytesReader(w, r.Body, maxUploadBytes) //MaxBytesReader looks at the Content-Length header to enforce the limit.
		if err := r.ParseMultipartForm(maxUploadBytes); err != nil {
			http.Error(w, "file too large", http.StatusRequestEntityTooLarge)
			return
		}

		// Retrieve the uploaded file from the form data.
		file, header, err := r.FormFile("file")
		if err != nil {
			http.Error(w, "missing file", http.StatusBadRequest)
			return
		}
		// Ensure the file is closed after processing.
		defer file.Close()

		// Sanitize the filename to prevent directory traversal attacks.
		name, err := sanitizeName(header.Filename) // sanitizeName checks the filename against a regex to ensure it only contains safe characters.
		if err != nil {
			http.Error(w, "bad filename", http.StatusBadRequest)
			return
		}

		// Create the destination file in the user's directory.
		dst := filepath.Join(dir, name)
		// Create or overwrite the destination file.
		out, err := os.Create(dst)
		// If there is an error creating the file, return an internal server error.
		if err != nil {
			http.Error(w, "create failed", http.StatusInternalServerError)
			return
		}
		defer out.Close()

		// Copy the uploaded file's content to the destination file.
		if _, err := io.Copy(out, file); err != nil {
			http.Error(w, "write failed", http.StatusInternalServerError)
			return
		}
		// Respond with success message.
		w.WriteHeader(http.StatusCreated)
		fmt.Fprintf(w, "OK %s\n", name)
	}
}

// DownloadHandler serves files for authenticated users.
func DownloadHandler(uploadBase string) http.HandlerFunc {
	// Return an HTTP handler function.
	return func(w http.ResponseWriter, r *http.Request) {
		// Extract user ID from the request context.
		userID, ok := getUserID(r)
		// If user ID is not found, return unauthorized error.
		if !ok {
			http.Error(w, "unauthorized", http.StatusUnauthorized)
			return
		}

		// Get the user's directory.
		dir, err := userDir(uploadBase, userID)
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}

		// Sanitize the filename from the URL parameters.
		name, err := sanitizeName(mux.Vars(r)["filename"])
		if err != nil {
			http.Error(w, "bad filename", http.StatusBadRequest)
			return
		}

		// Construct the full file path. Then check if the file exists.
		path := filepath.Join(dir, name)
		if _, err := os.Stat(path); err != nil {
			http.Error(w, "not found", http.StatusNotFound)
			return
		}
		// Serve the file to the client.
		http.ServeFile(w, r, path)
	}
}

// ListFilesHandler lists files for authenticated users.
func ListFilesHandler(uploadBase string) http.HandlerFunc {
	// Return an HTTP handler function.
	return func(w http.ResponseWriter, r *http.Request) {
		// Extract user ID from the request context.
		userID, ok := getUserID(r)
		if !ok {
			http.Error(w, "unauthorized", http.StatusUnauthorized)
			return
		}

		// Get the user's directory.
		dir, err := userDir(uploadBase, userID)
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}

		// Read the directory entries.
		entries, err := os.ReadDir(dir)
		if err != nil {
			http.Error(w, "read dir failed", http.StatusInternalServerError)
			return
		}

		// Collect filenames to return as JSON.
		var names []string
		for _, e := range entries {
			if !e.IsDir() { // only include files in the listing, exclude subdirectories
				names = append(names, e.Name())
			}
		}
		// Respond with the list of filenames in JSON format.
		w.Header().Set("Content-Type", "application/json")
		// Encode the list of filenames as JSON and write to the response.
		_ = json.NewEncoder(w).Encode(names)
	}
}
