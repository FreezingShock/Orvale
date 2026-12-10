# Setup: "Require branches to be up to date" and the update workflow

One-time setup for the rule that every PR contains the latest `main`, and for the update workflow that was removed on 9 Dec 2026 (now history).
Why the rule exists and what the workflow does is in `docs/WORKFLOW.md`, section 9. This file holds only the steps.

**Setup, once, by Nathan.** Do these in this order. Turning the rule on before the secret exists would leave every open
PR waiting with nothing to update it.

1. **Make the token.** GitHub → your profile picture → **Settings** → **Developer settings** → **Personal access tokens** →
   **Fine-grained tokens** → **Generate new token**.
   - Resource owner: `FreezingShock`. Repository access: **Only select repositories** → `FreezingShock/Orvale`.
   - Repository permissions: **Contents** → Read and write. **Pull requests** → Read and write. Leave the rest as is.
   - Expiration: a year is fine. Note the date. When it expires, the workflow fails with a clear error and this step repeats.
2. **Save the secret.** Repository → **Settings** → **Secrets and variables** → **Actions** → **New repository secret**.
   Name: `UPDATE_BRANCH_TOKEN`. Value: the token.
3. **Merge this PR, then run the workflow once.** After the PR lands, open **Actions** → **Update open PRs with main** →
   **Run workflow** → branch `main`. Every open auto-merge PR is updated. Check the log says each one was updated or was
   already current.
4. **Turn the rule on.** Repository → **Settings** → **Rules** → **Rulesets** → `main` → under **Require status checks to
   pass**, tick **Require branches to be up to date before merging** → **Save changes**. Do this only after step 3 is green.

If a PR is stuck after this, check the **Update open PRs with main** run for that PR number first.
