/*
  This file is the login page component for the React application.
  It provides a form for users to enter their email and password to log in.
  It uses the useAuth hook from AuthContext to perform the login action.
  On successful login, it navigates the user to the home/dashboard page.
*/

// React imports
import React, { useState } from "react";
import { useNavigate, Link } from "react-router-dom";
import { useAuth } from "./AuthContext"; // Import useAuth hook

// LoginPage component
export default function LoginPage() {
  // Get login function from auth context
  const { login } = useAuth();
  // For navigation after login
  const navigate = useNavigate();

  // Form state
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState("");

  // Handle form submission
  const handleSubmit = async (e) => {
    // Prevent default form submission behavior
    e.preventDefault();
    // Clear previous error
    setError("");
    // Set submitting state
    setSubmitting(true);
    // Attempt login
    try {
      // Call login from context
      await login(email.trim(), password);
      navigate("/"); // go to dashboard / home
    } catch (err) {
      // On error, set error message
      setError(err.message || "Login failed");
    } finally {
      // Reset submitting state
      setSubmitting(false);
    }
  };

  // Render login form
  return (
    <>
      {/* Welcome message */}
      <div>
        <div className="container py-2">
          <div className="text-center" role="alert">
            <h4 className="display-2">Welcome to Sharely!</h4>
            <p className="lead">
              Secure file sharing made easy through the cloud.
            </p>
          </div>
        </div>
      </div>
      <div>
        <div className="container py-2">
          <div className="row justify-content-center">
            <div className="col-md-6 col-lg-4">
              <div className="card shadow-sm">
                <div className="card-body">
                  <h1 className="h4 mb-3 text-center">Sign in</h1>
                  {error && (
                    <div className="alert alert-danger" role="alert">
                      {error}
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
                        autoComplete="current-password"
                        required
                      />
                    </div>

                    <button
                      type="submit"
                      className="btn btn-primary w-100"
                      disabled={submitting}
                    >
                      {submitting ? "Signing in..." : "Sign in"}
                    </button>
                  </form>

                  <p className="mt-3 mb-0 text-center">
                    Need an account?{" "}
                    <Link to="/register">
                      Sign up
                    </Link>
                  </p>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
      {/* Small box to give log in instructions */}
      <div>
        <div className="container py-2">
          <div className="text-center" role="alert">
            <p className="mb-1">
               If you don't have an account, you can register for one using the "Sign up" link above.
            </p>
          </div>
        </div>
      </div>
    </>
  );
}
