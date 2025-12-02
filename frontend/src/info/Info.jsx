// This file is the Info page component for the React application. It give some basic information about the app.

import React from "react";

// InfoPage component
export default function InfoPage() {
    return (
        <div className="container py-5">
            <h1 className="mb-4">Project information</h1>
            <p>
                Sharely allows users to securely upload and share files with others. This page provides basic information about how to use the app and its features.
            </p>
        </div>
    );
}