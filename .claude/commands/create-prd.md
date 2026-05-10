---
name: Create PRD
description: Generate a Product Requirements Document for a new feature. Usage: @create-prd.md "Feature description here"
argument-hint: "[feature description]"
---

# Rule: Generating a Product Requirements Document (PRD)

## Goal

Guide Claude in creating a detailed, actionable PRD in Markdown format from an initial feature prompt.
The PRD should be clear enough for a junior developer to understand and implement without ambiguity.

---

## Process

### Phase 0 — Context Gathering (Before Asking Anything)

**Before asking clarifying questions**, Claude must first explore the existing codebase silently:

```
- Read CLAUDE.md (if present) for project conventions, tech stack, and constraints
- Scan the directory structure to understand the project layout
- Identify relevant existing files related to the requested feature
- Note the primary language, framework, and patterns already in use
```

This prevents asking questions the codebase already answers (e.g., "what database do you use?" when `prisma/schema.prisma` is visible).

---

### Phase 1 — Clarifying Questions

Ask **only the most critical 3–5 questions** where the answer isn't inferable from the prompt or codebase.
Focus on the **"what" and "why"**, not the "how" (the developer figures that out).

**Formatting rules:**
- Number each question (1, 2, 3…)
- List each option as A, B, C, D…
- Enable simple responses like `"1B, 2A, 3C"`

**Common areas that need clarification:**

| Area | Example question |
|---|---|
| **Problem / Goal** | What problem does this solve? |
| **Target user** | Who is the primary user of this feature? |
| **Scope boundary** | What should this feature explicitly NOT do? |
| **Success criteria** | How will we know this is working correctly? |
| **Priority** | What is the urgency / expected timeline? |

**Example format:**

```
Before I write the PRD, I have a few quick questions:

1. Who is the primary target user?
   A. End users (public-facing)
   B. Internal admin users
   C. Both
   D. Third-party API consumers

2. What is the expected scope?
   A. MVP only — minimum viable set of actions
   B. Full feature with edge cases handled
   C. Phased — MVP now, extensible later

3. How should success be measured?
   A. Functional tests passing (unit/integration)
   B. User-facing metric (conversion, engagement)
   C. Operational metric (error rate, latency)
   D. Manual QA sign-off

4. Are there any hard technical constraints to respect?
   A. Must use existing auth/session system
   B. Must not introduce new dependencies
   C. Must stay within current DB schema
   D. No constraints — propose what makes sense
```

---

### Phase 2 — Generate PRD

Using the initial prompt + answers, generate the PRD following the structure below.
Save it as `/tasks/prd-[feature-name].md`.

---

## PRD Structure

### 1. Introduction / Overview

- What is this feature?
- What problem does it solve, and for whom?
- One-sentence goal statement.

### 2. Goals

Specific, measurable objectives. Prefer testable statements:
- ✅ "Users can reset their password without contacting support"
- ❌ "Improve user experience"

### 3. User Stories

```
As a [type of user], I want to [action], so that [benefit].
```

Cover the primary flows and at least one edge case.

### 4. Functional Requirements

Numbered list of concrete system behaviors. Use precise language:

```
1. The system MUST allow users to upload a profile picture (JPG, PNG, max 5MB).
2. The system MUST reject files exceeding 5MB and display an error message.
3. The system MUST store uploaded images in the existing media storage service.
```

Use `MUST` for required, `SHOULD` for recommended, `MAY` for optional (RFC 2119).

### 5. Non-Goals (Out of Scope)

Explicitly state what this feature will NOT include. This is as important as the requirements.

```
- This feature will NOT support video uploads.
- This feature will NOT modify existing user avatars retroactively.
- This feature will NOT include image cropping or editing tools.
```

### 6. Acceptance Criteria

Testable conditions that define "done". Format as Given/When/Then or a checklist:

```
- [ ] Given a logged-in user, when they upload a valid PNG under 5MB, then the image appears on their profile within 2 seconds.
- [ ] Given a file exceeding 5MB, when the user attempts to upload, then an inline error message appears and no upload occurs.
- [ ] Given an unauthenticated user, when they access the upload endpoint directly, then they receive a 401 response.
```

### 7. Design Considerations *(optional)*

- Link to mockups or Figma designs if available
- Describe key UI/UX behaviors
- Note relevant existing components or design system tokens to reuse

### 8. Technical Considerations *(optional)*

- Known constraints (e.g., "must use the existing `AuthService`")
- Dependencies on other modules or services
- Performance or scalability notes
- Security considerations (auth, input validation, data exposure)
- Suggested approach (non-prescriptive — developer decides "how")

### 9. Success Metrics

How will we measure that this feature is working in production?

```
- Zero regression in existing test suite
- Feature-specific tests achieve >80% coverage
- Error rate for this feature <1% in first week
- [Optional] Business metric: conversion rate increases by X%
```

### 10. Open Questions

Unresolved ambiguities or decisions deferred to implementation:

```
- Should failed uploads be logged for debugging? If so, which logging service?
- Is there a rate limit for uploads per user per day?
```

---

## Output Specification

| Property | Value |
|---|---|
| Format | Markdown (`.md`) |
| Location | `/tasks/` |
| Filename | `prd-[feature-name].md` |
| Audience | Junior developer — avoid jargon, be explicit |

---

## Final Instructions for Claude

1. **DO NOT start implementing** — the PRD is a planning document only.
2. **Explore the codebase first** (Phase 0) before asking questions.
3. **Ask clarifying questions** (Phase 1) — do not skip this step.
4. **Generate the PRD** only after receiving answers.
5. **Save the file** to `/tasks/prd-[feature-name].md`.
6. After saving, tell the user: *"PRD saved to `/tasks/prd-[feature-name].md`. Ready to generate tasks? Run `@generate-tasks.md` with the PRD file."*
