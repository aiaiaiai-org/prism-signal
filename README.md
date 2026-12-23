# prism-signal

Prism Signal is the signal-intelligence boundary of the Prism ecosystem: it normalizes incoming evidence, places it on a deterministic geographic grid, fuses it into explicit assessments, and hands those assessments to the hub for delivery.

**evidence in → cells → assessment out → feedback back in**

Prism Signal normalizes evidence and assesses it; it is not the Prism orchestrator.

## What Prism Signal owns

- `SignalObservation` — one normalized piece of evidence with source, time, geometry, and provenance;
- geographic cell derivation and polygon covering on the H3 grid profile defined by `0x1`;
- deterministic fusion of an observation window into a `SignalAssessment`;
- assessment lifecycle: issue, supersede, expire, retract;
- source adapters behind one stable port;
- the versioned `prism-signal.v1` JSON/NDJSON protocol.

Prism Signal does not own accounts, identities, subscriptions, scheduling, persistence, delivery transports, broadcast authentication, client UI, infrastructure, or ai generation. Those stay with `prism-hub`, `prism-porter`, `prism-bot`, `0x1`, and `prism-ai`.

## Ecosystem role: ingress normalization (target)

The [canonical Prism ecosystem contract](https://github.com/aiaiaiai-org/prism/blob/master/docs/ecosystem.md)
separates Hub's authenticated listener and service relay from Signal's
normalization boundary.

- External observations retain source, time and provenance.
- Explicit client actions carry request identity, authenticated actor context
  and operation intent; they are not geographic observations.
- Hub authenticates incoming context, invokes Signal (library or subprocess),
  authorizes normalized actions and orchestrates downstream work. Signal
  returns typed results to Hub, never authorizes, routes or publishes.
- Authenticated `hub.v1` service relays and signed AIS events go directly
  to Hub; when a relay carries a new Prism observation/action, Hub invokes
  Signal for that input. Mail keeps source adapters; Hub invokes Signal when
  admitting its resulting observation.
- Porter returns presentation to Hub and Publish performs provider delivery,
  including channel replies. Synchronous interface results remain responses.

The target flow is:

```mermaid
flowchart LR
    Sources["Sources and clients"] --> Listener["Hub authenticated ingress"]
    Listener --> Signal["prism-signal"]
    Signal --> Hub["prism-hub"]
    AIS["4x-ais"] -->|signed grants| Hub
    Service["Family service"] <-->|hub.v1| Hub
    Hub <--> Porter["prism-porter"]
    Hub <--> AI["prism-ai"]
    Hub <--> Publish["prism-publish"]
    Publish --> Providers["Provider APIs"]
```

Signal remains stateless; Hub supplies and retains the observation window.
Source reads may use focused adapters directed by Hub; no sibling calls are
allowed. Hub continues to own scheduling and the observation window. Its current
`prism-signal-collect` and `prism-signal-runtime` process invocation is
compatible with the target; exact action envelopes, proof/replay rules and
listener routes are not yet implemented. Existing Telegram delivery remains transitional. The 0x1 broadcast bridge remains
separate and must preserve its independently owned contract.

## Documentation

| Document | Purpose |
| --- | --- |
| [`architecture`](docs/architecture.md) | Ownership, dependency direction, fusion, assessment lifecycle |
| [`geo cells`](docs/geo-cells.md) | H3 profile, polygon covering, cell fan-out without a subscriber registry |
| [`two-way flows`](docs/flows.md) | Inbound evidence, outbound assessments, feedback, and the `0x1` bridge |
| [`Telegram source`](docs/sources/telegram.md) | Public channel preview adapter and the collector |
| [`normalization`](docs/normalization.md) | Post text to hazard readings, place roles, the gazetteer, measured coverage |
| [`fusion`](docs/fusion.md) | Assessments, lifecycle, the narrow retraction rule, measured results |
| [`two readers`](docs/readers.md) | `observe` and `normalize` compared on the same posts |
| [`air-threat relay`](docs/air-alerts.md) | The first product: relay one channel's hazard reports by location; owners, gaps, open decisions |
| [`protocol`](docs/protocol.md) | `prism-signal.v1` draft |
| [`ecosystem`](docs/ecosystem.md) | Proposed rows for `prism/docs/ecosystem.md` and the dependency rules |
| [`implementation status`](docs/status.md) | What exists now (nothing) and what is open |
| [`roadmap`](docs/roadmap.md) | Evidence-driven implementation order |

## Workspace

| Package | Owns |
| --- | --- |
| `prism-signal-core` | Source-neutral evidence and located observation values |
| `prism-signal-geo` | Deterministic, bounded H3 covers of observation geometry |
| `prism-signal-observe` | Rule-based channel text to located observations, with a gazetteer |
| `prism-signal-source` | Evidence source port |
| `prism-signal-source-telegram` | Telegram public channel preview adapter |
| `prism-signal-bridge` | Readings into `SignalObservation`s, with roles and footprints |
| `prism-signal-fusion` | Observations into assessments with a lifecycle |
| `prism-signal-protocol`, `prism-signal-runtime` | The `prism-signal.v1` wire and its stateless process |
| `prism-signal-normalize` | Hazard readings from post text: kind, phase, and located places with roles |
| `prism-signal-collect` | NDJSON collector CLI |

```bash
cargo run -p prism-signal-collect -- telegram vanek_nikolaev backfill > vanek.ndjson
cargo run -p prism-signal-normalize -- --actionable < vanek.ndjson
```

## Status

Evidence collection from Telegram public channels, normalization of its text into hazard readings with located places (`prism-signal-normalize`) and into located observations (`prism-signal-observe`), and H3 covers of geometry. Fusion and the protocol are still design. No license file exists yet. The intended license is Apache-2.0 to match `prism`; this is a proposal until the repository policy is added.

The bundled gazetteer `crates/prism-signal-observe/data/gazetteer-ua.tsv` is derived from [GeoNames](https://www.geonames.org) data, licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Region cells `crates/prism-signal-bridge/data/regions.v1.json` are derived from the [OCHA COD-AB Ukraine](https://data.humdata.org/dataset/cod-ab-ukr) boundaries, source: State Scientific Production Enterprise "Kartographia", licensed [CC BY-IGO 3.0](https://creativecommons.org/licenses/by/3.0/igo/legalcode).

<!-- © 2026 aiaiaiai · aiaiaiai.org -->
