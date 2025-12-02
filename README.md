# INFO_4871_Final

This readme is an overview of the project created for the INFO_4871 final. This readme describes the implementation of a file sharing service similar to that of dropbox, one drive, or google drive. Install and running instructions are found after the project description.

## Overview

Sharely is the name assigned to the final project. Sharely, as mentioned before, is a file-sharing application designed to perform that one task of sharing files. It was born out of the need to share files with myself and others without needing a full creative suite behind the files. In the past, when I needed to move a file from my iPhone to my Windows computer, I used Discord as an intermediary for file sharing. While using other cloud-based file systems would have been easy, they often felt like far too much for just moving a file around. So I aimed to design an application that fills that small niche.


Sharely is also meant to showcase my full-stack development skills alongside the course material discussed in INFO 4871. Throughout the course, we have learned end-to-end development strategies with core web concepts like HTML, CSS, and JavaScript. Alongside that, the class covered the React framework and databases in the form of SQLAlchemy. This project aims to bring those core concepts together with my previous knowledge of web applications to design a well-structured and formatted design project.


To execute this idea, I took on challenges that built on the concepts we covered in class. For instance, instead of using the CDN version of React, I used the NPM build of React in the project. Similarly, instead of building one backend, I opted to do two, one using Go and the other using Rust, to achieve the goals of my project. These decisions were made to not only show my understanding of the topics in the course material but also to further my own knowledge in a meaningful way.


That being said, this is a very detailed project. Since there is so much coding and material not covered in class, I have done my best to explain everything with comments and dedicated README files for each "service". This readme is meant to be a high-level overview of the project. For a more detailed understanding, I would read the service-specific readmes and coding comments.

---

# File-Sharing System utilizing Microservices Architecture

## 1. Project Overview
This project implements a file-sharing platform designed to replicate core functionality found in modern cloud-based storage systems while maintaining full user control over data and infrastructure. The system supports secure user registration and authentication, file upload and retrieval, and persistent storage of metadata. It demonstrates a complete microservices architecture in which independent services collaborate through well-defined interfaces, each encapsulating a distinct operational concern.

The application is intended to serve as a model of modern distributed system design. It applies principles of service isolation, containerization, and language-agnostic service composition (AKA micro-services), while remaining accessible for local deployment through Docker.

## 2. Purpose and Scope
System design concepts:

- Separation of responsibilities across independent services
- Secure and stateless authentication
- Safe and efficient file processing
- Persistent and structured data storage
- Clean service boundaries enforced through HTTP APIs
- Containerized execution and reproducible deployment environments

The system is not designed as a commercial cloud-storage competitor. Instead, it functions as a technically rigorous demonstration of how distributed backend services can be composed, how user identity and file I/O can be handled securely, and how a fully functioning web application can be deployed in a modular, scalable fashion.

This project was completed as part of an academic exploration into fullstack development, design, and service orchestration.

## 3. System Summary

The platform consists of four core components:

### 3.1 Authentication Service
A Rust-based service responsible for account creation, login, token issuance, and identity verification. It enforces secure password hashing and distributes public keys for token validation by other services.

### 3.2 File Storage Service
A Go-based service responsible for all file upload, retrieval, and directory listing operations. It validates identity using the authentication service’s public key set and ensures strict per-user isolation in storage.

### 3.3 Frontend Client
A React application providing the user interface. It manages session state, communicates with backend services, and presents file and file related actions to the user.

### 3.4 Database Layer
A PostgreSQL instance storing persistent user accounts and file metadata. It is organized into independent schemas corresponding to the services that consume them and follows least-privilege role assignments.

An optional tool called PGAdmin has been deployed to show how data flows through the application but is not need for application performance. For more on how to use PGAdmin follow this [link](https://www.pgadmin.org/docs/pgadmin4/development/getting_started.html).

Each component is containerized and deployed through Docker Compose.

## 4. System Functionality

### 4.1 User Account Management
Users may register new accounts and authenticate using email and password credentials. Authentication is stateless and session management is handled through JSON Web Tokens (JWTs).

### 4.2 File Storage and Retrieval
Authenticated users can upload files, retrieve their existing files, and view a list of stored items associated with their account.

### 4.3 Persistent Metadata Management
All metadata, including user identities, file names, timestamps, and ownership associations, are preserved in the PostgreSQL database.

### 4.4 Local, Self-Contained Deployment
The complete system can be deployed locally on any machine with Docker installed, requiring no cloud infrastructure or external dependencies.

## 5. Architectural Principles

### 5.1 Service Isolation
Authentication, file handling, and frontend delivery are implemented as independent services with no shared runtime dependencies. Each can be maintained, scaled, or replaced independently.

### 5.2 Language Appropriateness
Different backend services use languages best aligned with their operational needs:
- Rust for correctness and safety in identity management
- Go for efficient streaming and file I/O
- JavaScript for building an interactive browser client
- React for powerful frontend capabilities

### 5.3 Statelessness Where Possible
Both the authentication and file services are stateless aside from their database interactions. This enables straightforward horizontal scaling.

### 5.4 Explicit Inter-Service Boundaries
Services communicate exclusively through HTTP APIs with token-based authentication. No service directly queries another’s database schema. 

It's noted that these HTTP requests are not fully secure due to a lack of domain to validate secure requests. However, this project has no budget and as such HTTPS is out of the scope due to domains requiring monitary upkeep.

### 5.5 Reproducible Deployment
All components are executed as containers and coordinated through a single Docker Compose file, ensuring consistent deployment environments across systems.

## 6. User Workflow Overview

1. Account Creation: The user registers an account through the frontend interface.
2. Authentication: The system verifies credentials and returns a signed JWT.
3. Session Establishment: The frontend stores the token and uses it to authenticate subsequent requests.
4. File Upload: Authenticated users may upload files; each file is stored under an isolated directory associated with the user’s identity.
5. File Retrieval and Listing: The user may download previously uploaded files or request a structured list of available files.

## 7. Educational Value and Rationale
This project serves as a practical exploration of modern software engineering practices, specifically:
- Implementing authentication workflows and secure token handling
- Designing database schemas that enforce ownership, consistency, and principle of least privilege
- Structuring microservices with clear boundaries and minimal coupling
- Managing environment-dependent configuration through standardized interfaces
- Building a fully functioning, user-facing system on top of distributed components
- Employing containerization to provide uniform, reproducible execution

## 8. Potential Extensions
Potential enhancements include:
- Public or expiring file-sharing links
    - A system orginally ment to be added that proved to be out of scope due to time constraints.
- Support for multi-file or folder-level operations
- Audit logs for file access events
- Client-side encryption (HTTPS)
- Kubernetes deployment for scaling
- Integration with external identity providers
    - Sign in via google, microsoft, ect...

# Docker Installation and Project Execution Guide

This section provides detailed, step-by-step instructions for installing Docker on **Windows**, **Linux**, and **macOS**, as well as instructions for running this project once Docker is installed. The goal is to ensure that any user can deploy the full microservices stack reliably.

---

# 9. Docker

## 9.1 Why Docker?

Docker is required to run this project because each component (authentication service, file service, frontend, and database) is packaged and executed inside its own container. Docker Compose is used to orchestrate these containers together. Docker is also multi-platform, allowing development and deployment and any systems capable of running Docker.


Containerized projects reduce overhead for individuals trying to run code across varying systems, as you can effectively ship your entire development environment. Docker itself also provides powerful development abilities by letting engineers perform coding tasks that would ordinarily require system engineering. In this project, through the use of Docker, Rust, Go, and JavaScript, binaries can be run without needing to install any interpreters or compilers. This converts this project from something that would be PaaS (Infrastructure as a service) to SaaS (Software as A Service) by utilizing a device's hardware. With Docker, a user doesn't need to design their system to support custom software.

## 9.2 Project Structure and Role of Docker Compose

Since this project follows a modular microservices architecture. Each major component, authentication, file management, frontend delivery, and database storage, is implemented as an independent service with its own runtime and container. Understanding this structure and the central role played by the `docker-compose.yml` file is essential for maintaining, deploying, and extending the system.

## 9.3 Project Directory Structure

Below is the high-level layout of the repository:

```
INFO_4871_Final/
│
├── auth-service/             # Rust authentication service
│   ├── src/
│   ├── Cargo.toml
│   └── Dockerfile
|
├── Database/
│   └── init/                 # SQL initialization scripts
│       ├── 01_roles.sql
│       └── 02_schema.sql
│
├── file-service/             # Go file-handling service
│   ├── handlers.go
│   ├── middleware.go
│   ├── helpers.go
│   ├── main.go
│   ├── go.mod
│   └── Dockerfile
│
├── frontend/                 # React/Vite frontend application
│   ├── src/
│   ├── package.json
│   └── Dockerfile
|
├── keys/                     # Keys required by application for Auth
│   ├── jwt_key_private.pem
│   └── jwt_key_public.pem
│
├── docker-compose.yml        # Orchestration file for all system services
├── .env                      # Centralized configuration file
└── README.md                 # Documentation
```

---

## 9.4 Importance of the docker-compose.yml File

The `docker-compose.yml` file functions as the orchestration layer for the entire system. It defines how containers are built, configured, networked, and executed together. The file ensures consistency, reliability, and ease of deployment.

### Key Responsibilities of docker-compose.yml

### 9.5 Service Orchestration
The compose file specifies all services required by the system:

- Authentication service  
- File service  
- Frontend service  
- Database service  
- Persistent volumes  

It enables launching everything with one command:

```bash
docker compose up --build
```

### 9.5.1 Networking
Docker Compose creates a dedicated internal network.  
Services communicate using stable hostnames that correspond to their service names, such as:

- `auth-service`
- `file-service`
- `database-service`

No manual configuration of IP addresses is required.

### 9.5.2 Environment Variable Management
The compose file loads environment variables—including secrets, connection strings, and port mappings—from the `.env` file. This ensures:

- Centralized configuration  
- Parameterized deployments  
- Separation between code and configuration  

### 9.5.3 Dependency Ordering
Compose coordinates service startup order through the `depends_on` directive.  
This ensures, for example:

- The database starts before the authentication service  
- The authentication service becomes available before file-service requests are proxied  

### 9.5.4 Volume Management
Persistent storage is allocated for:

- PostgreSQL database files  
- User-uploaded file storage  

The compose file declares and mounts these volumes automatically.

### 9.5.5 Build Instructions and Container Context
Compose specifies:

- Build contexts  
- Dockerfiles  
- Build arguments  
- Runtime configurations  

This enables consistent builds across machines.

---

## 9.6 Summary

The `docker-compose.yml` file is central to the system's reliability and usability.  
It abstracts away the complexity of configuring individual containers and transforms the multi-service architecture into a single deployable unit. Without Docker Compose, deployment would require multiple manual steps, significantly increasing operational complexity.

---

# Installing Docker

## 10. Installing Docker on Windows

This guide covers:

- Installing Docker Desktop or Docker Engine  
- Verifying installation  
- Running the project  
- Troubleshooting common environment issues  

### 10.1 System Requirements

- **Windows 10 64-bit (Pro, Enterprise, or Education)**  
  - Version 1903 or higher  
- **Windows 11** (any edition)
- **Hardware virtualization enabled in BIOS**

> Note: Windows Home Edition is supported but requires the WSL2 backend.

### 10.2 Installation Steps

#### **Step 1 — Enable WSL2 (Required for Windows Home)**

Open PowerShell as Administrator:

```powershell
wsl --install
```

Restart your computer when prompted.

#### **Step 2 — Download Docker Desktop**

Download from:  
https://www.docker.com/products/docker-desktop/

#### **Step 3 — Run the Installer**

During installation:

- Ensure **“Use WSL 2 instead of Hyper-V”** is selected  
- Accept the license agreement  
- Allow Docker Desktop to install dependencies  

#### **Step 4 — Verify Installation**

Open PowerShell and run:

```powershell
docker --version
docker compose version
```

Both commands should return version numbers.

#### **Step 5 — Start Docker Desktop**

Docker Desktop must be running before launching this project.

---

## 11. Installing Docker on macOS

### 11.1 Supported Versions

Docker Desktop supports:

- macOS **12+** on Intel or Apple Silicon (M1/M2)
- Minimum 4 GB RAM

### 11.2 Installation Steps

#### **Step 1 — Download Docker Desktop**

Download the correct version for your CPU:

https://www.docker.com/products/docker-desktop/

#### **Step 2 — Install**

- Open the `.dmg` file  
- Drag **Docker.app** into **Applications**  
- Launch Docker from Applications  

You may need to approve system extension prompts.

#### **Step 3 — Verify Installation**

In Terminal:

```bash
docker --version
docker compose version
```

---

## 12. Installing Docker on Linux

It's recommended that you follow Dockers installation instructions found here: https://docs.docker.com/desktop/setup/install/linux/

The following are ways that Docker can be installed.

### 12.1 Ubuntu / Debian-based Systems

#### **Step 1 — Remove old versions**

```bash
sudo apt remove docker docker-engine docker.io containerd runc
```

#### **Step 2 — Install prerequisites**

```bash
sudo apt update
sudo apt install ca-certificates curl gnupg
```

#### **Step 3 — Add Docker’s GPG key**

```bash
sudo install -m 0755 -d /etc/apt/keyrings
curl -fsSL https://download.docker.com/linux/ubuntu/gpg | sudo gpg --dearmor -o /etc/apt/keyrings/docker.gpg
```

#### **Step 4 — Add repository**

```bash
echo   "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.gpg] https://download.docker.com/linux/ubuntu $(lsb_release -cs) stable" | sudo tee /etc/apt/sources.list.d/docker.list > /dev/null
```

#### **Step 5 — Install Docker engine**

```bash
sudo apt update
sudo apt install docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
```

#### **Step 6 — Enable non-root Docker use (optional)**

```bash
sudo usermod -aG docker $USER
newgrp docker
```

#### **Step 7 — Verify**

```bash
docker --version
docker compose version
```

---

### 12.2 Fedora

```bash
sudo dnf -y install dnf-plugins-core
sudo dnf config-manager --add-repo https://download.docker.com/linux/fedora/docker-ce.repo
sudo dnf install docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
sudo systemctl enable --now docker
```

---

### 12.3 Arch Linux

```bash
sudo pacman -S docker docker-compose
sudo systemctl enable --now docker
```

---

## 13. Running the Project After Installing Docker

### 13.1 Step 1 — Navigate to the Project Directory

```bash
cd INFO_4871_Final
```

Ensure the required files exist:

- `docker-compose.yml`
- `.env` (Should be provided In repository or download)
- Service directories (`auth-service`, `file-service`, `frontend`, etc.)

### 13.2 Step 2 — Ensure Docker Daemon is Running

**Windows/macOS:**  
Docker Desktop must be running.

**Linux:**  
Start the daemon manually if needed:

```bash
sudo systemctl start docker
```

### 13.3 Step 3 — Build and Start All Services

```bash
docker compose up --build -d
```

This will:

- Build the Rust, Go, and React services  
- Start the PostgreSQL database  
- Create necessary volumes  
- Launch the system in a shared network environment  

### 13.4 Step 4 — Access the Web Application

Open a browser:

```
http://localhost:5173
```

You now have access to:

- Account registration  
- User login  
- File uploads  
- File listing and downloads  

---

## 14. Troubleshooting

#### **Docker not starting (Windows/macOS)**  
- Verify virtualization is enabled  
- Ensure WSL2 is installed  
- Restart Docker Desktop  

#### **"docker: command not found" (Linux)**  
Confirm Docker is correctly installed and the daemon is running.

#### **Port Conflicts**  
Modify port mappings in `docker-compose.yml` if another service is using 5173, 8080, or 8081.

---

## 15. Summary

After installing Docker, the entire project can be launched using:

```bash
docker compose up --build -d
```

This setup ensures a consistent environment across all major operating systems and provides a reliable way to deploy the self-hosted file-sharing platform.

---

# Resources Used
- **Docker:**
    - https://www.docker.com/#containers
    - https://www.docker.com/products/docker-desktop/
    - https://docs.docker.com/
    - https://docs.docker.com/compose/
    - https://docs.docker.com/compose/how-tos/networking/
- **Rust Documentation:**  
    - https://doc.rust-lang.org/stable/book/title-page.html
    - https://doc.rust-lang.org/stable/book/ch04-01-what-is-ownership.html
    - https://doc.rust-lang.org/stable/book/ch07-01-packages-and-crates.html
    - https://doc.rust-lang.org/stable/book/ch07-02-defining-modules-to-control-scope-and-privacy.html
    - **Rust Auth:**
        - https://docs.rs/jwt/latest/jwt/
        - https://blog.logrocket.com/jwt-authentication-in-rust/
        - https://www.shuttle.dev/blog/2024/02/21/using-jwt-auth-rust
        - https://www.youtube.com/watch?v=p2ljQrRl0Mg
    - **Rust Axum (Server):**
        - https://docs.rs/axum/latest/axum/index.html
- **Go Documentation:**  
    - https://go.dev/doc/
    - https://go.dev/doc/tutorial/create-module
    - https://go.dev/doc/tutorial/web-service-gin
    - https://go.dev/doc/articles/wiki/
    - https://golang.org/ref/mod
- **Previous Experince in webdev:**
    - https://github.com/LucasDrager/INFO-4700-Capstone
    - https://github.com/LucasDrager/CSCI-3308-Group-5-Final-Project