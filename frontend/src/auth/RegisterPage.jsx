/*
  This file is the registration page component for the React application.
  It provides a form for users to create a new account by entering their email and password.
  It uses the registerUser function from the api/auth.js to interact with the backend authentication service.
  On successful registration, it can optionally log the user in automatically and navigate them to the home/dashboard page.
*/
// React imports
import React, { useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { registerUser, loginUser } from "../api/auth";
import { useAuth } from "./AuthContext"; // Import useAuth hook

// RegisterPage component
export default function RegisterPage() {
  // For navigation after registration
  const navigate = useNavigate();
  // Get login function from auth context
  const { login } = useAuth();

  // Form state
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [password2, setPassword2] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState("");
  const [successMsg, setSuccessMsg] = useState("");

  // Handle form submission
  const handleSubmit = async (e) => {
    // Prevent default form submission behavior
    e.preventDefault();
    // Clear previous messages
    setError("");
    // Clear success message
    setSuccessMsg("");

    // Basic client-side validation before sending to backend (Do password match?)
    if (password !== password2) {
      setError("Passwords do not match.");
      return;
    }

    // Check password length
    if (password.length < 8) {
      // backend will also enforce this, but nicer UX to catch early
      setError("Password must be at least 8 characters.");
      return;
    }

    // Set submitting state
    setSubmitting(true);
    // Attempt registration
    try {
      // Call registerUser from API
      await registerUser(email.trim(), password);
      // On success, show success message
      setSuccessMsg("Account created successfully. Logging you in...");

      // Auto-login
      // Get token from loginUser
      const token = await loginUser(email.trim(), password);
      // Store token in localStorage
      window.localStorage.setItem("auth_token", token);
      // Update auth context
      login(email.trim(), password);
      // Navigate to home/dashboard
      await new Promise(resolve => setTimeout(resolve, 1000)); // brief pause to show success message
      navigate("/");
    } catch (err) {
      setError(err.message || "Registration failed");
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="container py-5">
      <div className="row justify-content-center">
        <div className="col-md-6 col-lg-4">
          <div className="card shadow-sm">
            <div className="card-body">
              <h1 className="h4 mb-3 text-center">Create an account</h1>
              {error && (
                <div className="alert alert-danger" role="alert">
                  {error}
                </div>
              )}
              {successMsg && (
                <div className="alert alert-success" role="alert">
                  {successMsg}
                </div>
              )}

              <form onSubmit={handleSubmit}>
                <div className="mb-3">
                  <label className="form-label">Email</label>
                  <input
                    type="email"
                    className="form-control"
                    value={email}
                    onChange={(e) => setEmail(e.target.value)}
                    autoComplete="email"
                    required
                  />
                </div>

                <div className="mb-3">
                  <label className="form-label">Password</label>
                  <input
                    type="password"
                    className="form-control"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    autoComplete="new-password"
                    required
                  />
                  <div className="form-text">
                    Must be at least 8 characters (your backend enforces this).
                  </div>
                </div>

                <div className="mb-4">
                  <label className="form-label">Confirm password</label>
                  <input
                    type="password"
                    className="form-control"
                    value={password2}
                    onChange={(e) => setPassword2(e.target.value)}
                    autoComplete="new-password"
                    required
                  />
                </div>

                <button
                  type="submit"
                  className="btn btn-primary w-100"
                  disabled={submitting}
                >
                  {submitting ? "Creating account..." : "Sign up"}
                </button>
              </form>

              <p className="mt-3 mb-0 text-center">
                Already have an account?{" "}
                <Link to="/login">
                  Sign in
                </Link>
              </p>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
