# Security policy

## Supported versions

Only the `main` branch is supported. There are no release branches, and fixes land on
`main` only.

## Reporting a vulnerability

Please do not report a vulnerability in a public issue, pull request or comment.

Report it privately through GitHub instead: open the **Security** tab of this repository
and choose **Report a vulnerability**, or go straight to
<https://github.com/Pushkal-Gupta/pgchangeling-inflection/security/advisories/new>. If that
form is not
available to you, email support@pgremlin.com.

A useful report says which file or function is affected, how to reproduce the problem
(a short input or script is best), and what an attacker could do with it.

The maintainer will acknowledge the report, work on a fix in private, and credit you in
the fix unless you would rather not be named.

## Scope

The port itself and the adapter in `src/bin/pgchangeling-adapter.rs` are in scope, for
example an input that makes a call hang or exhaust memory, such as a slow regular
expression. Problems in pgremlin or PGoblin themselves go to
support@pgremlin.com.
