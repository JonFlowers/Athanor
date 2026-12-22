# Milestone 4a · Can Athanor observe Codex for Windows?

**Desktop connection unavailable on the tested Windows installation.** Jonathan approved this read-only investigation under revision 2. [SPEC-007 revision 3](../../specs/SPEC-007.md) proposes a separate macOS-first approach.

## Native Windows results

The local Windows thread reported Desktop executable version `159.0.8154.113` and CLI and app-server binary version `0.179.0-alpha.5.1`. The Windows OS build was not recorded.

- The sandbox initially failed to resolve the Codex home directory. The subsequent daemon version query and proxy connection both failed with Windows socket error 10050. The default control socket was absent and the running app-server process had no observed TCP listeners.
- Launch arguments suggested standard input/output. The actual transport remains unconfirmed. No additional server was started and no settings were changed.
- The [app-server protocol](https://developers.openai.com/codex/app-server/) supports loaded thread discovery and status reads. Neither probe established access to the server handling this Desktop thread.
- Codex's own thread tools showed the same thread idle, active during the investigation and idle afterwards. This demonstrates the activity we want to display. Athanor has no verified access to that interface, so the transition does not satisfy 4a.

Show **Unavailable** if a future integration encounters this condition. A zero count would imply successful observation. Revisit 4a when a supported way to attach to the existing Desktop server is identified.

## Linux comparison

- The installed Linux CLI reported 0.172.0-alpha.2. Its help describes a daemon version query, a byte relay to a running control socket and an interactive agents browser.
- The passive daemon version query exited 1 because the default control socket was absent. The CLI also warned that it could not create PATH aliases on the read-only filesystem. No server version or thread count was obtained. We stopped before connecting a proxy or requesting any threads.
- In the upstream Codex source inspected on main, the [daemon client](https://github.com/openai/codex/blob/main/codex-rs/app-server-daemon/src/client.rs) performs a WebSocket handshake over a local socket and initialises the connection. The [proxy](https://github.com/openai/codex/blob/main/codex-rs/cli/src/app_server_proxy.rs) copies bytes. A client using that relay would still need WebSocket framing. The [socket library](https://github.com/openai/codex/blob/main/codex-rs/uds/src/lib.rs) includes Windows support and user-only directory permissions. These source findings do not establish which interface a particular Desktop build exposes.
- [Milestone 0](milestone-0.md) demonstrated idle visibility between clients sharing one Linux server. An independent server missed the thread. An empty list from an unrelated server cannot justify displaying zero Desktop agents.

## Retest after a change in Desktop connectivity

With the app already open on a disposable local checkout, use a normal, non-elevated PowerShell session under the same account. Record Windows and Desktop versions and confirm local execution. From a trusted directory, check the installed CLI before using its passive query.

```powershell
codex --version
codex app-server daemon version --help
codex app-server proxy --help
```

If supported, run `codex app-server daemon version`. Record only the version numbers or a sanitised error category. Stop if the endpoint is absent or its ownership, access restrictions or protocol cannot be verified. Leave app settings unchanged.

A successful query establishes reachability only. Follow the read-only method list and checkout checks in SPEC-007. Verify the same Desktop-created thread appears in `thread/loaded/list` and matches `thread/read` with `includeTurns=false`. Compare its state with the app during an operator-driven turn. Keep identifiers and paths out of the report.

| Native Windows check through an external client | Result |
| --- | --- |
| Same thread idle → working → idle | Unverified |
| Waiting for approval and waiting for input | Both unverified |
| Loss and recovery across an operator-led restart | Unverified |
| Exclusion of another checkout | Unverified |

Require a safe, supported connection and a matching live transition before claiming Windows Desktop support. Until then, treat Desktop activity as unavailable.

## Follow-up · Revision 3 implementation evidence

Jonathan approved the portable assignment view and macOS-first socket integration in revision 3. This supersedes the original pause on implementation. The Windows results above still stand.

- A11 passed on Linux x86_64 with codex-cli 0.172.0-alpha.2. The [smoke test](../../tests/codex_smoke.py) held an ephemeral, read-only thread open on an isolated server. Athanor independently observed the same ID as idle with complete coverage. No model turn was requested.
- The sandboxed CLI rejected its temporary directory. The isolated test ran outside that sandbox. The CLI advertised a symlink, which Athanor rejected. The test passed after supplying the real socket within the private directory. The product retains the symlink check.
- [Synthetic tests](../../tests/agents.py) cover working, waiting, errors, incomplete observations and recovery. Chromium exercised the dashboard at 375 and 1280 CSS pixels. These checks cannot establish real Desktop visibility.
- A14 remains unverified. No native Mac was available. Windows live support remains deferred.
