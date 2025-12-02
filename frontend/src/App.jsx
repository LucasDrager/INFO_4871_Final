/*
  This is the main application component that sets up routing and navigation.
  It uses React Router to define routes for the login, registration, and files dashboard pages.
  It also includes a private route component to protect routes that require authentication.
*/
// React imports
import React from "react";
import { Routes, Route, Navigate } from "react-router-dom";
import { useAuth } from "./auth/AuthContext";

// Component imports
import Navbar from "./components/Navbar";
import LoginPage from "./auth/LoginPage";
import RegisterPage from "./auth/RegisterPage";
import FilesDashboard from "./files/FilesDashboard";
import AboutPage from "./info/About";
import InfoPage from "./info/Info";

// PrivateRoute component to protect routes that require authentication
function PrivateRoute({ children }) {
  // Get authentication state from context
  const { isAuthenticated, initializing } = useAuth();

  // If still initializing, show loading spinner
  if (initializing) {
    return (
      <div className="container py-5 text-center">
        <div className="spinner-border" role="status" />
      </div>
    );
  }

  // If not authenticated, redirect to login
  if (!isAuthenticated) {
    return <Navigate to="/login" replace />;
  }

  // If authenticated, render the protected children components
  return children;
}

// Main App component
export default function App() {
  return (
    <>
      <Navbar />
      <Routes>
        <Route
          path="/"
          element={
            <PrivateRoute>
              <FilesDashboard />
            </PrivateRoute>
          }
        />
        <Route path="/login" element={<LoginPage />} />
        <Route path="/register" element={<RegisterPage />} />
        <Route path="/about" element={<AboutPage />} />
        <Route path="/info" element={<InfoPage />} />
        {/* catch-all */}
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </>
  );
}
