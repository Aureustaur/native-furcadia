# Security Policy

## Supported Versions

Only the latest release receives security patches.

| Version | Supported |
| ------- | --------- |
| 3.2.x   | Yes       |
| < 3.2   | No        |

## Reporting a Vulnerability

If you discover a security vulnerability in Native Furcadia, do not open a public issue.

Report vulnerabilities privately via [GitHub Security Advisories](https://github.com/Aureustaur/native-furcadia/security/advisories/new).

### High-Priority Surfaces

Native Furcadia connects to game servers, downloads remote dream/patch archives, and stores local configuration. We prioritize reports affecting:

- **Archive and asset parsers**: decompression bombs, path traversal, out-of-bounds reads, or memory exhaustion in `.fox`, `.fsh`, `.map`, `.ds`, `.zip`, or portrait decoders.
- **Network and download boundaries**: unsafe redirects, URL injection, or writes outside the local cache directory.
- **Credential storage**: file permission regressions on `config.ini` (created atomically with `0600` on Unix) or credential exposure in logs.

### Triage Expectations

- Submissions will be acknowledged and triaged as quickly as possible.
- Verified fixes will be published with a release tag and a security advisory before details are made public.
- Please include the affected version, platform, and a minimal reproducer.
