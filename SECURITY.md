# Security Policy

## Supported Versions

The project currently supports the latest version on the `main` branch.

## Reporting Security Issues

Do not disclose vulnerability details, tokens, log secrets, or exploitable steps in public issues.

Recommended reporting paths:

1. Use GitHub private vulnerability reporting.
2. If the repository has not enabled that feature, contact the maintainer through the maintainer's GitHub profile.
3. If a public issue is the only available channel, describe only the impact scope and omit exploit details or sensitive information.

Include as much of the following as safely possible:

- Affected version or commit hash
- macOS version
- Impact scope
- Reproduction conditions
- Redacted logs that do not expose sensitive data

## Token handling

Store GitHub tokens only in macOS Keychain. Writing tokens to SQLite, JSON archives, logs, crash reports, screenshots or plain files is a security defect.

The app uses a non-synchronizing Keychain item. If the app finds a token in another StarMagpie Keychain entry during initial sign-in, it validates it with GitHub before saving it. The app only writes to and deletes its own entry.

Keep authentication headers out of avatar requests, README subresources and links. Content JavaScript is disabled in the WebKit preview. Treat exported archives as private and use synthetic records in bug reports and tests.
