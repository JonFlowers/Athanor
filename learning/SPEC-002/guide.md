# Lesson SPEC-002 · One repository, separate runtimes

This 10–15 minute walkthrough covers the site import. No Rust language feature or Rust implementation changed; the new concepts are repository boundaries, a deployment mirror and database migrations. Approval is limited to Jonathan's explicit request to move the site into Athanor; merging remains his decision.

## Try it

From the root, run `node scripts/check-coordination-layout.mjs`. Expected output: `SPEC-002 layout and migration contracts passed (M1–M5 structural checks).` This verifies the source layout and declared commands, not a production deployment. Follow `apps/coordination/README.md` to build and run the site.

## Follow a save

1. `apps/coordination/app/page.tsx` owns the browser's editable task state. Saving sends JSON and the last known revision to `/api/workspace`.
2. `apps/coordination/app/api/workspace/route.ts` uses the authenticated visitor ID to select a workspace in D1. A conditional update rejects a stale revision, avoiding an accidental overwrite from another tab.
3. `apps/coordination/db/schema.ts` describes the table. Committed SQL under `drizzle/` creates its shape. Local Wrangler data is disposable and excluded from Git; production data stays hosted.
4. `apps/coordination/app/model.ts` produces handoff briefs from the state and spec references. A source link carries context, not execution authority.

JavaScript manages these objects through garbage collection. This import adds no Rust ownership or borrowing behaviour. In contrast, the existing Rust CLI owns the input it reads and drops values according to their scope; its source and acceptance tests remain untouched. Moving both projects into one repository does not make their runtime state shared.

## Three boundaries to remember

- **Development versus publication:** GitHub is where source changes are reviewed. Sites' Git repository holds the app-root release copy. A GitHub commit does not automatically change the live website.
- **Source versus data:** SQL migrations describe a schema; they are not saved task records. Checking code into GitHub does not back up or move production D1 data.
- **Types versus behaviour:** TypeScript checks shapes, while tests exercise reference formatting and compatibility. Neither proves authentication, hosted persistence or successful deployment. The local sign-in stub is not production access control.

The import preserves the existing dependency set and support files to avoid mixing a migration with a framework cleanup. A later scoped change could remove unused starter components after checking imports and the build.

## Evidence and limitations

The existing specification-link tests are retained. The migration contract test was written and observed failing for missing app source before the import. It then checks layout, script declarations, exclusions, hosting identity and documentation. The app tests, TypeScript check and production build passed using the already-installed locked dependencies. Local migration application passed, and a second run reported no pending migrations. The independent review found a staged dependency symlink and a migration-path resolution error; both were corrected and rechecked before upload. A clean dependency download and a new browser session were not tested. The Rust checks could not run because `cargo` is unavailable in this environment. Do not infer a successful clean dependency download, browser session or Rust check from these structural assertions.

## Questions

1. Does editing a task write a file into this Git repository?
2. Does pushing a site change to GitHub deploy it?
3. Why is the SQL migration committed while `.wrangler/state` is ignored?
4. Review exercise: would copying the entire monorepo into the Sites release checkout preserve the app-root layout?

<details><summary>Answers and rationale</summary>

1. No. The application saves it in the database belonging to the signed-in visitor.
2. No. Publication requires a separate reviewed Sites release.
3. The migration is reproducible schema history; local state is runtime data and can include personal records.
4. No. Export only tracked files from `apps/coordination/`, so the app remains at the release repository root.

</details>

Concepts introduced: repository subprojects, release mirrors and schema/data separation. Revisit concurrent-save behaviour in a later API-focused review. This guide records exposure, not assessed mastery.
