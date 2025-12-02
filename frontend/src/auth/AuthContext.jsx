/*
  This file is responsible for managing authentication state across the React application.
  It provides context and hooks to log in, log out, and maintain the auth token.
  It uses the api/auth.js functions to interact with the backend authentication service.
  This is how the frontend keeps track of whether a user is logged in and what their auth token is.
*/

// React imports
import React, { createContext, useContext, useEffect, useState } from "react";
// API functions
import { loginUser, verifyToken } from "../api/auth";

// Create AuthContext
const AuthContext = createContext(null);

// Key for storing token in localStorage
const STORAGE_KEY = "auth_token";

// AuthProvider component to wrap the app and provide auth state, tells web app if user is logged in or not and what routes they can access
export function AuthProvider({ children }) {
  // State to hold auth token
  const [token, setToken] = useState(null);
  // State to track if we're initializing (checking localStorage / verifying token)
  const [initializing, setInitializing] = useState(true);

  // On mount, check localStorage for existing token
  useEffect(() => {
    const stored = window.localStorage.getItem(STORAGE_KEY);
    // No token found, we're done initializing
    if (!stored) {
      setInitializing(false);
      return;
    }

    // Berify token with /auth/me
    verifyToken(stored)
      // If valid, set token in state
      .then((ok) => {
        if (ok) {
          setToken(stored);
        } else {
          window.localStorage.removeItem(STORAGE_KEY);
        }
      })
      // If error (network, etc.), remove token from storage
      .catch(() => {
        window.localStorage.removeItem(STORAGE_KEY);
      })
      .finally(() => setInitializing(false));
  }, []);

  // Login function
  const login = async (email, password) => {
    // Call loginUser to get JWT
    const jwt = await loginUser(email, password);
    // Store token in state and localStorage
    setToken(jwt);
    // Save token to localStorage for persistence
    window.localStorage.setItem(STORAGE_KEY, jwt);
  };

  // Logout function
  const logout = () => {
    // Clear token from state and localStorage
    setToken(null);
    // Remove token from localStorage
    window.localStorage.removeItem(STORAGE_KEY);
  };

  // Authenticated fetch function that adds Authorization header
  // This lets the front end make requests to protected backend routes by including the JWT in the request headers.
  // Our backend is expecting this header to verify the user's identity and permissions and allow access to protected resources.
  const authFetch = (url, options = {}) => {
    // Ensure we have a token
    if (!token) {
      throw new Error("Not authenticated");
    }
    // Add Authorization header
    const headers = new Headers(options.headers || {});
    // Set Bearer token
    headers.set("Authorization", `Bearer ${token}`);
    // Proceed with fetch
    return fetch(url, { ...options, headers });
  };

  // Value provided by context
  const value = {
    token,
    isAuthenticated: !!token, // Boolean indicating if user is logged in
    initializing,
    login,
    logout,
    authFetch,
  };

  // Provide context to children
  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>;
}

// Custom hook to use auth context
export function useAuth() {
  // Get context value
  const ctx = useContext(AuthContext);
  // Ensure we're within AuthProvider
  if (!ctx) {
    // If not, throw an error to inform the developer
    throw new Error("useAuth must be used within AuthProvider");
  }
  // Return the context value
  return ctx;
}
