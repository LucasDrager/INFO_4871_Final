/*
  This file contains functions to interact with the authentication backend API through the frontend.
  It includes user registration, login, and token verification. These functions use the Fetch API
  to make HTTP requests to the backend endpoints to verify user credentials and manage authentication tokens.
*/

// Base URL for the authentication backend API (VITE_AUTH_BASE_URL is set in the .env file and points to rust auth service)
const AUTH_BASE_URL = import.meta?.env?.VITE_AUTH_BASE_URL || "http://localhost:8080"; // Default to localhost if not set

// Helper function to handle fetch responses. We need to handle cases where there is no JSON body.
// This is because we've designed our own backend API that has non-standard responses in some cases (e.g., 201 CREATED with no body).
async function handleResponse(res) {
  // Read response as text first
  const text = await res.text();
  // If not ok, throw error with message from backend
  if (!res.ok) {
    // Build error message
    const msg = text || `Request failed with status ${res.status}`;
    throw new Error(msg);
  }
  // Try to parse JSON, otherwise return text/void
  try {
    return text ? JSON.parse(text) : null;
  } catch {
    return text || null;
  }
}

// Register a new user
export async function registerUser(email, password) {
  // Send POST request to /auth/register
  const res = await fetch(`${AUTH_BASE_URL}/auth/register`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    // Send email and password in body
    body: JSON.stringify({ email, password }),
  });

  // On success, backend just returns 201 CREATED, no JSON.
  await handleResponse(res);
  return true;
}

// Login user and return auth token
export async function loginUser(email, password) {
  // Send POST request to /auth/login
  const res = await fetch(`${AUTH_BASE_URL}/auth/login`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    // Send email and password in body
    body: JSON.stringify({ email, password }),
  });

  // Handle response and extract token
  const data = await handleResponse(res);
  // Expected shape: { token: string }
  if (!data?.token) {
    throw new Error("Login succeeded but no token returned.");
  }
  // Return the token
  return data.token;
}

// Verify auth token
export async function verifyToken(token) {
  // Send GET request to /auth/me with Authorization header
  const res = await fetch(`${AUTH_BASE_URL}/auth/me`, {
    method: "GET",
    headers: {
      Authorization: `Bearer ${token}`,
    },
  });

  // If response is ok, token is valid
  return res.ok; // 200 = valid, anything else = invalid
}
