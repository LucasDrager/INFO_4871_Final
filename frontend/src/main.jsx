/*
  This File is the main entry point for the React application.
  It sets up the ReactDOM rendering, wraps the App component with
  BrowserRouter for routing and AuthProvider for authentication context.

  This is where the React component tree starts.
*/
// React imports
import React from "react";
import ReactDOM from "react-dom/client";
import { BrowserRouter } from "react-router-dom";
import "bootstrap/dist/css/bootstrap.min.css";

// Component imports
import App from "./App";
import { AuthProvider } from "./auth/AuthContext";

ReactDOM.createRoot(document.getElementById("root")).render(
  <React.StrictMode>
    <BrowserRouter>
      <AuthProvider>
        <App />
      </AuthProvider>
    </BrowserRouter>
  </React.StrictMode>
);
