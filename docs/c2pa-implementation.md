# C2PA implementation

The Rust CLI uses the official `c2pa` crate. `sign` builds and embeds a C2PA manifest with the SDK, writes to a distinct output path, then reopens that output with the SDK. A certificate and matching private key must be supplied by the operator. Trust is reported by the SDK validation state and is not implied by a successful write.

Example:

```sh
cargo run -p provenance-studio -- sign original.jpg disclosed.jpg \
  --certificate signer.pem --private-key signer.key \
  --source-type trained-algorithmic-media
cargo run -p provenance-studio -- verify disclosed.jpg
```

No test certificate is shipped and the web UI does not claim a successful signature. Supported media and embedding depend on the current SDK; run a verification command for the exact output format. Current SDK usage guidance: [c2pa-rs usage](https://github.com/contentauth/c2pa-rs/blob/main/docs/usage.md).
