.PHONY: setup dev build test lint format demo clean
setup:
	cargo fetch --locked
	pnpm install --frozen-lockfile
dev:
	cd apps/web && pnpm dev
build:
	cargo build --workspace --locked
	cd apps/web && pnpm build
test:
	RUSTDOC="$$(rustc --print sysroot)/bin/rustdoc" cargo test --workspace --locked
lint:
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cd apps/web && pnpm exec tsc --noEmit
	cd apps/web && pnpm lint
format:
	cargo fmt --all
demo:
	cd apps/web && pnpm dev
clean:
	cargo clean
	rm -rf apps/web/.next apps/web/out
