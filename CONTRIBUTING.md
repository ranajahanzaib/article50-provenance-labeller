# Contributing

Contributions are welcome. Open an issue to discuss substantial changes, then submit a pull request with a focused description and relevant verification results.

## Development setup

Install Rust, Node.js 22 or later, pnpm 10 or later, and Git. Then run:

```sh
git clone https://github.com/ranajahanzaib/article50-provenance-labeller.git
cd article50-provenance-labeller
make setup
```

Create a feature branch, make the change, and run the checks that apply:

```sh
make format
make test
make lint
make build
```

The web app uses a checked-in pnpm lockfile. Rust workspace dependencies are locked in `Cargo.lock`; use `--locked` for reproducible builds.

## Pull requests

- Keep each change focused and describe user-visible effects.
- Add or update automated tests for behavior changes.
- Update documentation when commands, configuration, or supported workflows change.
- Never include signing keys, credentials, private media, or generated build output.
- Include the commands you ran and note any checks that could not run.

Use the pull request template to link related issues and summarize verification.
