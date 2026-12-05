# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.1] - 2026-12-04

### ✨ Features
- feat: add validated message-thread create, retrieve, modify, archive, join, leave, list, and delete endpoints
- feat: add message-history retrieval with validated limit and `before`, `after`, and `around` cursors
- feat: add bulk message deletion with local count, duplicate, and empty-ID validation
- feat: add complete webhook create, list, get, modify, delete, execute, and webhook-message cleanup support
- feat: redact webhook and interaction tokens from rate-limit and error logging paths
- test: cover all advanced messaging workflows against the configured Discord test guild
- docs/example: add thread, webhook, and message-administration examples and guides

## [0.3.0] - 2026-12-04

### ✨ Features
- feat: release version 0.2.0 with new features and documentation updates
- feat: add methods to delete global and guild application commands
- feat: complete core Discord API features

### 🐛 Bug Fixes
- fix: update rustycord dependency to version 0.1.5 in example projects

### 📝 Other Changes
- Merge pull request #64 from iamdhakrey/rate_limit
- Merge pull request #29 from iamdhakrey/dependabot/cargo/time-0.3.47
- Merge pull request #28 from iamdhakrey/dependabot/cargo/bytes-1.11.1
- Merge branch 'main' into dependabot/cargo/time-0.3.47
- Merge pull request #30 from iamdhakrey/dependabot/cargo/examples/prefix_commands/time-0.3.47
- Merge pull request #51 from iamdhakrey/dependabot/cargo/examples/basic/openssl-0.10.80
- Merge pull request #52 from iamdhakrey/dependabot/cargo/openssl-0.10.80
- Merge pull request #53 from iamdhakrey/dependabot/cargo/examples/prefix_commands/openssl-0.10.80
- Merge pull request #54 from iamdhakrey/dependabot/cargo/examples/message_handler/openssl-0.10.80
- chore(deps): bump openssl in /examples/message_handler
- chore(deps): bump openssl in /examples/prefix_commands
- chore(deps): bump openssl from 0.10.78 to 0.10.80
- chore(deps): bump openssl from 0.10.78 to 0.10.80 in /examples/basic
- Merge pull request #33 from iamdhakrey/dependabot/cargo/examples/message_handler/time-0.3.47
- Merge pull request #31 from iamdhakrey/dependabot/cargo/examples/basic/bytes-1.11.1
- Merge pull request #38 from iamdhakrey/dependabot/cargo/examples/message_handler/bytes-1.11.1
- Merge pull request #39 from iamdhakrey/dependabot/cargo/examples/prefix_commands/rand-0.9.4
- Merge pull request #44 from iamdhakrey/dependabot/cargo/examples/message_handler/rustls-webpki-0.103.13
- Merge pull request #45 from iamdhakrey/dependabot/cargo/examples/prefix_commands/rustls-webpki-0.103.13
- Merge pull request #46 from iamdhakrey/dependabot/cargo/rustls-webpki-0.103.13
- chore(deps): bump rustls-webpki from 0.103.4 to 0.103.13
- chore(deps): bump rustls-webpki in /examples/prefix_commands
- chore(deps): bump rustls-webpki in /examples/message_handler
- Merge pull request #40 from iamdhakrey/dependabot/cargo/examples/prefix_commands/openssl-0.10.78
- Merge pull request #41 from iamdhakrey/dependabot/cargo/openssl-0.10.78
- Merge pull request #42 from iamdhakrey/dependabot/cargo/examples/basic/openssl-0.10.78
- Merge pull request #43 from iamdhakrey/dependabot/cargo/examples/message_handler/openssl-0.10.78
- chore(deps): bump openssl in /examples/message_handler
- chore(deps): bump openssl from 0.10.73 to 0.10.78 in /examples/basic
- chore(deps): bump openssl from 0.10.73 to 0.10.78
- chore(deps): bump openssl in /examples/prefix_commands
- chore(deps): bump rand from 0.9.2 to 0.9.4 in /examples/prefix_commands
- chore(deps): bump bytes in /examples/message_handler
- Merge pull request #34 from iamdhakrey/dependabot/cargo/examples/basic/rand-0.9.4
- Merge pull request #35 from iamdhakrey/dependabot/cargo/rand-0.9.4
- Merge pull request #36 from iamdhakrey/dependabot/cargo/examples/message_handler/rand-0.9.4
- chore(deps): bump rand from 0.9.2 to 0.9.4 in /examples/message_handler
- chore(deps): bump rand from 0.9.1 to 0.9.4
- chore(deps): bump rand from 0.9.2 to 0.9.4 in /examples/basic
- chore(deps): bump time in /examples/message_handler
- chore(deps): bump bytes from 1.10.1 to 1.11.1 in /examples/basic
- Merge pull request #26 from iamdhakrey/dependabot/cargo/os_info-3.13.0
- chore(deps): bump time in /examples/prefix_commands
- chore(deps): bump time from 0.3.41 to 0.3.47
- chore(deps): bump bytes from 1.10.1 to 1.11.1
- chore(deps): bump os_info from 3.12.0 to 3.13.0
- Merge pull request #25 from iamdhakrey/dependabot/cargo/flate2-1.1.5
- chore(deps): bump flate2 from 1.1.2 to 1.1.5
- Merge pull request #15 from iamdhakrey/dependabot/cargo/examples/prefix_commands/slab-0.4.11
- Merge pull request #16 from iamdhakrey/dependabot/cargo/chrono-0.4.42
- Merge pull request #18 from iamdhakrey/dependabot/cargo/serde_json-1.0.145
- chore(deps): bump serde_json from 1.0.142 to 1.0.145
- chore(deps): bump chrono from 0.4.41 to 0.4.42
- chore(deps): bump slab in /examples/prefix_commands
- Merge pull request #12 from iamdhakrey/dependabot/cargo/examples/message_handler/slab-0.4.11
- Merge pull request #14 from iamdhakrey/dependabot/cargo/log-0.4.28
- chore(deps): bump log from 0.4.27 to 0.4.28
- Merge pull request #11 from iamdhakrey/dependabot/cargo/slab-0.4.11
- Merge pull request #10 from iamdhakrey/dependabot/cargo/reqwest-0.12.23
- chore(deps): bump slab in /examples/message_handler
- chore(deps): bump slab from 0.4.10 to 0.4.11
- Merge pull request #9 from iamdhakrey/dependabot/cargo/async-trait-0.1.89
- chore(deps): bump reqwest from 0.12.22 to 0.12.23
- chore(deps): bump async-trait from 0.1.88 to 0.1.89
- Merge pull request #7 from iamdhakrey/dependabot/cargo/tokio-1.47.1
- chore(deps): bump tokio from 1.47.0 to 1.47.1
- Merge pull request #8 from iamdhakrey/dependabot/cargo/serde_json-1.0.142
- chore(deps): bump serde_json from 1.0.141 to 1.0.142
- Merge pull request #6 from iamdhakrey/dependabot/cargo/tokio-1.47.0
- chore(deps): bump tokio from 1.46.1 to 1.47.0
- Merge pull request #1 from iamdhakrey/dependabot/cargo/examples/basic/tokio-1.43.1
- Merge pull request #5 from iamdhakrey/dependabot/cargo/examples/basic/ring-0.17.14
- chore(deps): bump tokio from 1.40.0 to 1.43.1 in /examples/basic
- Merge pull request #4 from iamdhakrey/dependabot/cargo/examples/basic/openssl-0.10.73
- Merge pull request #3 from iamdhakrey/dependabot/cargo/examples/basic/hashbrown-0.15.4
- chore(deps): bump ring from 0.17.8 to 0.17.14 in /examples/basic
- chore(deps): bump openssl from 0.10.68 to 0.10.73 in /examples/basic
- Merge pull request #2 from iamdhakrey/dependabot/cargo/examples/basic/rustls-0.23.23
- chore(deps): bump hashbrown from 0.15.0 to 0.15.4 in /examples/basic
- chore(deps): bump rustls from 0.23.15 to 0.23.23 in /examples/basic
- Merge branch 'main' of github.com:iamdhakrey/rustcord
- Create dependabot.yml
## [0.2.0] - 2026-12-04

### ✨ Features
- feat: add HTTP per-resource rate limiting (`X-RateLimit-*` and `Retry-After` handling with proactive waits)
- feat: add Discord Gateway session resume, reconnect backoff with jitter, and per-shard restart support
- feat: add slash command registration, option builders, interaction dispatch, callback responses, and global/guild command deletion
- feat: expand message operations (editing, deletion, replies, reactions, multipart file attachments, and enhanced embeds)
- feat: add guild, channel, role, and member management endpoints (kick, ban, timeout, role assignment) with typed models
- feat: enhance prefix command framework with aliases, unregistration, and argument parsing (`Args`, `CommandContext`)
- feat: add unit test suite for embeds, gateway payloads, HTTP rate limits, interactions, models, prefix commands, and args

### 📚 Documentation & Tooling
- docs: migrate documentation from MkDocs Material to Zensical `modern` theme
- docs: add guides for slash commands, message operations, error handling, external integrations, and prefix command examples
- chore: update `Makefile` for Zensical docs build/serve/deploy workflows and bump dependencies

## [0.1.5] - 2025-07-21

### 📝 Other Changes
- chore: update rustycord version to 0.1.4 and remove docs.rs metadata
- docs: update site name and enhance navigation with icons
## [0.1.4] - 2025-07-21

### 🐛 Bug Fixes
- fix: update docs.rs build configuration and add development notice
- fix: allow publishing to crates.io with uncommitted changes

### 📝 Other Changes
- chore: update rustycord version to 0.1.3 in Cargo.lock
## [0.1.3] - 2025-07-21

### 📝 Other Changes
- docs: update documentation links to use angle brackets
- docs: update links in documentation to use angle brackets
- docs: update README and index files with project badges and title
- chore: update rustycord version to 0.1.2 in Cargo.lock
## [0.1.2] - 2025-07-21

### ✨ Features
- feat: add LICENSE file and update project license information in PROGRESS.md

### 🐛 Bug Fixes
- fix: ensure text messages are returned as strings in DiscordWebSocket

### 📝 Other Changes
- docs: add contributing guidelines and project roadmap
- refactor: improve ChannelMessage struct for better readability
- Add comprehensive logging and message handler examples
- chore: update Cargo.lock for v0.1.1 release
## [0.1.1] - 2025-07-19

### ✨ Features
- feat: add RustyCord release script
- feat: add initial changelog for project documentation
- feat: add Makefile for development commands
- feat: add comprehensive documentation and development warnings
- feat: enhance documentation with usage examples and development warnings
- feat: add package metadata and documentation assets
- feat: add troubleshooting guide and prefix command implementation
- feat: add comprehensive documentation for installation and usage of RustCord
- feat: update README.md with comprehensive bot setup and logging configuration
- feat: Implement ShardManager for managing Discord shards
- feat: update async-trait dependency to version 0.1.88 and increment Cargo.lock version
- feat: enhance logging in BotBase methods for better traceability
- feat: enhance Client struct with event dispatcher and message sending methods
- feat: implement builder methods for Embed struct
- feat: enhance HTTP client with message sending functionality
- feat: enhance Discord WebSocket handling with improved logging and client integration
- feat: add handlers module to the project
- feat: add message handler and event dispatcher modules
- feat: implement event dispatcher and message handler registry

### 🐛 Bug Fixes
- fix: Fix doctest compilation errors and naming convention
- fix: replace hardcoded Discord token with placeholder
- fix: correct capitalization in development notice
- fix: clone client for shard tasks to ensure proper task execution
- fix: change bot field to optional in User model

### 📝 Other Changes
- refactor: remove unused test cases and related structures from prefix.rs
- docs: add development commands section to README.md
- chore: remove obsolete source files and Cargo.toml
- chore: replace old images with new branding assets for rustycord
- Rename project from RustCord to rustycord, updating all references in documentation, examples, and source code. Adjusted package metadata, logos, and URLs to reflect the new name. Ensured consistency across all files, including Cargo.toml, README.md, and various documentation files. Updated example projects to use the new library name and verified that all instances of the old name were replaced.
- chore: update mkdocs configuration for development version
- chore: update .gitignore to include .env and log files
- refactor: remove unused imports from gateway module
- refactor: comment out event handling methods in Manager implementation
- Add prefix commands example with custom commands and setup instructions
- docs: update logger setup documentation and fix parameter typo
- initiate project
## [Unreleased]

### Added
- Initial RustyCord Discord bot library
- Basic bot functionality and message handling
- Prefix command system
- Comprehensive logging system
- WebSocket gateway connection
- HTTP client for Discord REST API
- Rich embed support
- Event handling and dispatching

### Development Status
- ⚠️  **This library is in heavy development and NOT ready for production use**
- APIs may change without notice
- Features are incomplete and experimental
- Breaking changes occur frequently

---

*Note: This changelog will be automatically updated by the release script based on conventional commit messages.*
