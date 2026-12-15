# Security and privacy

[简体中文](SECURITY.zh-CN.md) · [Documentation](docs/README.md)

- Local setup needs network access for initial downloads. Check the destination and outgoing content before connecting external models, live streams or avatar services.
- Keep control tokens local. Never publish credentials, full settings, databases, voice samples or unreviewed logs and screenshots. Revoke and replace exposed credentials. Removing a file from tracking leaves earlier commits intact.
- Stop both the desktop and the service before updating. Back up the portable `data/` directory separately. For an older checkout, also copy `config.json` and `memory_db/` outside the repository. Migrate copies and verify the result before switching.
- Test real window input only on a dedicated canvas you control. Read the [binding and stop instructions](docs/NATIVE_DESKTOP.md) first.

## Reporting a problem

For ordinary bugs, include the version, minimal reproduction steps, expected behavior and sanitized error text. For credentials, privacy incidents or vulnerabilities, use private reporting on the repository’s Security page if available. Otherwise open an issue asking only for a private contact. Keep sensitive details out of the issue.
