# Worktree workflow

Applies to every task: feature, chore, bug fix, refactor, docs, anything that changes files. Never work directly in the main checkout.

Overview:

1. Create a disposable worktree on a new branch off `local` (create `local` from `main` if it doesn't exist).
2. Do the work and commit inside the worktree.
3. Merge the branch into `local`, resolving any conflicts.
4. Remove the worktree and delete its branch.

**Never push.** The user pushes `local` to `origin/local` manually.

Run all commands from the main checkout (repo root) unless stated otherwise.

## 1. Ensure the `local` branch exists

```bash
git show-ref --verify --quiet refs/heads/local || git branch local main
```

Do not track or push it; the user pushes `local` to `origin/local` manually.

## 2. Create a disposable worktree

Pick a short kebab-case name with a type prefix: `feat-`, `fix-`, `chore-`, `refactor-`, `docs-`.

```bash
NAME=feat-short-description
git worktree add -b "$NAME" "../pomodoru-wt/$NAME" local
cd "../pomodoru-wt/$NAME"
```

Worktrees live in `../pomodoru-wt/`, outside the repo, so they never show up in `git status`.

## 3. Work and commit inside the worktree

- Make all edits, installs, builds and tests inside the worktree directory.
- Commit there with clear messages. Leave nothing uncommitted before merging.

## 4. Merge into `local`

Back in the main checkout:

```bash
cd /path/to/pomodoru            # main checkout
git switch local
git merge --no-ff "$NAME"
```

If the main checkout has uncommitted changes that block the switch, stop and tell the user — do not stash or discard their work.

### On conflicts

1. `git status` to list conflicted files.
2. Read both sides and resolve so that both the existing `local` changes and the new work are kept, unless they truly contradict; then prefer the intent of the current task and say so in the report.
3. Rerun build/tests if the project has them.
4. `git add <files>` then `git commit` to finish the merge.

Never use `-X ours`/`-X theirs` or `git checkout --ours/--theirs` wholesale to make conflicts disappear.

## 5. Clean up

```bash
git worktree remove "../pomodoru-wt/$NAME"
git branch -d "$NAME"
git worktree prune
```

Use `git branch -d` (not `-D`): it fails if the branch wasn't merged, which catches mistakes.

## 6. Report

Tell the user the branch merged into `local`, any conflicts and how they were resolved, and that `local` is ready for them to push.

## Rules

- **Never `git push`.** Pushing to `origin/local` is the user's job.
- Never commit directly on `main` or `local`; only merge commits land on `local`.
- One worktree per task. Don't reuse an old one.
- Don't leave worktrees or task branches behind: `git worktree list` should show only the main checkout when you finish.
