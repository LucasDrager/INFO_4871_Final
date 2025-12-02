/*
  This file defines the Navbar component for the React application.
  It displays navigation links and authentication actions (login, logout, signup)
  based on the user's authentication state.
*/
// React imports
import React from "react";
import { Link } from "react-router-dom";
import { useAuth } from "../auth/AuthContext";

// Navbar component
export default function Navbar() {
  // Get authentication state and logout function from context
  const { isAuthenticated, logout } = useAuth();

  // Render navbar
  return (
    <nav className="navbar navbar-expand navbar-dark bg-dark">
      <div className="container-fluid">
        <Link className="navbar-brand" to="/">
          Sharely
        </Link>
        {/* about and info links, dissapear when logged in*/}
        {isAuthenticated ? null : (
          <div className="navbar-nav">
            <Link className="nav-link" to="/about">About</Link>
            <Link className="nav-link" to="/info">Info</Link>
          </div>
        )}
        <div className="d-flex ms-auto">
          {isAuthenticated ? (
            <button
              className="btn btn-outline-light btn-sm"
              onClick={logout}
            >
              Logout
            </button>
          ) : (
            <>
              <Link className="btn btn-outline-light btn-sm me-2" to="/login">
                Login
              </Link>
              <Link className="btn btn-primary btn-sm" to="/register">
                Sign up
              </Link>
            </>
          )}
        </div>
      </div>
    </nav>
  );
}
