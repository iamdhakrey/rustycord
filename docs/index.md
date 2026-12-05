<div align="center">
  <img src="images/rustycord-logo.png" alt="rustycord Logo" width="128" height="128">
  
</div>
  
  [![Crates.io](https://img.shields.io/crates/v/rustycord.svg)](https://crates.io/crates/rustycord) [![Documentation](https://docs.rs/rustycord/badge.svg)](https://docs.rs/rustycord) [![dependency status](https://deps.rs/repo/github/iamdhakrey/rustycord/status.svg)](https://deps.rs/repo/github/iamdhakrey/rustycord) [![MIT License](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/iamdhakrey/rustycord/blob/main/LICENSE) [![GitHub Stars](https://img.shields.io/github/stars/iamdhakrey/rustycord.svg)](https://github.com/iamdhakrey/rustycord/stargazers) [![GitHub Issues](https://img.shields.io/github/issues/iamdhakrey/rustycord.svg)](https://github.com/iamdhakrey/rustycord/issues) [![GitHub Pull Requests](https://img.shields.io/github/issues-pr/iamdhakrey/rustycord.svg)](https://github.com/iamdhakrey/rustycord/pulls) [![Rust](https://img.shields.io/badge/rust-1.60%2B-orange.svg)](https://www.rust-lang.org) [![Discord API](https://img.shields.io/badge/discord%20api-v10-7289da.svg)](https://discord.com/developers/docs/) [![Downloads](https://img.shields.io/crates/d/rustycord.svg)](https://crates.io/crates/rustycord)
  

A fast, lightweight, and feature-rich Discord bot library written in Rust.

!!! warning "Development Notice"
    **RustyCord is currently in heavy development and is NOT ready for production use.**
    
    - APIs may change without notice
    - Features are incomplete and experimental
    - Breaking changes occur frequently
    - Documentation may be outdated
    - Use at your own risk for development/testing only
    
    **Do not use this library for production bots yet.** Wait for the stable 1.0 release.

!!! info "Current Status"
    - ✅ Basic bot functionality working
    - ✅ Message edit, deletion, replies, files, embeds, and reactions
    - ✅ Prefix and slash command systems functional
    - ✅ HTTP rate limiting and gateway resume support
    - ⚠️ Advanced features under development
    - ❌ Voice support not available
    - ⚠️ Automated unit and live Discord verification expanded
    - ❌ Comprehensive production hardening needed

## Overview

rustycord is a modern Discord bot library that provides a clean, type-safe API for building Discord bots. Built with performance and reliability in mind, it offers comprehensive logging, flexible message handling, and an intuitive event system.

## Key Features

- **🚀 Async/Await Support**: Built on Tokio for high-performance async operations
- **📝 Comprehensive Logging**: 5-level logging system with console and file output
- **🔧 Flexible Message Handlers**: Trait-based message handling system
- **🎯 Type Safety**: Leverages Rust's type system for compile-time safety
- **📡 WebSocket Gateway**: Discord Gateway v10 support with heartbeat, resume, and reconnect backoff
- **🌐 HTTP Client**: Discord REST API client with per-resource rate limiting
- **🎨 Rich Embeds**: Built-in embed builder with sized media and repeated fields
- **📎 File Attachments**: Multipart file uploads with attachment metadata
- **⚡ Event System**: Message, reaction, and application-command event handling
- **🛠️ Guild Management**: Channel, role, kick, ban, timeout, and member-role wrappers

## Quick Start

```rust
use rustycord::{bot::Bot, gateway::intents};

#[tokio::main]
async fn main() {
    // Create the bot
    let intent = intents::ALL_INTENTS;
    let mut bot = Bot::builder(Some(intent)).await;
    let token = std::env::var("DISCORD_TOKEN")?;
    // Start the bot
    bot.run(token, Some("info".to_string())).await;
}

```

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
rustycord = "0.2.0"
tokio = { version = "1.0", features = ["full"] }
```

## Getting Started

Ready to build your first Discord bot? Check out our [Getting Started Guide](getting-started/installation.md) to learn how to set up your development environment and create your first bot.

## Examples

- [Basic Bot](examples/basic-bot.md) - Simple echo bot
- [Message Handler](examples/message-handler.md) - Custom message handling
- [Embeds](examples/embeds.md) - Rich embed messages
- [Logging](examples/logging.md) - Comprehensive logging setup
- [Restricted Prefix Commands](examples/restricted-prefix-commands.md) - Role-restricted command setup
- [Slash Commands](examples/slash-commands.md) - Application commands with options and restrictions
- [Threads](examples/threads.md) - Create and manage channel threads
- [Webhooks](examples/webhooks.md) - External integration through managed webhooks
- [Message Administration](examples/message-administration.md) - History retrieval and bulk deletion

## Documentation

- [User Guide](user-guide/bot-basics.md) - Learn the fundamentals
- [Slash Commands](user-guide/slash-commands.md) - Register and handle application commands
- [Command Restrictions](user-guide/command-restrictions.md) - User, role, channel, and permission policies
- [Messages and Moderation](user-guide/message-operations.md) - Replies, files, reactions, and guild controls
- [Advanced Messaging](user-guide/advanced-messaging.md) - Threads, history, bulk deletion, and webhooks
- [API Reference](api/client.md) - Complete API documentation
- [Examples](examples/basic-bot.md) - Working code examples

## Community

- [GitHub Issues](https://github.com/iamdhakrey/rustycord/issues) - Bug reports and feature requests
- [Discussions](https://github.com/iamdhakrey/rustycord/discussions) - Community support

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
