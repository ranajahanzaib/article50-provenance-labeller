# Local publication package

The `publish` CLI command creates a ZIP from an already signed media file and a separately generated assessment. It refuses to overwrite an existing archive, rejects invalid C2PA validation, and only accepts `PUBLISH` or `PUBLISH_WITH_LABEL` assessments. A non-empty disclosure is required. It never uploads to a publishing platform.

```sh
cargo run -p provenance-studio -- keys-generate --private-key audit.key --public-key audit.pub
cargo run -p provenance-studio -- publish asset.signed.jpg assessment.json package.zip \
  --channel youtube --disclosure "Created with AI" --audit-private-key audit.key
```

The archive includes the media, SDK-returned manifest JSON, verification state, assessment, one channel disclosure text file, an audit receipt and Ed25519 signature, the corresponding public key, SHA-256 checksums and a package README. The receipt covers the packaged media and assessment hashes and records the C2PA SDK state and channel. It does not claim that a native YouTube, TikTok or website disclosure control has been completed.

Extract the receipt and verify its signature:

```sh
cargo run -p provenance-studio -- audit-verify audit/receipt.json audit/receipt.sig audit/public-key.bin
```

To sign a standalone receipt, write its signature to a new file:

```sh
cargo run -p provenance-studio -- audit-sign receipt.json \
  --private-key audit.key --signature receipt.sig
```

This proves that the receipt bytes match the signature for the supplied key. It does not establish who controls that key. Validate the key through a separate trusted channel before relying on signer identity. The audit key is distinct from the C2PA media signing key. `keys-generate` writes a raw 32-byte private key with owner-only permissions on Unix systems; protect and back it up securely.

Append and verify local JSONL audit events:

```sh
cargo run -p provenance-studio -- audit-append audit/events.jsonl \
  --event-type media_imported --asset-id asset-123 --operation-id import-123
cargo run -p provenance-studio -- audit-verify-ledger audit/events.jsonl
```

Each event hashes its deterministic serialized fields and links to the prior event hash. The verifier detects edited, reordered, or removed events within the chain. The ledger is a local file and has no external anchor, so an operator able to replace the whole file can rewrite the chain.

## Limitations

- The command accepts media already signed with the C2PA CLI. It does not make the assessment and media fingerprint one transaction.
- The local ledger detects chain tampering but is not externally anchored and cannot detect wholesale history replacement.
- The ZIP is a portable package, not an atomic publication authorization. Review its checklist and finish native platform controls manually.
- C2PA `Valid` means the SDK validated the credential; it does not mean the signer is publicly trusted. Trust appears separately in the verification file.
