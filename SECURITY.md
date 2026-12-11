# Security Policy

## Supported Versions

This is a reference implementation (v0.1.0). It is **not** production-ready.

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | Research / audit only |

## Reporting a Vulnerability

Please open a private security advisory on the GitHub repository or contact the maintainers via the webxos project channels.

Do **not** open public issues for vulnerabilities that could affect live deployments.

## Cryptographic Notes

- The hybrid RSA-4096-PSS + ML-DSA-65 scheme is specified in WHITEOBER.md.
- The reference Rust code contains **stubs** for the actual signature primitives.
- Always use audited, constant-time implementations before any mainnet use.
- All consensus-critical code must remain free of floating-point arithmetic.
