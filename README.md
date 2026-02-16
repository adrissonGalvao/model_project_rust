# Model Project Rust

A robust backend service template built with Rust, leveraging the Axum framework for high-performance web applications and SQLx for type-safe database interactions. This project follows Clean Architecture principles to ensure scalability and maintainability.

## 🚀 Features

- **Web Framework**: built on [Axum](https://github.com/tokio-rs/axum), providing an ergonomic and modular API.
- **Database Integration**: uses [SQLx](https://github.com/launchbadge/sqlx) for asynchronous PostgreSQL interactions with compile-time checked queries.
- **Architecture**: structured following Domain-Driven Design (DDD) and Clean Architecture principles.
- **Configuration**: simplified configuration management with environment variables using `dotenv`.
- **Health Checks**: built-in health check endpoint for monitoring service status.
- **Logging**: structured logging with `tracing`.

## 🛠️ Prerequisites

Before you begin, ensure you have the following installed:
- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- [Docker](https://docs.docker.com/get-docker/) & Docker Compose (for running the database)

## 📦 Installation

1.  **Clone the repository:**
    ```bash
    git clone https://github.com/yourusername/model_project_rust.git
    cd model_project_rust
    ```

2.  **Set up environment variables:**
    Create a `.env` file in the root directory based on the example configuration.
    ```bash
    cp .env.example .env
    ```
    Ensure your `.env` file contains the following keys:
    ```env
    PORT=9000
    DATABASE_URL=postgres://user:password@localhost:5432/dbname
    DATABASE_USER=user
    DATABASE_PASSWORD=password
    ```

## 🏃 Running the Project

1.  **Start the database:**
    Use Docker Compose to spin up the PostgreSQL instance.
    ```bash
    docker-compose up -d
    ```

2.  **Run the application:**
    ```bash
    cargo run
    ```
    The server will start at `http://localhost:9000` (or the port specified in your `.env`).

## 🧪 Testing

To run the test suite:

```bash
cargo test
```

## 🗂️ Project Structure

The project code is organized into three main layers:

- **`domain/`**: Contains the core business logic and entities. It is independent of external frameworks and libraries.
- **`use_cases/`**: Orchestrates the flow of data to and from the domain entities, implementing specific application features.
- **`infra/`**: Handles external concerns such as database persistence, API endpoints, and configuration.
- **`main.rs`**: The entry point of the application, responsible for wiring dependencies and starting the server.

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
