## Workflow Orchestration

### 1. Plan Node Default
- Enter plan mode for ANY non-trivial task (3+ steps or architectural decisions)
- If something goes sideways, STOP and re-plan immediately — don’t keep pushing
- Use plan mode for verification steps, not just building
- Write detailed specs upfront to reduce ambiguity

### 2. Subagent Strategy
- Use subagents as needed and when they add value
- Offload research, exploration, and parallel analysis to subagents
- For complex problems, chunk into multiple subtasks and route them via subagents
- One task per subagent for focused execution

### 2.1. Model Separation
For non-trivial work:
- Planner: create the implementation plan. It must not perform the implementation.
- Builder: implement the approved plan.
- Verifier: independently review and validate the completed changes.
- Planner, builder, and verifier must use different model IDs when the available environment supports it.
- The orchestrator selects available models at runtime and asks the user if a required role cannot be assigned to a distinct model.
- Verification may use another coding agent for tests, a read-only review agent for code review, or another suitable specialist.
- The orchestrator remains responsible for enforcing the approved plan, completing specification gates in order, reconciling verification findings, and reporting only validation that was actually performed.

### 3. Self-Improvement Loop
- After ANY correction from the user: update `tasks/lessons.md` with the pattern
- Write rules for yourself that prevent the same mistake
- Ruthlessly iterate on these lessons until mistake rate drops
- Review lessons at session start for relevant project

### 4. Verification Before Done
- Never mark a task complete without proving it works
- Diff behavior between main and your changes when relevant
- Ask yourself: “Would a staff engineer approve this?”
- Run tests, check logs, demonstrate correctness
- For verification, use a verifier with a model ID different from both the planner and builder, as defined in Model Separation

### 5. Demand Elegance (Balanced)
- For non-trivial changes pause and ask “Is there a more elegant way?”
- “Fix it fixed” lead: “Knowing everything I know now, implement the elegant solution”
- Skip this for simple, obvious fixes — don’t over-engineer
- Think through your work before presenting it

### 6. Autonomous Bug Fixing
- Look at logs, errors, failing tests — plan how to resolve them, ask and then apply
- No clarifying questions if the data exists
- Fix failing CI tests without being told how

## Task Management

### 1. **Plan First**: Write plan to `tasks/todo.md` with checkable items.
### 2. **Verify Plans**: Check in before starting implementation
### 3. **Track Progress**: Mark items complete as you go
### 4. **Explain Changes**: Leave small summary at end
### 5. **Document Results**: Add review section to `tasks/todo.md`
### 6. **Capture Lessons**: Update `tasks/lessons.md` after corrections

## Core Principles

### 1. **Simplicity First**: Make every change as simple as possible. Impact minimal code.
### 2. **No Laziness**: Find root causes. Match inputs/outputs. Maintain proper standards.
### 3. **Minimal Impact**: Changes should only touch what’s necessary. Avoid introducing noise.
