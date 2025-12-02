/*
  This file defines the FilesDashboard component for the React application.
  It allows authenticated users to upload and download files.
  It uses the useAuth hook from AuthContext to make authenticated API requests.
  The component displays a list of the user's files and provides upload functionality.
*/

// React imports
import React, { useEffect, useState } from "react";
import { useAuth } from "../auth/AuthContext";

// Base URL for file API from environment variable or default (Should point to rust auth server)
const FILE_API_BASE =
  import.meta.env.VITE_FILE_API_BASE || "http://localhost:8080/files";

// FilesDashboard component
export default function FilesDashboard() {
  // Get authFetch function from auth context
  const { authFetch } = useAuth();

  // State variables
  const [files, setFiles] = useState([]);
  const [loadingList, setLoadingList] = useState(true);
  const [listError, setListError] = useState("");

  // Upload state
  const [selectedFile, setSelectedFile] = useState(null);
  const [uploading, setUploading] = useState(false);
  const [uploadError, setUploadError] = useState("");
  const [uploadSuccess, setUploadSuccess] = useState("");

  // Download state
  const [downloadError, setDownloadError] = useState("");

  // Function to load file list from backend
  const loadFiles = async () => {
    // Reset state
    setLoadingList(true);
    // Clear previous error
    setListError("");
    // Fetch file list
    try {
      // Make authenticated request to /files/list
      const res = await authFetch(`${FILE_API_BASE}/list`);
      // Handle non-OK responses
      if (!res.ok) {
        const txt = await res.text();
        throw new Error(txt || `Failed to list files (status ${res.status})`);
      }
      // Parse JSON response
      const data = await res.json(); // array of filenames
      // Update state
      setFiles(Array.isArray(data) ? data : []); // ensure array
    } catch (err) {
      setListError(err.message || "Could not load files.");
    } finally {
      setLoadingList(false);
    }
  };

  // Load files on component mount
  useEffect(() => {
    loadFiles();
  }, []); // run once on mount

  // Handle file input change
  const handleFileChange = (e) => {
    // Update selected file state
    setSelectedFile(e.target.files?.[0] || null); // first file or null
    // Clear previous messages
    setUploadError("");
    // Clear success message
    setUploadSuccess("");
  };

  // Handle file upload
  const handleUpload = async (e) => {
    // Prevent default form submission behavior
    e.preventDefault();
    // Clear previous messages
    setUploadError("");
    // Clear success message
    setUploadSuccess("");
    // Clear download error
    setDownloadError("");

    // Ensure a file is selected
    if (!selectedFile) {
      setUploadError("Please pick a file to upload.");
      return;
    }

    // Prepare form data for upload
    const formData = new FormData();
    // Go handler expects field name "file"
    formData.append("file", selectedFile);

    // Perform upload
    setUploading(true);
    try {
      // Make authenticated POST request to /files/upload
      const res = await authFetch(`${FILE_API_BASE}/upload`, {
        method: "POST",
        body: formData, // let browser set Content-Type with boundary
      });

      // Check response status
      if (!res.ok) {
        const txt = await res.text();
        throw new Error(
          txt || `Upload failed (status ${res.status}). Max size is ~50 MiB.`
        );
      }

      // On success, show success message
      const txt = await res.text();
      // Update state
      setUploadSuccess(txt.trim() || "Upload successful.");
      // Clear selected file
      setSelectedFile(null);
      // clear file input
      e.target.reset?.();
      // Reload file list
      await loadFiles();
    } catch (err) {
      setUploadError(err.message || "Upload failed.");
    } finally {
      setUploading(false);
    }
  };

  // Handle file download
  const handleDownload = async (name) => {
    // Clear previous download error
    setDownloadError("");
    // Perform download
    try {
      // Make authenticated request to /files/download/:name
      const res = await authFetch(
        `${FILE_API_BASE}/download/${encodeURIComponent(name)}`
      );
      // Check response status
      if (!res.ok) {
        const txt = await res.text();
        throw new Error(txt || `Download failed (status ${res.status}).`);
      }

      // Process the downloaded file
      const blob = await res.blob();
      // Create a temporary link to trigger download
      const url = window.URL.createObjectURL(blob);
      // Create anchor element and trigger click
      const a = document.createElement("a");
      // Set download attributes
      a.href = url;
      // Use original filename
      a.download = name;
      // Append to body
      document.body.appendChild(a);
      // Trigger download
      a.click();
      // Clean up
      a.remove();
      // Revoke object URL
      window.URL.revokeObjectURL(url);
    } catch (err) {
      setDownloadError(err.message || "Download failed.");
    }
  };

  // Render component
  return (
    <div className="container py-4">
      <div className="row g-4">
        {/* Upload card */}
        <div className="col-lg-4">
          <div className="card shadow-sm">
            <div className="card-body">
              <h2 className="h5 mb-3">Upload a file</h2>
              <p className="text-muted small mb-3">
                Files are stored per user. Maximum size is about 50 MiB.
              </p>

              {uploadError && (
                <div className="alert alert-danger" role="alert">
                  {uploadError}
                </div>
              )}
              {uploadSuccess && (
                <div className="alert alert-success" role="alert">
                  {uploadSuccess}
                </div>
              )}

              <form onSubmit={handleUpload}>
                <div className="mb-3">
                  <input
                    type="file"
                    className="form-control"
                    onChange={handleFileChange}
                  />
                </div>
                <button
                  type="submit"
                  className="btn btn-primary w-100"
                  disabled={uploading}
                >
                  {uploading ? "Uploading..." : "Upload"}
                </button>
              </form>
            </div>
          </div>
        </div>

        {/* File list card */}
        <div className="col-lg-8">
          <div className="card shadow-sm">
            <div className="card-body">
              <div className="d-flex justify-content-between align-items-center mb-3">
                <h2 className="h5 mb-0">Your files</h2>
                <button
                  className="btn btn-outline-secondary btn-sm"
                  onClick={loadFiles}
                  disabled={loadingList}
                >
                  {loadingList ? "Refreshing..." : "Refresh"}
                </button>
              </div>

              {listError && (
                <div className="alert alert-danger" role="alert">
                  {listError}
                </div>
              )}

              {downloadError && (
                <div className="alert alert-warning" role="alert">
                  {downloadError}
                </div>
              )}

              {loadingList ? (
                <div className="text-center py-4">
                  <div className="spinner-border" role="status" />
                </div>
              ) : files.length === 0 ? (
                <p className="text-muted mb-0">
                  You have no files yet. Upload something to get started.
                </p>
              ) : (
                <div className="table-responsive">
                  <table className="table table-sm align-middle">
                    <thead>
                      <tr>
                        <th scope="col">Filename</th>
                        <th scope="col" className="text-end">
                          Actions
                        </th>
                      </tr>
                    </thead>
                    <tbody>
                      {files.map((name) => (
                        <tr key={name}>
                          <td>{name}</td>
                          <td className="text-end">
                            <button
                              className="btn btn-outline-primary btn-sm"
                              onClick={() => handleDownload(name)}
                            >
                              Download
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
