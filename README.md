# Provenance Studio

**Publish with proof.** A local-first authoring workspace for EU AI Act Article 50 media disclosure, C2PA signing, and verifiable publication packaging.

Provenance Studio combines a local-first Next.js browser workspace for image labeling and quick Article 50 screening with a Rust CLI (`provenance-studio`) powered by the official `c2pa` SDK for C2PA manifest signing, verification, Ed25519-signed audit receipts, hash-chained local ledgers, and portable publication ZIP packages.

![Provenance Studio publishing command center](docs/screenshots/overview.png)

## Why Provenance Studio

Preparing AI-generated or AI-manipulated media for publication requires tracking multiple independent obligations: Article 50(2) provider machine-readable marking, Article 50(4) deployer deepfake disclosures, cryptographic C2PA provenance manifests, and reproducible audit trails. Provenance Studio keeps media and keys on your device while separating each step clearly so no single check is misrepresented as complete legal or identity certification.

## Key Features

- **Local-first browser workspace (`apps/web`)**: Import images locally without uploading bytes, track asset readiness, run client-side Article 50 screening (`PUBLISH`, `PUBLISH_WITH_LABEL`, `HOLD_MISSING_DISCLOSURE`), export structured JSON assessments, and export disclosed PNG copies with burned-in disclosure banners.
- **Official C2PA SDK CLI (`crates/cli`)**: Sign media (`sign`) with ES256/ES384/PS256/Ed25519 certificates and IPTC digital source types (`digital-capture`, `trained-algorithmic-media`, `composite-with-trained-algorithmic-media`), verify manifests (`verify`), and inspect full C2PA JSON (`inspect`).
- **Article 50 policy evaluator (`crates/core`)**: Evaluate structured JSON declarations against the `eu-ai-act-article-50-2026-07-27` ruleset, including the Article 111(4) legacy provider transition cutoff.
- **Portable publication packages & audit trail**: Bundle signed media, C2PA manifest/verification JSON, assessment report, channel disclosure text (`web`, `youtube`, `tiktok`), SHA-256 checksums, and an Ed25519-signed audit receipt (`publish`, `keys-generate`, `audit-sign`, `audit-verify`), plus a hash-chained JSONL event ledger (`audit-append`, `audit-verify-ledger`).

## Screenshots & CLI Demonstration

### Article 50 Screening & Disclosure Export

Interactive screening updates the verdict in real time based on AI use classification, operator role (`Deployer`, `Provider`, `Both`), realistic deepfake context, and disclosure/marking readiness, with one-click JSON assessment and disclosed PNG export.

![Article 50 screening and disclosure export](docs/screenshots/article50-assessment.png)

### Rust CLI Workflow (`provenance-studio`)

End-to-end CLI execution: evaluating `examples/declaration.json`, embedding a C2PA manifest into a PNG, assembling a signed publication ZIP package, and verifying the extracted Ed25519 audit receipt.

![Provenance Studio CLI workflow](docs/screenshots/cli-workflow.png)

## Installation & Quick Start

**Requirements:** Rust 1.96 or later, Node.js 22 or later, and pnpm 10 or later. No environment variables or cloud account are required.

```sh
make setup
make dev
```

Open `http://localhost:3000`. The browser workflow keeps imported media on the device and exports a separate PNG for image labels. It does not sign files.

## CLI Usage

### 1. Screen a declaration and fingerprint an asset

```sh
cargo run -p provenance-studio -- assess examples/declaration.json
cargo run -p provenance-studio -- hash source.jpg
```

See [`docs/article-50-policy.md`](docs/article-50-policy.md) for the declaration schema and policy snapshot details.

### 2. Sign, verify, and inspect C2PA credentials

Originals are never overwritten by the signing command. Provide a compatible certificate chain and private key:

```sh
cargo run -p provenance-studio -- sign source.jpg output.jpg \
  --certificate signer.pem --private-key signer.key \
  --source-type trained-algorithmic-media
cargo run -p provenance-studio -- verify output.jpg
cargo run -p provenance-studio -- inspect output.jpg
```

### 3. Package a signed asset with an audit receipt

Create a separate local Ed25519 audit keypair and package a signed asset. The assessment JSON must have a `PUBLISH` or `PUBLISH_WITH_LABEL` verdict. Keep the private key offline and do not treat the packaged public key as a trusted identity until you have verified it through a separate trusted channel.

```sh
cargo run -p provenance-studio -- keys-generate --private-key audit.key --public-key audit.pub
cargo run -p provenance-studio -- publish output.jpg assessment.json package.zip \
  --channel web --disclosure "AI-generated image" --audit-private-key audit.key
```

The package contains the signed media, C2PA manifest JSON, SDK validation state, assessment, selected-channel disclosure text, signed receipt, public key, checksums, and a README. Platform disclosure still requires a manual action. Verify an extracted receipt with `audit-verify receipt.json receipt.sig public-key.bin`. See [`docs/publication-package.md`](docs/publication-package.md).

## Architecture

| Path | Purpose |
| --- | --- |
| `crates/core` | Rust library (`provenance-core`) implementing the Article 50 policy evaluator and SHA-256 helper |
| `crates/cli` | Rust binary (`provenance-studio`) for C2PA signing/verification, Ed25519 audit receipts, hash-chained JSONL ledgers, and ZIP packaging |
| `apps/web` | Static-exportable Next.js 16 + React 19 local workspace UI |
| `examples/` | Sample declaration JSON (`examples/declaration.json`) |
| `docs/` | Policy snapshot, C2PA implementation notes, publication package spec, and showcase screenshots |

## Development Commands

```sh
make build   # Build Rust workspace and Next.js static export
make test    # Run Rust workspace unit and doc tests
make lint    # Run cargo clippy (-D warnings), tsc --noEmit, and eslint
make format  # Format Rust code with cargo fmt
```

Detailed technical boundaries are documented in [`docs/c2pa-implementation.md`](docs/c2pa-implementation.md).

## Scope and Limitations

- The policy engine covers a narrow Article 50(2)/(4) subset; it is not a legal certification service.
- The browser's quick Article 50 screening is a simplified client-side flow. It does not call the Rust policy evaluator, and assessments are not persisted or cryptographically signed.
- The CLI packages an already C2PA-signed asset with a separately prepared assessment; media transformation, assessment, labeling, and signing remain separate steps. Its receipt is signed and a local JSONL event chain can be verified, but history is not externally anchored.
- The browser label exporter supports images. It does not render labels into video or audio, or process batches.
- No signal-level watermark is embedded or verified. The UI does not claim SynthID support.
- A successful C2PA signing operation does not establish a trusted signer identity.
- Example asset rows are illustrative and are labeled as demonstration data.

## Community

See the [contributing guide](CONTRIBUTING.md) and [Code of Conduct](CODE_OF_CONDUCT.md). Report security issues through the private process in [SECURITY.md](.github/SECURITY.md).

## License & Custom Work

[![Hire me](https://img.shields.io/badge/Open%20to%20work-work%40withrana.com-brightgreen)](mailto:work@withrana.com) [![LinkedIn](https://img.shields.io/badge/LinkedIn-workwithrana-0A66C2?style=flat&logo=linkedin&logoColor=white)](https://www.linkedin.com/in/workwithrana)
[![Upwork](https://img.shields.io/badge/Upwork-Hire%20Me-14A800?style=flat&logo=upwork&logoColor=white)](https://www.upwork.com/freelancers/~01bbcf6edb91a8df5f)
[![Contra](https://img.shields.io/badge/Contra-Hire%20Me-000000?style=flat)](https://contra.com/ranajahanzaib/)

**License:** MIT, see [LICENSE](LICENSE). Free for personal, academic, and commercial use.

**Author:** Rana Jahanzaib

**Need this built for your stack?** Email me what you're working on: work@withrana.com
