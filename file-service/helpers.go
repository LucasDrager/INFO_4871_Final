/*
This file contains helper functions for managing user directories and sanitizing filenames
in the file service application. We ensure that user directories are created as needed and
that filenames conform to a safe pattern to prevent security issues. Like directory traversal attacks,
invalid characters in filenames, or injection attacks.
*/

// This file is part of package main
package main

// Import necessary packages
import (
	"errors"
	"os"
	"path/filepath"
	"regexp"
)

// Define a regular expression to match safe filenames.
var safeName = regexp.MustCompile(`^[a-zA-Z0-9._-]+$`)

// userDir returns the directory path for a given user ID, creating it if necessary.
func userDir(base, userID string) (string, error) {
	if userID == "" {
		return "", errors.New("no user id")
	}
	// User directory is a subdirectory of the base upload directory and named after the user ID.
	dir := filepath.Join(base, userID)
	// check if the directory exists, if not create it with appropriate permissions.
	if _, err := os.Stat(dir); err == nil {
		return dir, nil // directory exists
	} else {
		return dir, os.MkdirAll(dir, 0755)
	}
}

// sanitizeName checks if the provided filename is safe and returns it if valid.
func sanitizeName(name string) (string, error) {
	if !safeName.MatchString(name) {
		return "", errors.New("bad filename")
	}
	return name, nil
}
