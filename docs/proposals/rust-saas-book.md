# Proposal: a book on building an AI transcription service in Rust

Status: idea, December 14, 2026. No title, no start date and no decisions beyond the section below. The plan is to finish *Building Systems with Rust* first.

## The idea

The reader builds one product from start to finish: a service that turns recordings into text, then makes that text useful with search, summaries and questions.

**From Shayne:**
- An AI-enabled SaaS built around speech-to-text, or something similar
- A backend in Rust with a PostgreSQL database
- A CLI or TUI for people who prefer the terminal, and a web portal for people who prefer web apps
- OAuth support
- Text-to-speech as well as speech-to-text, with transcription as the core

Everything else here is a suggestion to accept, change or drop.

## Who it's for

Developers who know Rust's basics and want to build and run a real service. It can follow *Building Systems with Rust*, which teaches ownership, traits, error handling and async. It should also work for readers who learned those elsewhere.

| | *Building Systems with Rust* | This book |
|---|---|---|
| Goal | Understand and build what's under an application | Ship and run a service |
| Databases | Build a storage engine, write to SQLite | Use PostgreSQL well |
| Networking | Sockets, a TCP protocol, how async works | HTTP APIs, sign-in, background jobs |
| Ends with | An MCP server | A deployed product |

**What would make it different.** *Zero To Production In Rust* by Luca Palmieri already teaches backend Rust by building an email newsletter API [1]. This book's angle would be one Rust core with several front ends, AI features, and explanations of what happens underneath, such as what a connection pool or a transaction really does.

## Why transcription works as the project

| Feature | What it teaches |
|---|---|
| Uploading recordings | Streaming, resumable uploads, object storage |
| Slow transcription | Job queues, retries, progress updates. PostgreSQL can be the first queue, using `SKIP LOCKED` [2] |
| Speech-to-text | Calling models, handling failures, controlling cost |
| Summaries and questions | Prompts, structured output, testing results that vary |
| Finding things | Full-text search in PostgreSQL [3], and semantic search with `pgvector` [4] |
| Teams and customers | Permissions, and keeping customers' data apart with row-level security [5] |
| Usage limits | Metering and billing by the minute |
| Live transcription | Streaming audio in and text out |
| Text-to-speech | Adding a second kind of job without a rewrite |

## Shape of the product

```mermaid
flowchart LR
    CLI["CLI and TUI"] --> API["Rust API"]
    Web["Web portal"] --> API
    API --> DB["PostgreSQL: data, jobs, search"]
    API --> Files["Object storage: audio"]
    DB --> Worker["Rust worker"]
    Worker --> Files
    Worker --> STT["Speech-to-text: hosted or local"]
    Worker --> LLM["Language model"]
    Worker --> TTS["Text-to-speech: hosted or local"]
```

Speech-to-text sits behind a trait with two implementations: a hosted service and a local model. Whisper is a candidate for the local one. Its code and weights are MIT licensed [6], and `whisper.cpp` runs it without Python [7]. Readers could then finish most of the book without paying for an API.

### Text-to-speech

One later chapter turns text back into audio, starting with spoken summaries: a long meeting becomes a few minutes of listening. It reuses the job queue, storage, usage limits and the same trait pattern, so it tests whether the design holds up. Translated audio and listening to full transcripts are possible extensions.

Voice cloning is out of scope, because copying a real person's voice raises consent and fraud problems that need far more than a chapter. The service uses stock voices only, and tells listeners that the audio is generated.

## Signing in

Each front end needs its own approach:

| Front end | Approach |
|---|---|
| Web portal | Authorization code flow with PKCE. The backend keeps the tokens, and the browser gets a session cookie |
| CLI and TUI | The user's own browser, with the reply caught on a local port [8], also with PKCE [9] |
| CLI with no browser, such as over SSH | Device flow: enter a short code on another device [10] |
| Scripts and CI | API keys or service tokens |

"OAuth" covers three jobs. Suggested scope for each:

1. **Sign in with Google, GitHub or Microsoft: cover fully.** Where a provider supports it, this uses OpenID Connect, an identity layer on top of OAuth 2.0 [11].
2. **Connect to other services: one example,** such as importing recordings from cloud storage. It includes storing refresh tokens safely.
3. **Let other apps in: use an existing identity server.** Keycloak is a candidate, can run locally and supports the device flow [12]. This would be needed for a remote MCP server that lets Claude search transcripts, since MCP's authorization for HTTP is based on OAuth 2.1 [13].

The book explains the protocols step by step, but uses established libraries for tokens and cryptography.

## Possible outline

1. **A working slice:** upload a file from the CLI, transcribe it, read the result
2. **The data:** schema, queries, transactions, pools, migrations, testing against a real database
3. **The work:** uploads, storage, job queue, retries, progress
4. **The people:** sign-in, sessions, teams, permissions, separate customer data
5. **The AI:** summaries, questions, search, cost, testing quality, then text-to-speech for spoken summaries
6. **The front ends:** web portal, then a TUI for live transcription
7. **The business:** usage limits, billing, privacy
8. **Running it:** deployment, monitoring, backups, upgrades

## Risks

- **Size.** This could become three books. The backend is the subject, and the front ends should stay thin.
- **Aging.** Models, prices and AI APIs change quickly. Keep provider details in one place, and teach what lasts.
- **Privacy.** Recordings contain other people's voices. Consent, retention and deletion need a real place in the book, with laws checked against primary sources.
- **Cost to readers.** Every chapter should have a free or local path.
- **Security mistakes get copied.** Sign-in and data separation code needs extra review and tests.

## Open questions

1. **Web portal:** server-rendered from Rust with a little JavaScript (suggested, since it keeps attention on the backend), all Rust with Leptos or Dioxus, or TypeScript and React?
2. **CLI and TUI:** both, or the CLI only? Suggested: CLI first, with one TUI chapter on live transcription.
3. **Live transcription:** core feature or optional chapter?
4. **Local models:** are they good and fast enough on an ordinary laptop, for both speech-to-text and text-to-speech? No text-to-speech model has been chosen yet. Needs a test, and a license check.
5. **Identity server:** Keycloak, something lighter, or none until remote MCP access is added?
6. **Billing:** a real payment provider in test mode, or metering only?
7. **The service itself:** a teaching project, or something to launch?
8. **Title.**

## Before committing to it

1. Finish *Building Systems with Rust*, and see what async and database material Chapters 23 and 24 leave over.
2. Read *Zero To Production In Rust*, and check for newer books in the same area.
3. Build the working slice from part 1 of the outline. It tests the local model, the job queue and the trait before any writing.

## Sources

Opened on December 14, 2026. Anything above without a number is a suggestion or general knowledge, and needs a source before it goes in a book.

1. [Zero To Production In Rust](https://www.zero2prod.com/)
2. [PostgreSQL: SELECT](https://www.postgresql.org/docs/current/sql-select.html)
3. [PostgreSQL: Full Text Search](https://www.postgresql.org/docs/current/textsearch-intro.html)
4. [pgvector](https://github.com/pgvector/pgvector)
5. [PostgreSQL: Row Security Policies](https://www.postgresql.org/docs/current/ddl-rowsecurity.html)
6. [Whisper](https://github.com/openai/whisper)
7. [whisper.cpp](https://github.com/ggml-org/whisper.cpp)
8. [RFC 8252: OAuth 2.0 for Native Apps](https://www.rfc-editor.org/rfc/rfc8252.html)
9. [RFC 9700: Best Current Practice for OAuth 2.0 Security](https://www.rfc-editor.org/rfc/rfc9700.html)
10. [RFC 8628: OAuth 2.0 Device Authorization Grant](https://www.rfc-editor.org/rfc/rfc8628.html)
11. [OpenID Connect Core 1.0](https://openid.net/specs/openid-connect-core-1_0.html)
12. [Keycloak Server Administration Guide](https://www.keycloak.org/docs/latest/server_admin/index.html)
13. [MCP specification: Authorization, version 2026-07-28](https://modelcontextprotocol.io/specification/2026-07-28/basic/authorization)
