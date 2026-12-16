# Security

## Reporting a vulnerability

Report a vulnerability privately, by email to umberto.gotti@umbertogotti.dev, rather than in a public issue.

## Supported versions

Fixes go into the latest release only.

## Dependencies

`just stage2` runs cargo-deny against the RustSec advisory database. An advisory that is accepted is listed in
`deny.toml` with its reason (ADR-0015).

## Signed commits and releases

All commits and releases are GPG signed.

- **Key ID:** `5729DA194B0929542BF79074C2A11DED229A1E51`
- **Fingerprint:** `5729 DA19 4B09 2954 2BF7 9074 C2A1 1DED 229A 1E51`
