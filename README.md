# API Hammer 🔨

A lightweight, git-friendly API testing tool built in Rust. Think of it as a minimalist alternative to Postman that lives in your terminal and plays nicely with version control.

## Features

- 🚀 **Fast & Lightweight** - Native Rust implementation, no Electron overhead
- 📝 **Git-Native** - Collections stored as YAML files, perfect for version control
- 🔒 **Privacy-First** - 100% offline, no account required, no telemetry
- 🎨 **Terminal UI** - Interactive TUI for quick testing
- 📚 **Collections** - Organize requests in YAML files
- 🌍 **Environments** - Manage variables across different environments
- 📜 **History** - SQLite-based request history
- 🔄 **Git Integration** - Diff collections, track changes

## Installation

### From Source

```bash
# Install Rust if you haven't already
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Clone and build
git clone https://github.com/yourusername/api-hammer.git
cd api-hammer
cargo build --release

# Add to PATH (optional)
sudo cp target/release/hammer /usr/local/bin/
```

## Quick Start

### Basic Request

```bash
# Simple GET request
hammer request GET https://api.github.com

# POST request with data
hammer request POST https://httpbin.org/post \
  -d '{"name": "John", "age": 30}' \
  -H "Content-Type: application/json"

# Save request to collection
hammer request GET https://api.github.com/users/rust-lang \
  --save "Get Rust Lang User"
```

### Using Collections

```bash
# Create a new collection
hammer collection new "My API Tests"

# List all collections
hammer collection list

# Show requests in a collection
hammer collection show collections/my_api_tests.yaml

# Run a saved request
hammer run "Get Rust Lang User"
```

### Environment Variables

```bash
# Set environment variables
hammer env set development API_KEY "your-api-key"
hammer env set development BASE_URL "http://localhost:3000"

# Use an environment
hammer env use development

# Show environment variables
hammer env show development

# Use variables in requests (with {{VARIABLE_NAME}} syntax)
hammer request GET "{{BASE_URL}}/api/users" \
  -H "Authorization: Bearer {{API_KEY}}"
```

### Git Integration

```bash
# Initialize git repository for collections
hammer git init

# Check status of collection changes
hammer git status

# View diff of collection changes
hammer git diff

# Compare collection with previous commit
hammer collection diff collections/api_tests.yaml HEAD~1
```

### Interactive TUI

```bash
# Launch the interactive terminal UI
hammer tui

# TUI Controls:
# - Tab: Switch between tabs
# - m: Change HTTP method
# - u: Edit URL
# - b: Edit request body
# - Enter: Send request
# - q: Quit
```

### Request History

```bash
# Show last 10 requests
hammer history

# Show last 50 requests
hammer history --limit 50
```

## Collection File Format

Collections are stored as YAML files in the `collections/` directory:

```yaml
name: My API Collection
description: Collection of API endpoints for testing
requests:
  - name: Get User
    method: GET
    url: https://api.example.com/users/{{user_id}}
    headers:
      Authorization: Bearer {{token}}
    description: Fetch user details

  - name: Create User
    method: POST
    url: https://api.example.com/users
    headers:
      Content-Type: application/json
    body: |
      {
        "name": "{{username}}",
        "email": "{{email}}"
      }
    auth:
      type: Bearer
      token: "{{API_TOKEN}}"

variables:
  user_id: "123"
  username: "testuser"
```

## Environment File Format

Environments are stored as YAML files in the `environments/` directory:

```yaml
name: Development
variables:
  BASE_URL: http://localhost:3000
  API_TOKEN: dev-token-12345
  DB_HOST: localhost
```

## Key Differentiators from Postman

| Feature | API Hammer | Postman |
|---------|------------|---------|
| **Installation Size** | <50MB | >200MB |
| **Account Required** | No | Yes |
| **Git-Friendly** | Yes (YAML files) | No (binary format) |
| **Offline Mode** | Always | Limited |
| **Resource Usage** | Minimal | Heavy (Electron) |
| **Command Line** | Native | Limited |
| **Open Source** | Yes | No |

## Advanced Usage

### Variable Substitution

API Hammer supports Handlebars-style variable substitution:

- `{{variable}}` - Basic variable substitution
- `{{ENV_VARIABLE}}` - System environment variables (prefixed with ENV_)

### Authentication Types

```yaml
# Bearer Token
auth:
  type: Bearer
  token: "{{API_TOKEN}}"

# Basic Auth
auth:
  type: Basic
  username: "{{USERNAME}}"
  password: "{{PASSWORD}}"

# API Key (Header)
auth:
  type: ApiKey
  key: "X-API-Key"
  value: "{{API_KEY}}"
  in_: header

# API Key (Query)
auth:
  type: ApiKey
  key: "api_key"
  value: "{{API_KEY}}"
  in_: query
```

## Development

### Project Structure

```
api-hammer/
├── src/
│   ├── main.rs           # Entry point and CLI parsing
│   ├── cli.rs            # CLI command handlers
│   ├── http_client.rs    # HTTP client implementation
│   ├── models.rs         # Data models
│   ├── collection.rs     # Collection management
│   ├── environment.rs    # Environment variables
│   ├── history.rs        # Request history (SQLite)
│   ├── git.rs            # Git integration
│   └── ui.rs             # Terminal UI
├── collections/          # Request collections (YAML)
├── environments/         # Environment files (YAML)
└── Cargo.toml           # Dependencies
```

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test

# Run with verbose output
HAMMER_VERBOSE=1 cargo run -- request GET https://api.github.com
```

## Roadmap

- [ ] WebSocket support
- [ ] GraphQL-specific features
- [ ] Request chaining and scripting
- [ ] Response assertions for testing
- [ ] Mock server functionality
- [ ] Export to OpenAPI/Swagger
- [ ] Plugin system
- [ ] Cloud sync (optional, self-hosted)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

MIT License - see LICENSE file for details

## Acknowledgments

Built with these awesome Rust crates:
- `reqwest` - HTTP client
- `ratatui` - Terminal UI
- `clap` - CLI parsing
- `serde` - Serialization
- `git2` - Git integration
- `rusqlite` - SQLite for history

---

**API Hammer** - Making API testing fast, simple, and git-friendly! 🔨