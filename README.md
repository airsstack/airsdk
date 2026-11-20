# airsdk

**Thin, provider-specific Rust SDKs for the services an agentic software factory talks to: model
providers first, cloud and infrastructure providers later.**

> **Status: planned.** There is no code here yet. The SDKs below still live in their current repos
> until they move.

Each SDK is its own crate, named `airsdk-<provider>`. Pick only the providers you use; no crate
depends on another.

| Crate | Provider | Status | Today |
|---|---|---|---|
| `airsdk-claude` | Anthropic Claude: the Messages API, and an Agent SDK client that drives the `claude` CLI | Moving here | [`airsclaude`](https://github.com/airsstack/claudestacks/tree/main/crates/airsclaude) 0.2.0 on crates.io |
| `airsdk-openrouter` | OpenRouter: one client, many models | Moving here | [`openrouter-rs`](https://github.com/airsstack/openrouter-rs) (unpublished) |
| `airsdk-<next>` | The next provider real work needs | Planned | — |

```text
airsdk/
├─ crates/
│  ├─ airsdk-claude/       Messages API · Agent SDK (drives `claude`)
│  ├─ airsdk-openrouter/   chat · models
│  └─ airsdk-<next>/       added when real work needs it
└─ book/                   one guide per SDK
```

## What an airsdk crate is, and isn't

| Is | Isn't |
|---|---|
| A typed client for one provider's API | An agent framework, router, or "one API for every model" layer |
| Async, with explicit configuration and errors | Something that reads keys or settings you didn't pass it |
| Added when real work needs that provider | A wrapper around a provider that already has a maintained Rust SDK |

Where a provider already has a maintained Rust SDK (AWS, for example), airsstack integrates with it
instead of writing another one.

## Moving the existing SDKs

crates.io can't rename a crate, so each move publishes under the new name first:

```text
airsclaude    ──► publish airsdk-claude ──► deprecate or delete airsclaude
openrouter-rs ──► publish airsdk-openrouter (the openrouter-rs name on crates.io belongs to someone else)
```

The old repositories are archived, never deleted.

## Part of airsstack

airsdk belongs to the [airsstack](https://github.com/airsstack) organization's "build agentic
software" lane. airsstack doesn't build an agent framework; these SDKs are parts that frameworks
and tools can use.

## License

Apache-2.0. Contributions are accepted under the DCO.
