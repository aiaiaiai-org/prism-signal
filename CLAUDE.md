# CLAUDE.md

@AGENTS.md

## Claude Code

The GitHub delivery rules are in `AGENTS.md`, imported above. The rules below apply
to Claude Code only and win over `AGENTS.md` where the two differ.

### Commit attribution

One rule, no judgement calls:

| Who                 | Identity in Git                                     |
| ------------------- | --------------------------------------------------- |
| Claude Code (agent) | `x0skai <x0skai@aiaiaiai.org>`                      |
| Account owner       | `0x0sky <75973992+0x0sky@users.noreply.github.com>` |

- **Claude Code commits only as `x0skai <x0skai@aiaiaiai.org>`**, as author
  and committer. That is the session's git identity; never override it, and
  never commit as `0x0sky`.
- **End every Claude Code commit with**
  `Co-authored-by: Claude <noreply@anthropic.com>` whenever Claude wrote any
  of it. Add `Co-authored-by: Codex <codex@openai.com>` only when Codex
  contributed substantive changes to that exact commit. `Assisted-by` is not
  GitHub co-authorship.
- **Claude Code never adds `0x0sky` as a co-author.** When `0x0sky`
  contributes to a commit, `0x0sky` adds its own `Co-authored-by` trailer.
- Trailers go in the final paragraph, one per line, never duplicated, and the
  commit's author never appears among its own co-authors.
- **Squash merges:** GitHub makes the PR's author the squash commit's author.
  Write the final message explicitly: keep genuine Claude and Codex co-author
  trailers from the branch, plus credited account contributors (only for
  incorporated work). Never repeat the squash author among its co-authors.
  Verify the actual merged commit's author and trailer lines afterwards.
- Never rewrite merged history, manufacture commits or change merge methods
  to create credit. The commit-attribution check validates identities and
  trailer format; it cannot prove a contribution happened.

<!-- © 2026 aiaiaiai · aiaiaiai.org -->
