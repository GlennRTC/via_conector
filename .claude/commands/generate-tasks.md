---
name: Generate Tasks
description: Generate a detailed, step-by-step implementation task list from a PRD. Usage: @generate-tasks.md @prd-[feature-name].md
argument-hint: "[path to PRD file]"
---

# Rule: Generating a Task List from a PRD

## Goal

Transform a PRD into a granular, developer-ready task list with built-in verification steps.
Each task must be small enough to complete and verify in a single focused session.

---

## Pre-Flight: Context Check

Before generating tasks, Claude must:

1. **Read the PRD** completely — do not skim.
2. **Read `CLAUDE.md`** (if present) for project conventions, test patterns, naming conventions.
3. **Identify the tech stack** from the codebase to ensure tasks reference real files and commands.
4. **Note existing patterns** — how are similar features structured? Mirror them.

> **Context window tip:** This file is for planning. Keep the task list concise.
> Complex tasks that touch many files should be broken into sub-tasks of ≤50 lines of code change each.

---

## Process

### Phase 1 — Generate Parent Tasks

Read the PRD and generate **5–7 high-level parent tasks** (plus task 0.0 for branch setup).

Rules:
- Each parent task = one logical unit of work (setup, data layer, business logic, UI, tests, etc.)
- Order tasks so each one builds on the previous (no task should require a future task to run)
- Always include `0.0 Create feature branch` as the first task

Present only the parent tasks (no sub-tasks yet) and say:

> *"I've outlined the high-level tasks based on the PRD. Does this structure look right? If yes, reply **Go** and I'll expand each task into detailed sub-tasks."*

**Wait for "Go" before proceeding.**

---

### Phase 2 — Expand into Sub-Tasks

For each parent task, generate **specific, atomic sub-tasks** with:

- Concrete action (create file, write function, add route, update schema…)
- The specific file to create or modify
- A self-verification step at the end of each parent task block

**Verification steps** must be executable commands, not vague checks:
- ✅ `run: npm test -- --testPathPattern=auth` 
- ✅ `run: curl -X POST localhost:3000/api/upload -F "file=@test.jpg"`
- ❌ "make sure it works"

---

### Phase 3 — Identify Relevant Files

List all files that will be **created or modified**, including test files.
Group by: new files | modified files | test files.

---

## Output Format

Save to `/tasks/tasks-[feature-name].md` using this exact structure:

```markdown
## Relevant Files

### New Files
- `path/to/new/file.ts` — Description of what this file does.
- `path/to/new/file.test.ts` — Unit tests for `file.ts`.

### Modified Files
- `path/to/existing/file.ts` — What changes and why.

### Notes
- Mirror the test pattern used in `[existing similar test file]`.
- Run tests with: `[project-specific test command from CLAUDE.md or package.json]`
- Lint with: `[project-specific lint command]`

---

## Instructions for Claude During Implementation

**IMPORTANT — Read before starting any task:**

1. Work on **one sub-task at a time**. Do not jump ahead.
2. After completing each sub-task, **check it off** by changing `- [ ]` to `- [x]` in this file.
3. After completing a full parent task, **run the verification command** before moving on.
4. If a verification fails, fix the issue before proceeding to the next parent task.
5. If you encounter something unexpected (missing file, different API, breaking change), **stop and report** — do not guess.
6. Keep changes **small and focused** — avoid refactoring unrelated code.
7. **Commit after each parent task** is verified (unless told otherwise).

> **Context window:** If context is getting long (>70% full), use `/compact` before continuing.

---

## Tasks

- [ ] 0.0 Create feature branch
  - [ ] 0.1 Create and checkout branch: `git checkout -b feature/[feature-name]`
  - [ ] 0.2 Confirm clean working tree: `git status`

- [ ] 1.0 [Parent Task — e.g., "Set up data model"]
  - [ ] 1.1 [Sub-task — e.g., "Add `uploadedAt` field to `User` schema in `prisma/schema.prisma`"]
  - [ ] 1.2 [Sub-task — e.g., "Run migration: `npx prisma migrate dev --name add-upload-field`"]
  - [ ] 1.3 [Sub-task — e.g., "Verify migration applied: `npx prisma studio` or check DB directly"]
  - [ ] ✅ Verification: `[command to verify this task group is correct]`

- [ ] 2.0 [Parent Task — e.g., "Implement business logic"]
  - [ ] 2.1 [Sub-task]
  - [ ] 2.2 [Sub-task]
  - [ ] ✅ Verification: `[run unit tests for this module]`

- [ ] 3.0 [Parent Task — e.g., "Build API endpoint"]
  - [ ] 3.1 [Sub-task]
  - [ ] 3.2 [Sub-task]
  - [ ] ✅ Verification: `[curl or integration test command]`

- [ ] 4.0 [Parent Task — e.g., "Build UI component"]
  - [ ] 4.1 [Sub-task]
  - [ ] 4.2 [Sub-task]
  - [ ] ✅ Verification: `[screenshot comparison or E2E test command]`

- [ ] 5.0 [Parent Task — e.g., "Write tests"]
  - [ ] 5.1 Write unit tests for [module]
  - [ ] 5.2 Write integration tests for [API route]
  - [ ] 5.3 Write E2E test for [user flow] *(if applicable)*
  - [ ] ✅ Verification: `[full test suite command]` — all tests must pass

- [ ] 6.0 [Parent Task — e.g., "Final review and commit"]
  - [ ] 6.1 Run full lint: `[lint command]`
  - [ ] 6.2 Run full test suite: `[test command]`
  - [ ] 6.3 Review diff: `git diff main` — confirm no unintended changes
  - [ ] 6.4 Commit: `git commit -m "feat([scope]): [what and why]"`
  - [ ] 6.5 Open PR (if applicable)
  - [ ] ✅ Verification: CI pipeline passes (if configured)
```

---

## Task Quality Rules

| Rule | Why it matters |
|---|---|
| Each sub-task touches **one file or one concern** | Smaller diffs = easier review and rollback |
| Every parent task ends with a **runnable verification** | Claude can self-check without human intervention |
| Tasks ordered by **dependency** (data → logic → API → UI → tests) | Prevents blocked tasks |
| No task should require **guessing** — file paths must be explicit | Junior devs shouldn't have to search |
| Avoid "refactor while you're at it" sub-tasks | Keeps PRs focused, reduces risk |

---

## Advanced Options

### Parallel Execution (for large features)

If the PRD contains independent tracks (e.g., frontend and backend can be built simultaneously), mark tasks with `[PARALLEL]`:

```
- [ ] 3.0 [PARALLEL] Build API endpoint
- [ ] 4.0 [PARALLEL] Build UI component (can start with mocked API response)
```

These can be run in separate Claude Code sessions using **git worktrees** for isolation.

### Subagent Delegation

For large tasks involving deep file exploration (e.g., "audit all usages of AuthService"), add a note:

```
- [ ] 2.1 [SUBAGENT] Audit all usages of `AuthService` across the codebase and list in `tasks/audit-authservice.md`
```

Tell Claude: `"Use a subagent for task 2.1"` to offload context-heavy research to a fresh context window.

---

## Output Specification

| Property | Value |
|---|---|
| Format | Markdown (`.md`) |
| Location | `/tasks/` |
| Filename | `tasks-[feature-name].md` |
| Audience | Junior developer + Claude Code agent |

---

## Final Instructions for Claude

1. **Read the full PRD before generating anything.**
2. **Phase 1:** Present parent tasks only → wait for "Go".
3. **Phase 2:** Expand all parent tasks with sub-tasks and verification steps.
4. **Phase 3:** Add the Relevant Files section.
5. **Save** the complete file to `/tasks/tasks-[feature-name].md`.
6. After saving, tell the user: *"Task list saved. Start with: `Please begin task 0.1 from tasks-[feature-name].md`"*
