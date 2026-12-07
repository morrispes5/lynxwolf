# Go live: M5 leaderboard

A step-by-step guide to put the leaderboard online. It is written for the owner, or for an agent that operates the owner's browser (computer use) on the owner's behalf. Every step is done in a browser where the owner is already signed in to GitHub and Cloudflare. Background and the reasons behind each step: [DEPLOYMENT.md](./DEPLOYMENT.md) section 9.

Repository: https://github.com/morrispes5/lynxwolf
Game: https://lynxwolf.pages.dev

## Rules for the agent

- **Stop and ask the owner** if any page asks for a credit card, a paid plan, a plan upgrade, or a purchase. The project uses free plans only.
- **Never copy a token or secret value** into a chat, a note, a file, an issue, or a log. Do not "roll" or regenerate the Cloudflare token: the GitHub secret holds its current value.
- Change only what a step names. Do not delete projects, Workers, databases, secrets, or branches.
- If a page looks different from what a step describes, or a step fails, stop and report what you see (a screenshot and the exact error text). Do not guess.
- Report back at the end with the checklist in the last section.

## Step 1. Merge the pull requests (GitHub)

Skip a PR that is already merged.

1. Open https://github.com/morrispes5/lynxwolf/pulls.
2. Open the PR **"M5: game client for the leaderboard (run timer, board screen, posting)"** (#9). Wait until every check at the bottom is green. Click **Squash and merge**, then **Confirm squash and merge**.
3. Open the PR **"M5: leaderboard hardening ..."** (word filter, ban list, moderation). If the line under its title says it merges into a branch other than `main`, click **Edit** next to the title, set the base branch to `main`, and confirm. Wait until every check is green, then **Squash and merge**.
4. Open https://github.com/morrispes5/lynxwolf/actions and wait until the newest **CI** run on `main` is green. The job "Deploy leaderboard API" shows as skipped: that is expected at this point.

## Step 2. Give the Cloudflare token two more rights (Cloudflare)

1. Open https://dash.cloudflare.com/profile/api-tokens (My Profile > API Tokens).
2. Find the token the GitHub Actions deploy uses (it already has the Cloudflare Pages Edit right). If you cannot tell which one it is, stop and ask the owner.
3. Open its menu (**...**) and choose **Edit**.
4. Under **Permissions**, add two rows (**+ Add more**):
   - **Account** | **Workers Scripts** | **Edit**
   - **Account** | **D1** | **Edit**
5. Under **Account Resources**, keep the owner's account included.
6. Click **Continue to summary**, then **Update token**. Editing the rights keeps the same token value, so the GitHub secret does not change. If Cloudflare nevertheless shows a new token value, stop and tell the owner: the secret `CLOUDFLARE_API_TOKEN` in GitHub must then be updated by the owner.

## Step 3. Pick a workers.dev subdomain (Cloudflare, once per account)

1. Open https://dash.cloudflare.com and go to **Workers & Pages**.
2. If it asks you to set up a `workers.dev` subdomain, ask the owner which name to use (it is public and account-wide, for example `lynxwolf`), enter it, and confirm.
3. If no prompt appears, the subdomain already exists. Note its name: the API will live at `https://lynxwolf-api.<subdomain>.workers.dev`.

## Step 4. Turn the API deploy on (GitHub)

1. Open https://github.com/morrispes5/lynxwolf/settings/variables/actions (Settings > Secrets and variables > Actions > **Variables** tab).
2. Click **New repository variable**. Name: `LEADERBOARD_API`. Value: `on`. Click **Add variable**.

This is a variable, not a secret. Do not touch the **Secrets** tab.

## Step 5. Deploy the API

1. Open https://github.com/morrispes5/lynxwolf/actions/workflows/ci.yml.
2. Click **Run workflow**, keep the branch `main`, and click the green **Run workflow** button.
3. Open the new run and wait until it finishes. The job **Deploy leaderboard API** must be green.
4. Open that job's **Deploy** step and find the line with the address that ends in `.workers.dev`. Write it down as `API_URL` (for example `https://lynxwolf-api.<subdomain>.workers.dev`), with no path and no trailing slash.
5. Open `API_URL/scores?stage=1` in a new tab. It must show `{"stage":1,"scores":[]}` (or a list of scores).

If the job fails, open the failed step and report the error text. Common causes:

| Error mentions | Cause | Fix |
|---|---|---|
| Authentication error, code 10000, or "not authorized" | The token lacks a right | Redo step 2 |
| workers.dev subdomain | No subdomain yet | Redo step 3 |
| `ratelimits` or rate limiting | The Free plan refused the rate limiting binding | Stop and report: a small code change is needed (DEPLOYMENT section 9) |

## Step 6. Point the game at the API (GitHub)

1. Back on https://github.com/morrispes5/lynxwolf/settings/variables/actions, click **New repository variable**. Name: `LYNXWOLF_API_URL`. Value: the `API_URL` from step 5. Click **Add variable**.
2. Run the CI workflow again exactly as in step 5 (**Run workflow** on `main`).
3. Wait until the job **Deploy to Cloudflare Pages** is green.

## Step 7. Check it in the game

1. Open https://lynxwolf.pages.dev and reload without the cache (Ctrl+Shift+R, or Cmd+Shift+R on a Mac).
2. Click the game once so it gets the keyboard.
3. On the title menu (PLAY, STAGES, SETTINGS), press the Down arrow to select **STAGES**, then Enter. In the stage select, a small amber line **L: LEADERBOARD** must show at the bottom right.
4. Press **L**. The board for stage 1 opens and shows "NO SCORES YET. BE THE FIRST." (or scores). Press **Escape** to close it.
5. Press Enter on stage 1 and clear it: Left/Right (or A/D) to move, Space (or Up) to jump. Catch the sheep at the end; the stage is cleared when the clear panel shows. The traps are meant to trick the player, so this can take several tries. If the agent cannot clear it, ask the owner to clear it by hand, then continue. After the clear the game moves on to stage 2 by itself. To get back: press **Escape**, choose **QUIT TO TITLE**, then **STAGES**.
6. Back in the stage select the cursor is on stage 2, the newest open stage. Press **L**: the board opens for stage 2, so press the **Left** arrow once to show the stage 1 board (on stage 2, Enter only says "CLEAR THIS STAGE FIRST"). Then press **Enter**, type a nickname (A-Z, 0-9, `-`, 3 to 10), and press **Enter**. The line **SENT! THE BOARD KEEPS EACH NAME'S BEST.** must show. The nickname shows in the list in amber if the run is in the stage's top 10; on a board that already has ten better runs it is stored but not shown.

If the board says **COULD NOT REACH THE BOARD**, check that `LYNXWOLF_API_URL` is exactly the address from step 5 (https, no trailing slash) and that step 6 ran after it was set. If it says **POSTING ONLY WORKS ON LYNXWOLF.PAGES.DEV**, you are on a preview address: use https://lynxwolf.pages.dev.

## Step 8. Check the moderation tool (GitHub)

1. Open https://github.com/morrispes5/lynxwolf/actions/workflows/leaderboard-admin.yml.
2. Click **Run workflow**, choose action **list**, leave the nickname empty and the stage `all`, and run it.
3. When it finishes, open the step **Run it**: the score from step 7 must be listed.
4. Optional, to clean up a test score: run it again with action **remove**, the test nickname, and stage `all`.

The same workflow bans a cheater (**ban**: deletes the nickname's scores and refuses its future posts) and lifts a ban (**unban**).

## Report back

Tell the owner, for each step: done, skipped (already done), or failed with the error text. Include `API_URL`, the subdomain chosen, and whether the score from step 7 appeared on the board. Do not include any token value.
