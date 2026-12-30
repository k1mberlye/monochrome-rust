# Architecture notes

## Current request path

`axum` accepts a local GET request, validates the relative path, and builds a destination URL only from a configured upstream origin. The gateway rotates the first upstream candidate between requests and retries rate-limit/server/network failures against the remaining configured origins.

Small successful JSON responses can be stored in a bounded in-memory TTL cache. Cache entries are evicted when expired and the least recently touched entry is removed at capacity. Requests carrying `Range`, and paths containing `/stream` or `/download`, bypass the cache. Non-JSON bodies are forwarded as a stream.

## Deliberate constraints

- No user-controlled upstream host or arbitrary proxy URL.
- Loopback bind by default.
- No full-body buffering for streaming responses.
- Only GET is exposed in this first phase.
- No credentials or API keys are embedded in source.
- Cache is process-local and is not a persistence layer.

## Known next steps

The current route contract is intentionally generic because the upstream's full route inventory and authentication rules have not yet been ported. Before enabling this gateway as a public service, add endpoint allowlisting, request/response contract tests, auth handling, rate limiting, observability and deployment hardening. Confirm which upstream endpoints permit third-party/self-hosted clients; the upstream README documents official-instance restrictions for some streaming behavior.
