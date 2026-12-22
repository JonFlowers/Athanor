# Athanor coordination workspace

Develop this site here, alongside the Rust CLI. `apps/coordination/` is the development source of truth once this PR is merged. Review site changes through Athanor pull requests.

Imported from Sites source commit `15a8c19f6f8cef2f07060bd7460911ee29983153` on 20 December 2026. The import retains the existing application, dependencies, migrations and runtime support. It adds development commands and documentation; it does not introduce live GitHub syncing.

## Requirements and quick start

Use Node.js 22.18+ (Node 24 LTS is also suitable) and npm. Rust commands continue to run from the repository root. Site commands run from this directory in Bash or PowerShell:

```text
cd apps/coordination
npm ci
npm test
npm run typecheck
npm run build
npm run db:migrate:local
npm run dev
```

Open the loopback URL printed by the development server (normally `http://localhost:5173`). Visit `/signin-with-chatgpt?return_to=/` on that local URL to use the starter's local test identity. This mock identity is for loopback development only and is excluded from production. Do not expose the development server as a public service. For a cloud development workspace, use a private authenticated port tunnel; loopback sign-in is not simulated for arbitrary forwarded hostnames.

`db:migrate:local` applies pending SQL files from `drizzle/` using Wrangler's local migration ledger. Build first so `dist/server/wrangler.json` exists. Local data is stored under `.wrangler/state/`; it is separate from production. Do not copy production records into Git. After editing the schema, run `npm run db:generate`, inspect the generated migration, rebuild, and apply it locally.

From the repository root, `node scripts/check-coordination-layout.mjs` checks the import contract. The Rust verification command remains `bash scripts/check.sh`.

## Where to change things

| Path | Responsibility |
| --- | --- |
| `app/page.tsx`, `app/globals.css` | Views, forms and styling |
| `app/model.ts` | Tasks, spec references, dependencies and handoff briefs |
| `app/api/workspace/route.ts` | Authenticated workspace reads and saves |
| `db/schema.ts`, `drizzle/` | Database schema and versioned migrations |
| `tests/spec-links.test.mjs` | Specification-link behaviour tests |
| `.openai/hosting.json` | Existing Sites project identity and storage binding names |
| `worker/`, `scripts/vite/` | Hosting and local-development adapters |

The UI supports editable spec references and acceptance-ID mappings. Repository file contents, approvals, PRs and agent status are not automatically synchronised. Access to a linked document is still controlled by GitHub. A task assignment is not permission to execute a spec.

## Publishing and source ownership

The current live URL is https://athanor-workspace.flowers-jonathan.chatgpt.site.

GitHub pushes do not automatically deploy. Sites still uses its own release repository; this change does not rebind it, migrate the live database or change access. That repository is a deployment mirror, not a second development source. Do not make independent feature edits there.

To publish a reviewed GitHub revision using ChatGPT Sites:

1. Check out the approved Athanor commit. Work from `apps/coordination/`.
2. Ask the Sites-enabled agent to update existing project `appgprj_6b2838e0e4e48191841a56794bde63a4` from that directory. It must open the existing Site with fresh source credentials and preserve its audience and bindings.
3. Export only this directory's tracked files into that separate Sites checkout, replacing the previous source tree while preserving the checkout's `.git` and ignored runtime state. Never point the source helper at the Athanor monorepo: it owns the release repository, and the app must be at its root there. Review deletions before syncing. Never copy `.env`, dependencies, local databases or credentials.
4. Run the app's tests, type check and build in the release checkout using the supported Sites workflow. Commit and package the same verified source, then deploy it to the existing project. Record the originating Athanor commit in the release summary.
5. Verify publication and sign-in/save behaviour. An archive or successful build alone is not proof of deployment.

This publication step requires Sites access; ordinary development does not. No automatic GitHub-to-Sites delivery pipeline is configured. Production workspace records remain in the existing hosted D1 database and are not included in this repository. The cloud development workflow can use any provider with the required toolchain; the current hosting runtime uses Workers/D1 APIs.

For additional starter/runtime details, see [SITES-RUNTIME.md](SITES-RUNTIME.md). For the migration contract and walkthrough, see [SPEC-002](../../specs/SPEC-002.md) and [its guide](../../learning/SPEC-002/guide.md).
