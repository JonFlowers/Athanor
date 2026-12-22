# SPEC-002 · Develop the coordination site alongside Athanor

## Approval and scope

Jonathan explicitly requested in this conversation: “Move the site to the Athanor repo so we can develop it alongside”. This authorises importing the existing site into the repository and preparing a reviewable branch/PR. It does not approve a merge, new site features, live GitHub sync, a hosting migration or production data changes.

The existing TypeScript/React site is retained, rather than rewritten in Rust. The Rust CLI remains independently buildable at the repository root.

## Acceptance criteria

- M1: The published site's tracked source, tests, database migrations and dependency lockfile are present under `apps/coordination/`. Record the imported source commit.
- M2: A clean checkout has documented install, test, type-check, build, local database and development commands. These run from the app directory without requiring the ChatGPT Sites plugin for local development.
- M3: Runtime data, credentials, dependencies and generated output are excluded. Retain the existing non-secret Sites project ID so future publication targets the existing site.
- M4: The root Rust project and its behaviour are unchanged. Root documentation links to the site and its learning guide.
- M5: Document that GitHub is the development source of truth, that the live deployment remains in Sites, and that GitHub pushes do not automatically deploy. Include an explicit publication procedure and do not erase the old hosting checkout or database.

## Verification

Use `node scripts/check-coordination-layout.mjs`, app tests, TypeScript checks and a production build. Run the existing Rust checks and CLI demos when the toolchain is available; report unavailable checks without claiming success. Review the migration separately before handover. Leave merge approval to Jonathan.
