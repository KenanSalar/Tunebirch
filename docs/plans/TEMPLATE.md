# Plan: {what it adds or changes} (#{issue}, from #{parent})

Status: {proposed or approved}, {no phase started}. Each phase waits for its own go and is ticked here
in its own change. The files and lines below hold at `{commit}`. They were read, and {what was built,
timed or tried, or nothing was}.

- [ ] Phase 1: {name}
- [ ] Phase 2: {name}
  - [ ] A: {part with its own hand test} (steps 1 to {n})
  - [ ] B: {part} (steps {n} to {n})
- [ ] Phase 3: Tests

All of it ships in one PR, which you open once every phase has landed on `{branch}`. {Which phase is
useful without the rest.}

## Context: what changes for the user

Today {what the user sees and what is missing, every visible half of it}.

After Phase 1, {what the user sees}.

After Phase 2:
- **{New thing}** {where it stands and what it does}.
- {What a click, a key or a setting does}.

What keeps working: {the neighbours this could have broken}. {What differs even with it switched off.}

## Does it fit, and is the issue correct?

{It fits, or it doesn't, and why: network, migration, cost while off.} {How much of the issue holds up};
these points need correcting or adding:

| Issue says | What the source says |
|---|---|
| "{quote}" | {what the code does}, (`{file}:{line}`). {What follows for the plan} |
| (missing) | **{What the issue doesn't mention}.** {Why it matters} |

"{What the issue wants checked}": done, on {data and its size}, with {tool and its limits}.

| {Case} | {Time or size} |
|---|---|
| {case} | {value} |

So {what the numbers decide}.

## What each {thing} holds

| {Thing} | {Content} | {Order or rule} | {Where it leads} |
|---|---|---|---|
| {name} | {content} | {rule} | {target} |

## Decisions

The first {n} are product choices. Say so if you want another.

- **{Product choice, as a sentence}.** {Why, and what the other way round would do}.
- **{Technical choice, as a sentence}.** {Why, with `{file}:{line}` or what was tried}.
- **No {thing left out on purpose}.** {Why}.

## Structure

`{X}/` is `{long path}`, `{Y}/` is `{long path}`.

| File | Owns |
|---|---|
| `{X}/{file}` (new) | {its one responsibility} |
| `{Y}/{file}` | {what it gains} |

{Why this shape, and what the next addition costs.}

Collapsed first, in the phase that needs it:
- {Duplication or shared half} moves to `{file}`, and {both users} share it (Phase {n}).

Line cap (700): `{file}` ({lines}) gains about {n} lines. No other file this plan grows is over 600.

## Prior art

Ideas only: {project} is {licence}, {project} {licence}.
- **{project}** `{path}:{lines}`: {what it does}. Taken.
- **{project}** `{path}:{lines}`: {what it does}. Not taken: {why}.

## Phase 1: {name}

1. {Change, with the file or function it lands in and the reason where it isn't obvious}.
2. {Change}.
3. Tests this breaks, fixed here: `{test file}` {what it pins}.
4. Docs: {each doc this phase makes wrong, and what it says afterwards}.

Check by hand: {the normal path}, {empty}, {large library}, {a restart}, {switched off and on}, {what
could have broken beside it}, {narrowest window and German}.

## Phase 2: {name}

1. **{Bug to reproduce first, or the riskiest step}**: {steps, and what should be seen}.
2. {Change}.
3. Measured {on what data, in which build}: {what, cold and warm}. {The limit it has to stay under}.
4. Tests this breaks, fixed here: `{test file}` {what it pins}.
5. Docs: {doc and change}.

Measured on {data}, {window and scale}, release builds of `main` and of this branch, {n} runs each:

| | {Measure} |
|---|---|
| `main` | {value} |
| {State} | {value} |

- {What a number means, and what was done about it}.

Check by hand: {cases}.

## Phase 2.5: {a phase added once the app was seen running}

What the running app showed on {data}, in a {width} by {height} window:
- {What was seen, and why it is a problem}.

### What {thing} holds afterwards

| {Thing} | {Drawn as} | {Holds} |
|---|---|---|
| {name} (new) | {form} | {content} |
| {name} | {form} | as today |

### Decisions

All but the last {n} are product choices. Say so if you want another.

- **{Choice, as a sentence}.** {Why}.
- **{Choice}**, which replaces the decision above. {Why}.

### Structure

| File | Owns |
|---|---|
| `{X}/{file}` (new) | {its one responsibility} |

Collapsed first:
- {What moves out of `{file}` before the second user needs it}.

Line cap: `{file}` ({lines}) isn't touched. No other file this phase grows is over 600.

### Steps

Built in {n} parts, each with its own hand test: A is steps 1 to {n}, B is {n} to {n}.

1. **{Part of the change}**: {what, where and why}.
2. **{Part of the change}**: {what, where and why}.

Tests this breaks, fixed here: `{test file}` ({what it pins}).

Docs: {doc and change}.

### Prior art

- **{project}** `{path}:{lines}`: {what it does}. Taken.

### Check by hand

- **{Area}:** {cases}.
- **{Area}:** {cases}.

## Phase 3: Tests

## Out of scope

- From the issue: {what it names that this plan leaves out}.
- {Thing}. {Why, or what already covers it}.
- {Thing}. After Phase {n} it is a few lines, if you want it.

## Gates, every phase

- `cargo fmt --all`, then `cargo clippy --all-targets --locked --workspace -- -D warnings`
- `cargo test --locked --workspace`, any test the phase broke fixed in it
- `scripts/update-translations.py` and every catalog finished, for new text
- The comment audit in `code-style.md`
- UI checks in the app through `cargo mcp`, on the dev data folder
