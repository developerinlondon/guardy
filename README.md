# Guardy

Fast, secure git hooks in Rust with secret scanning and protected file synchronization.

[📖 Full Documentation](./crates/guardy/README.md) | [📦 crates.io](https://crates.io/crates/guardy)

**Key Features:**
- Multi-threaded secret detection with 40+ built-in patterns
- Repository file synchronization from remote sources
- Git hook support (pre-commit, pre-push, commit-msg, etc.)
- YAML/TOML/JSON configuration support

---

## 📦 Related Libraries

Guardy depends on these independently published Rust libraries from DeepBrain Space:

### [SuperCLI](https://gitlab.com/deepbrain.space/supercli)
Universal CLI output wrapper for consistent styling across command-line tools.

[📦 crates.io](https://crates.io/crates/supercli) | [🔗 GitLab](https://gitlab.com/deepbrain.space/supercli)

### [System Profile](https://gitlab.com/deepbrain.space/system-profile)
Cached system profile information for runtime optimization decisions.

[📦 crates.io](https://crates.io/crates/system-profile) | [🔗 GitLab](https://gitlab.com/deepbrain.space/system-profile)

---

## 🚀 Quick Start

### Installing Guardy

```bash
cargo install guardy
```

### Building from Source

```bash
# Clone the repository
git clone https://gitlab.com/deepbrain.space/guardy
cd guardy

# Build all crates
mise exec -- moon guardy:build
```

## 📋 Repository Structure

```
guardy/
├── crates/
│   └── guardy/           # Git hooks and security scanning
├── .moon/                # Moon workspace configuration
├── .prototools           # Proto toolchain version locks
└── README.md             # This file
```

## 🛠️ Development

### Prerequisites

- Rust 1.88+ (uses 2024 edition)
- [mise](https://mise.jdx.dev/) for tool version management
- [moon](https://moonrepo.dev/) for workspace task management

### Building and Testing

```bash
# Build
mise exec -- moon guardy:build

# Run tests
mise exec -- moon guardy:test

# Lint code
mise exec -- moon guardy:lint

# Format code
mise exec -- moon guardy:format
```

## 📄 License

MIT License - see [LICENSE](LICENSE) file for details.

## 🤝 Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## 📞 Support

- 🐛 [Issues](https://gitlab.com/deepbrain.space/guardy/-/issues)
- 💬 [Discussions](https://gitlab.com/deepbrain.space/guardy/-/issues)
- 📧 Email: nayeem@deepbrain.space
# test
