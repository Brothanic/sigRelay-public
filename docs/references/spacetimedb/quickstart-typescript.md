# SpacetimeDB TypeScript Quickstart Notes

**Historical reference (cleanup C06, 2026-11-09):** the unused quickstart and
its local config/runtime data were removed from the tracked tree. The commands
and paths below describe the April experiment. The original source is held
in private development history. The retained backend and adapter are
independent of the experiment.

Source basis:
- official quickstart page checked on 2026-04-16 and 2026-04-17
- local CLI help checked on 2026-04-16 and 2026-04-17

## Official Quickstart Shape
The official TypeScript quickstart says to create a project with:

```bash
spacetime dev --template basic-ts
```

According to the quickstart, this should:
- start a local SpacetimeDB server
- publish the module
- generate TypeScript client bindings

## Expected Project Shape
The quickstart describes a structure like:

```text
my-spacetime-app/
├── spacetimedb/
│  └── src/
│     └── index.ts
├── src/
│  ├── main.ts
│  └── module_bindings/
└── package.json
```

## Expected Example Concepts
The quickstart example includes:
- a `person` table
- an `add` reducer
- a `sayHello` reducer

The important learning targets are not the toy schema itself, but:
- how the module is structured
- how reducers are declared
- how generated client bindings appear
- what commands are needed to inspect and interact with the running database

## Expected CLI Verification Steps
The quickstart shows the following kinds of checks:

```bash
spacetime call add Alice
spacetime sql "SELECT * FROM person"
spacetime call say_hello
spacetime logs
```

## What Matters For `sigRelay`
Likely useful takeaways:
- module/project structure conventions
- reducer and table declaration patterns
- generated binding location and naming patterns
- practical `spacetime dev` workflow
- what is easy versus awkward with the CLI

Likely not directly transferable:
- React-specific examples from other quickstarts
- toy schema choices
- any assumption that quickstart code maps directly to `sigRelay` architecture

## Guidance For The Experiment Task
The quickstart experiment should document:
- exact commands run
- actual generated structure observed locally
- what succeeded without intervention
- what needed adjustment
- what likely maps to `sigRelay`
- what should not be copied blindly into `sigRelay`

## 2026-04-17 Experiment: Actual Local Outcome
Experiment directory used:

```text
experiments/spacetimedb-typescript-quickstart/
```

### Exact commands that were run

```bash
PATH="$HOME/.local/bin:$PATH" spacetime dev --template basic-ts --project-path experiments/spacetimedb-typescript-quickstart exp-001-ts-quickstart -y
```

Observed result:
- stalled after printing `Saving config to $HOME/.config/spacetime/cli.toml.`
- did not create the experiment directory

```bash
export HTTP_PROXY='http://127.0.0.1:9'
export HTTPS_PROXY='http://127.0.0.1:9'
export ALL_PROXY='http://127.0.0.1:9'
export NO_PROXY='*'
PATH="$HOME/.local/bin:$PATH" \
spacetime --config-path experiments/.spacetime-config/cli.toml \
init --template basic-ts \
  --project-path experiments/spacetimedb-typescript-quickstart \
  --non-interactive \
  --local \
  spacetimedb-typescript-quickstart
```

Observed result:
- succeeded
- printed `Project initialized successfully!`
- wrote both `spacetime.json` and `spacetime.local.json`
- told the user to run `npm install` manually in both the root project and `spacetimedb/`

```bash
npm install
```

Run in:
- `experiments/spacetimedb-typescript-quickstart/`
- `experiments/spacetimedb-typescript-quickstart/spacetimedb/`

Observed result:
- both failed immediately with `ERROR: SecItemCopyMatching failed -50`

```bash
export HTTP_PROXY='http://127.0.0.1:9'
export HTTPS_PROXY='http://127.0.0.1:9'
export ALL_PROXY='http://127.0.0.1:9'
export NO_PROXY='*'
PATH="$HOME/.local/bin:$PATH" \
spacetime --config-path experiments/.spacetime-config/cli.toml \
start -- --data-dir "$PWD/experiments/.spacetime-runtime-data" --listen-addr 127.0.0.1:3000 --non-interactive
```

Observed result:
- wrapper reached `spacetimedb-standalone`
- local data dir override was accepted
- startup still failed with `Operation not permitted (os error 1)`

### Generated structure actually observed

```text
experiments/spacetimedb-typescript-quickstart/
├── .env.local
├── .github/
├── .cursor/
├── AGENTS.md
├── CLAUDE.md
├── LICENSE
├── README.md
├── package.json
├── spacetime.json
├── spacetime.local.json
├── tsconfig.json
├── .windsurfrules
├── spacetimedb/
│   ├── package.json
│   ├── pnpm-lock.yaml
│   ├── tsconfig.json
│   └── src/index.ts
└── src/
    ├── main.ts
    └── module_bindings/
```

### Notable drift and quirks
- `spacetime init --template basic-ts` was the reliable scaffold command in this environment; `spacetime dev --template basic-ts` did not complete successfully under sandbox constraints.
- In non-interactive mode, `PROJECT_NAME` is required even when `--project-path` is supplied.
- The template already generated `src/module_bindings/` during init; the earlier local note packet treated bindings generation as something to verify after `dev`.
- `spacetime.json` defaulted to `"server": "maincloud"` even though the init command used `--local`.
- `spacetime.local.json` stored a randomized local database name (`sigrelay-example` in the sample below), while `.env.local` used the plain project name `spacetimedb-typescript-quickstart`.
- `src/main.ts` falls back to `basic-ts` if env vars are missing, so the fallback does not match the generated project name.
- Generated bindings reported `cli version 2.0.0` in a comment even though the installed CLI was `2.1.0`.
- The template wrote AI-assistant helper files (`AGENTS.md`, `CLAUDE.md`, `.cursor/`, `.windsurfrules`) that are unrelated to `sigRelay` product architecture.

### Useful patterns seen in the generated code
- Server module code lives in `spacetimedb/src/index.ts`.
- The template uses `schema({ ...tables })`, reducer helpers, and lifecycle hooks (`init`, `clientConnected`, `clientDisconnected`).
- The toy `sayHello` export became the generated reducer name `say_hello` in client bindings, which matters for CLI calls and reducer naming expectations.
- Generated bindings include typed table/reducer accessors and a `DbConnection.builder()` client entrypoint.
- That reducer-name normalization turned out to matter directly in `sigRelay` M1 validation: the live HTTP bridge initially failed because it called camelCase procedure names instead of the snake_case names the server actually exposed.

### What maps to `sigRelay`
- Keeping backend module code isolated under a dedicated `spacetimedb/` directory is directly relevant.
- Generated typed client bindings under a separate client-facing folder are relevant to the future adapter seam.
- Reducer-name normalization and generated table/reducer types are worth understanding before `M1-005` and `M1-006`.
- `spacetime.local.json` and environment-specific config layering are worth remembering for local backend experiments.
- Live interop details should not be guessed from TypeScript source names alone. In practice, reducer/procedure names and SQL-visible identifiers can surface in snake_case even when local code is written in camelCase.

### What should not be copied blindly into `sigRelay`
- The toy `person` table and `add` / `sayHello` reducer shape.
- The template's combined root app structure as a product architecture mandate.
- The generated assistant-rule files.
- The default assumption that the backend/client project should be a single TypeScript app package.
- The default `maincloud` value in `spacetime.json`; future `sigRelay` work should set environment intent explicitly instead of inheriting quickstart defaults.

### Honest current state
- The experiment successfully validated the scaffold shape and several CLI behaviors.
- The quickstart notes plus later M1 validation together reinforce a practical rule: for SpacetimeDB transport work, a real live-module smoke test is worth doing early because naming, SQL, and response-shape quirks do not reliably reveal themselves from source-level reasoning alone.
- The full local publish / reducer-call / SQL / logs loop was not completed inside the agent sandbox because:
  - `npm install` failed immediately with a macOS keychain-related error
  - local server startup failed with sandbox `Operation not permitted`
- That missing validation was then completed successfully in a normal local terminal on the same machine.

### 2026-04-17 Normal-terminal follow-up validation
From `experiments/spacetimedb-typescript-quickstart/` in a normal local terminal:

```bash
npm install
cd spacetimedb
npm install
cd ..
npm run spacetime:publish:local
spacetime call sigrelay-example add Alice --server local
spacetime sql sigrelay-example "SELECT * FROM person" --server local
spacetime call sigrelay-example say_hello --server local
spacetime logs sigrelay-example --server local
```

Observed results:
- root `npm install` succeeded
- `spacetimedb/` `npm install` succeeded
- local publish succeeded and created the target database
- SQL query returned:

```text
 name
---------
 "Alice"
```

- logs included:

```text
INFO: Hello, Alice!
INFO: Hello, World!
```

Conclusion:
- the quickstart flow is viable on this machine in a normal terminal
- the earlier failure was an agent sandbox/runtime limitation, not evidence that the local SpacetimeDB workflow itself was broken
