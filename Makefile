.PHONY: help install sure
.DEFAULT_GOAL := sure

help:  ## Show this help message
	@echo "Guardy Development Setup"
	@echo ""
	@echo "Available targets:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'
	@echo ""
	@echo "After installation, use 'mise' commands for all development tasks:"
	@echo "  mise tasks          - List all available tasks"
	@echo "  mise install        - Install all project tools"
	@echo "  mise run test       - Run tests"
	@echo "  mise run build      - Build Docker image"

install:  ## Install Mise
	@if command -v mise >/dev/null 2>&1; then \
		echo "✓ Mise already installed: $$(mise --version)"; \
	else \
		echo "Installing Mise..."; \
		curl https://mise.run | sh; \
		echo ""; \
		echo "✓ Mise installed!"; \
		echo ""; \
		echo "⚠️  Restart your shell (run: exec bash) and run 'make sure' again"; \
	fi

sure: install  ## Ensure everything is set up (recommended)
	@echo ""
	@echo "Installing all project tools..."
	@mise install
	@echo ""
	@echo "Running setup..."
	@mise run setup
	@echo ""
	@echo "✅ All set! You're ready to develop."
	@echo ""
	@echo "Common commands:"
	@echo "  mise run test       - Run tests"
	@echo "  mise run lint       - Run linting"
	@echo "  mise run format     - Format code"
	@echo "  mise tasks          - List all available tasks"