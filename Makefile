.PHONY: build release-macos clean

build:
	cargo build --release

release-macos: build
	@echo "Building macOS universal binary..."
	./scripts/build_macos_universal.sh

clean:
	cargo clean
	rm -rf dist
