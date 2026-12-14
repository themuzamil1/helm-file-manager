# Security policy

## Reporting a vulnerability

Please do **not** open a public issue for security problems.

Use GitHub's private reporting: **Security → Report a vulnerability** on this repository. If the problem is also in the original Atlas, report it to [the Atlas project](https://github.com/neondeex/atlas-filemanager/security) too.

Include the Helm version, your Windows version, and steps to reproduce. Helm is a hobby project, so there is no promised response time.

## Supported versions

Helm is alpha software. Only the latest `helm` branch receives fixes.

## Scope

In scope: the Helm application, its extension host and sandbox, file operations, archive and preview handling, license activation, and the update mechanism.
Out of scope: vulnerabilities in third-party software we do not ship, and social-engineering attacks.
