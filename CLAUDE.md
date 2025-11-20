# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a beads monitoring desktop application built with Tauri v2 and SvelteKit, providing a real-time issue tracking dashboard. It connects to a beads daemon via RPC through a Rust backend to display and track issues through a clean, responsive desktop interface. The project uses Svelte 5 for reactivity, Tailwind CSS 4 for styling, and Tauri v2 for the desktop application framework.

## Tauri v2 Architecture Rules

**IMPORTANT: This project uses Tauri v2 with the following architectural principles:**

1. **Use Tauri v2**: All desktop application features use Tauri v2 APIs and patterns
2. **Keep Svelte Setup**: Maintain as much of the existing SvelteKit/Svelte 5 frontend as possible
3. **Replace REST with Tauri IPC**: All REST API endpoints are replaced with Tauri commands using `#[tauri::command]`
4. **Rust Backend for RPC**: The beads daemon listener and RPC client are implemented in Rust in the Tauri backend
5. **WebSocket → Tauri Events**: Real-time updates use Tauri's event system instead of WebSocket
6. **Background Tasks in Rust**: The mutation poller runs as a background Rust task/thread

## Development Commands

### Running the Development Application

```bash
bun tauri dev
# or
cargo tauri dev
```

### Building

```bash
bun tauri build       # Creates production desktop app
cargo tauri build     # Alternative using cargo
```

### Testing

```bash
bun test              # Run all tests once
bun test:unit         # Run tests in watch mode
cargo test            # Run Rust backend tests
```

The test setup uses:
- **Vitest** for frontend tests
- **Rust's built-in test framework** for backend tests
- **Client tests**: Files matching `src/**/*.svelte.{test,spec}.{js,ts}` run in Playwright browser environment
- **Server tests**: Rust tests in `src-tauri/src/`

### Code Quality

```bash
bun lint              # Run prettier check and ESLint (frontend)
bun format            # Format code with prettier (frontend)
bun check             # Type-check with svelte-check
bun check:watch       # Type-check in watch mode
cargo fmt             # Format Rust code
cargo clippy          # Lint Rust code
```

## Architecture

### Tauri v2 Configuration

- **Frontend**: SvelteKit with static adapter (served as Tauri assets)
- **Backend**: Rust with Tauri v2 framework
- **IPC**: Tauri commands for request/response operations
- **Events**: Tauri event system for real-time updates
- **Build Tool**: Vite with Tailwind CSS 4 plugin

### Project Structure

```
├── src/                      # SvelteKit frontend (Svelte 5)
│   ├── routes/               # SvelteKit routes
│   ├── lib/                  # Reusable components and utilities
│   │   └── services/         # Tauri IPC service layer
│   ├── app.css               # Global styles with Tailwind
│   └── app.html              # HTML template
├── src-tauri/                # Tauri Rust backend
│   ├── src/
│   │   ├── main.rs           # Tauri app entry point
│   │   ├── commands.rs       # Tauri command handlers
│   │   ├── rpc/              # Beads daemon RPC client
│   │   ├── poller.rs         # Mutation polling background task
│   │   └── events.rs         # Event emission to frontend
│   ├── Cargo.toml            # Rust dependencies
│   └── tauri.conf.json       # Tauri configuration
└── docs/                     # Project documentation
```

### Key Technologies

- **Tauri v2**: Desktop application framework with Rust backend
- **Svelte 5**: Modern reactivity with runes (`$props()`, `$state()`, etc.)
- **Tailwind CSS 4**: Latest version with Vite plugin
- **TypeScript**: Strict mode enabled
- **Rust**: Backend logic, RPC client, and background tasks
- **Vitest**: Frontend testing framework
- **ESLint + Prettier**: Code quality for frontend

## Integration with Beads Daemon

The application connects to a beads daemon for issue tracking:

- **RPC Client**: Implemented in Rust (`src-tauri/src/rpc/`)
- **Connection**: Via Unix socket to beads daemon
- **Mutation Polling**: Background Rust task polls daemon every 2 seconds
- **Real-time Updates**: Tauri events broadcast mutations to frontend
- **IPC Commands**: Tauri commands expose RPC operations to frontend

### Tauri Commands (replaces REST API)

All operations are exposed as Tauri commands:

| Command | Purpose | Parameters |
|---------|---------|------------|
| `get_connection_status` | Check RPC connection status | - |
| `list_issues` | List all issues with filters | status, priority, type, parent |
| `get_issue` | Get single issue details | id |
| `get_ready_issues` | Issues with no blockers | - |
| `get_stats` | Issue statistics | - |
| `get_mutations` | Mutation events since timestamp | since |
| `get_epic` | Epic details with children | id |

### Tauri Events (replaces WebSocket)

Real-time updates via Tauri event system:

| Event | Payload | Description |
|-------|---------|-------------|
| `mutation` | MutationEvent | Single mutation event |
| `mutations` | MutationEvent[] | Batch of mutations |
| `connection-status` | ConnectionStatus | RPC connection changes |

## Frontend Service Layer

The frontend communicates with the Tauri backend via:

- **`src/lib/services/tauri-api.ts`**: Wrapper around `@tauri-apps/api/core` invoke
- **`src/lib/services/tauri-events.ts`**: Event listener setup and state management
- Replaces the old `api.ts` (REST) and `websocket.svelte.ts` files

## TypeScript Configuration

- Strict mode enabled
- Module resolution: bundler
- Path aliases: `$lib` points to `src/lib/`
- Tauri API types via `@tauri-apps/api`

## Important Notes

- This project uses **Tauri v2** - ensure all Tauri APIs use v2 syntax
- Use **bun** as the Node runtime and task runner for frontend
- Use **cargo** for Rust backend development and testing
- Documentation resides in `./docs/` (except CLAUDE.md and README.md)
- The old `server/` directory is deprecated and replaced by `src-tauri/`
- Real-time updates use Tauri events, not WebSocket
- RPC client is implemented in Rust for better performance and safety
- Whenever you close an issue on beads that generated code, check if there is a testing epic and add an issue to test the generated code
