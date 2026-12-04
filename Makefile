# RustyCord Makefile

.PHONY: help build test check clean release release-patch release-minor release-major release-pre release-dry docs docs-strict docs-clean deploy-docs serve-docs

# Default target
help:
	@echo "🦀 RustyCord Development Commands"
	@echo ""
	@echo "Development:"
	@echo "  build         Build the project"
	@echo "  test          Run tests"
	@echo "  check         Run cargo check"
	@echo "  clean         Clean build artifacts"
	@echo ""
	@echo "Documentation:"
	@echo "  docs          Build documentation with Zensical"
	@echo "  docs-strict   Build documentation in strict mode"
	@echo "  docs-clean    Clean generated documentation artifacts"
	@echo "  deploy-docs   Build and deploy documentation to gh-pages"
	@echo "  serve-docs    Serve documentation locally"
	@echo ""
	@echo "Release:"
	@echo "  release-dry   Dry run patch release"
	@echo "  release-patch Patch release (0.1.0 → 0.1.1)"
	@echo "  release-minor Minor release (0.1.0 → 0.2.0)"
	@echo "  release-major Major release (0.1.0 → 1.0.0)"
	@echo "  release-pre   Prerelease (0.1.0 → 0.1.1-alpha.1)"
	@echo ""

# Development commands
build:
	cargo build

test:
	cargo test

check:
	cargo check

clean:
	cargo clean

# Documentation commands
docs:
	zensical build --clean

docs-strict:
	zensical build --clean --strict

docs-clean:
	rm -rf site .cache

serve-docs:
	zensical serve

deploy-docs: docs-strict
	@echo "🚀 Deploying documentation to gh-pages..."
	@rm -rf .gh-pages-tmp
	@git worktree prune
	@git fetch origin +refs/heads/gh-pages:refs/remotes/origin/gh-pages
	@git worktree add --detach .gh-pages-tmp origin/gh-pages
	@trap 'git worktree remove --force .gh-pages-tmp >/dev/null 2>&1 || rm -rf .gh-pages-tmp' EXIT; \
	find .gh-pages-tmp -mindepth 1 -maxdepth 1 ! -name .git -exec rm -rf {} + && \
	cp -R site/. .gh-pages-tmp/ && \
	touch .gh-pages-tmp/.nojekyll && \
	git -C .gh-pages-tmp add -A && \
	if git -C .gh-pages-tmp diff --cached --quiet; then \
		echo "ℹ️  No documentation changes to deploy."; \
	else \
		git -C .gh-pages-tmp commit -m "Deployed $$(git rev-parse --short HEAD) with Zensical" && \
		git -C .gh-pages-tmp push origin HEAD:gh-pages; \
	fi

# Release commands
release-dry:
	@echo "🧪 Running dry release (patch)..."
	./scripts/release.sh patch --dry-run

release-patch:
	@echo "🚀 Starting patch release..."
	./scripts/release.sh patch

release-minor:
	@echo "🚀 Starting minor release..."
	./scripts/release.sh minor

release-major:
	@echo "🚀 Starting major release..."
	./scripts/release.sh major

release-pre:
	@echo "🚀 Starting prerelease..."
	./scripts/release.sh prerelease

# Aliases
release: release-patch
