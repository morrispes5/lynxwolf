# Lynxwolf: Deployment

Related: [Tech Stack](./TECH_STACK.md) · [Milestones](./MILESTONES.md) · [CLAUDE.md](../CLAUDE.md)

Goal: every PR gets a preview URL, every merge to `main` goes live, all on free tiers, all set up from the browser.

## 1. Flow

```
PR opened/updated
  -> GitHub Actions: fmt, clippy, test, trunk build --release
  -> Cloudflare Pages preview URL (https://<branch>.lynxwolf.pages.dev)

Merge to main
  -> same CI
  -> Cloudflare Pages production deploy (https://lynxwolf.pages.dev or custom domain)
```

Two options for the deploy step:

- **Option A (simpler):** connect the GitHub repo directly to Cloudflare Pages. Cloudflare builds on its own servers. Preview per PR comes for free. Build command: `trunk build --release`. Output directory: `dist`. **Note:** the Cloudflare build image must be able to install Rust and Trunk. If it cannot, use Option B.
- **Option B (recommended for control):** GitHub Actions builds the WASM with a pinned toolchain and uploads `dist/` with `cloudflare/wrangler-action` (or `wrangler pages deploy`). Preview per PR uses `--branch`. This also keeps the build cache in GitHub Actions.

Start with **Option B**. It is easier to debug from the cloud, and the cache is in our hands.

## 2. Secrets needed

Set these in GitHub: **Settings > Secrets and variables > Actions**.

| Secret | What it is | Where to get it |
|--------|-----------|-----------------|
| `CLOUDFLARE_API_TOKEN` | API token with "Cloudflare Pages: Edit" permission for the account | Cloudflare dashboard > My Profile > API Tokens > Create Token (use the "Edit Cloudflare Workers" template or a custom token with Pages Edit) |
| `CLOUDFLARE_ACCOUNT_ID` | Account ID | Cloudflare dashboard, right sidebar on any zone or Workers page |

No other secrets are needed. The M5 leaderboard API reuses the same two secrets, but the token needs more rights (section 9).

Rules:
- Never commit tokens. Never print them in logs.
- Use the least-privilege token. Rotate if leaked.

## 3. Cloudflare setup (one time, from the browser)

1. Create a Cloudflare account. **Verify there is no credit card step** on sign-up or on the Pages/Workers pages. If a card is requested, stop and record that in [TECH_STACK.md](./TECH_STACK.md).
2. Create a Pages project named `lynxwolf`. Use "Direct Upload" (since Option B uploads from GitHub Actions) or create it empty.
3. Create the API token and copy the account ID.
4. Add both as GitHub Actions secrets.

## 4. GitHub Actions workflow

The real workflow is [`.github/workflows/ci.yml`](../.github/workflows/ci.yml). It differs from the first sketch below in a few ways found while building M1:

- The toolchain comes from `rust-toolchain.toml` (`rustup toolchain install`), so CI and local builds use the same Rust.
- Trunk is installed from its prebuilt release binary. Trunk then downloads the `wasm-bindgen` CLI that matches `Cargo.lock` and `wasm-opt` by itself, so there is no separate `cargo install wasm-bindgen-cli` step.
- `wasm-opt` needs `--enable-bulk-memory` and related flags, because current Rust emits those WASM features by default. They are set in `index.html` (`data-wasm-opt-params`).
- The deploy job skips itself with a notice until both Cloudflare secrets exist, so CI stays green before the one-time setup in section 3.
- The deploy job creates the Pages project `lynxwolf` (production branch `main`) if it does not exist yet, so step 2 of section 3 is optional.

First sketch, kept for reference:

```yaml
name: CI

on:
  pull_request:
  push:
    branches: [main]

permissions:
  contents: read
  pull-requests: write   # for the preview URL comment

concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true

jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all -- --check
      - run: cargo clippy --all-targets --all-features -- -D warnings
      - run: cargo test --all

  build-web:
    needs: check
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: wasm32-unknown-unknown
      - uses: Swatinem/rust-cache@v2
      - name: Install trunk
        uses: jetli/trunk-action@v0.5.0
        with:
          version: 'latest'
      - name: Install wasm-bindgen-cli (pinned)
        run: cargo install wasm-bindgen-cli --version 0.2.x --locked   # set the exact version used by Cargo.lock
      - name: Build
        run: trunk build --release
      - name: Upload dist artifact
        uses: actions/upload-artifact@v4
        with:
          name: web-dist
          path: dist

  deploy:
    needs: build-web
    runs-on: ubuntu-latest
    permissions:
      contents: read
      deployments: write
    steps:
      - uses: actions/download-artifact@v4
        with:
          name: web-dist
          path: dist
      - name: Deploy to Cloudflare Pages
        uses: cloudflare/wrangler-action@v3
        with:
          apiToken: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          accountId: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
          command: pages deploy dist --project-name=lynxwolf --branch=${{ github.head_ref || github.ref_name }}
```

Notes:
- The `--branch` value controls the environment. Pushes to `main` become production. Other branches become previews.
- Pin action versions when the workflow is final. `@latest` tags are only for the first draft.
- The `wasm-bindgen-cli` version must match the `wasm-bindgen` crate in `Cargo.lock`. Read it from the lockfile in CI if drift becomes a problem.
- Add `cargo install` caching or use a prebuilt binary to speed up the build.
- If deploy from forks is needed later, do not expose secrets to forks. Keep the deploy job to same-repo PRs only.

## 5. Preview deploys

- Each PR gets its own URL based on the branch name. Cloudflare keeps the 100 most recent deployments. Older previews are deleted after 30 days (see limits below).
- Optional: have the workflow post the preview URL as a PR comment. Only do this if it is useful. It needs `pull-requests: write`.

## 6. Free-tier limits to watch

| Limit | Value (checked 6 Dec 2026) | Source |
|-------|----------------------------|--------|
| Pages builds per month | 500 | [Pages limits](https://developers.cloudflare.com/pages/platform/limits) |
| Pages files per site | 20,000 | same |
| Pages max asset size | 25 MiB | same |
| Pages preview retention | last 100 deployments; older deleted after 30 days | same |
| Workers requests (leaderboard API) | 100,000/day, 10 ms CPU per request (checked 7 Dec 2026) | [Workers pricing](https://developers.cloudflare.com/workers/platform/pricing/) |
| D1 (leaderboard) | 5 million rows read/day, 100,000 rows written/day, 500 MB per database (checked 7 Dec 2026) | [D1 limits](https://developers.cloudflare.com/d1/platform/limits/) |
| GitHub Actions | Free for public repos. Check private repo quota | GitHub billing page |

If we hit a limit, the deploy fails with a clear error. Look at Cloudflare's dashboard usage, not just the workflow log.

## 7. Rollback

- Cloudflare Pages keeps prior deployments. Roll back from the Pages dashboard: select an older deployment and "Rollback to this deployment".
- Alternatively, revert the commit on `main` and let CI redeploy.

## 8. Checklist before first deploy

- [ ] Repo exists on GitHub, `main` is protected
- [x] Cloudflare account created with no card required (confirmed in browser)
- [x] Pages project `lynxwolf` exists
- [x] Secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` set in GitHub
- [ ] `ci.yml` merged and green
- [x] Preview URL opens and the wolf moves in Chrome (headless check; real-laptop FPS check pending)

## 9. Leaderboard API (M5)

The API in `api/` is a Cloudflare Worker named `lynxwolf-api` with a D1 database named `lynxwolf` (design: [ARCHITECTURE.md](./ARCHITECTURE.md) section 14). CI checks and bundles it on every push (job "API fmt, clippy, test, bundle"). The job "Deploy leaderboard API" deploys it from `main` only, and only after the one-time setup below.

**One-time setup (owner, in the browser).** The same steps, written to hand to an agent that operates the browser, with checks after each: [GO_LIVE_M5.md](./GO_LIVE_M5.md).

1. Give the `CLOUDFLARE_API_TOKEN` token these rights as well (Cloudflare dashboard > My Profile > API Tokens > edit the token): **Account > Workers Scripts > Edit** and **Account > D1 > Edit**. Without them the deploy job fails with an authentication error.
2. Open **Workers & Pages** in the dashboard once. If it asks you to pick a `workers.dev` subdomain, pick one. The API is then at `https://lynxwolf-api.<subdomain>.workers.dev`.
3. In GitHub, **Settings > Secrets and variables > Actions > Variables**, add the repository variable `LEADERBOARD_API` with the value `on`. This is not a secret. Until it is set, the deploy job is skipped and `main` stays green.
4. Run the CI workflow on `main` (Actions > CI > **Run workflow**), or push to `main`. The job finds or creates the D1 database, applies `api/migrations/`, and deploys.
5. Check: `curl https://lynxwolf-api.<subdomain>.workers.dev/scores?stage=1` returns `{"stage":1,"scores":[]}`.
6. Add a second repository variable, `LYNXWOLF_API_URL`, with the address from step 5 without a path or trailing slash (`https://lynxwolf-api.<subdomain>.workers.dev`). The web build bakes it in; without it the game has no board (no `L` key, nothing calls the API). Run the CI workflow on `main` again so production is rebuilt with it.
7. Check in a browser: on https://lynxwolf.pages.dev open Stages and press `L`. The empty board shows "NO SCORES YET. BE THE FIRST.". Clear stage 1, press `L`, then Enter, type a name, Enter: "SENT!" and the name on the board.

**Local run** (no Cloudflare account needed; uses a local SQLite file under `.wrangler/` in `api/`):

```bash
cd api
npx wrangler d1 migrations apply lynxwolf --local
npx wrangler dev        # http://127.0.0.1:8787
```

`wrangler dev` runs `worker-build`, so install it once: `cargo install worker-build --version 0.9.0 --locked`.

**Moderation.** A small word filter (`api/src/names.rs`, English and Indonesian) refuses the obvious bad nicknames, in the game and in the API. Anything else is handled by hand with the workflow **Leaderboard moderation** (GitHub > Actions > Leaderboard moderation > Run workflow). It uses the same Cloudflare secrets as the deploy:

| Action | Does |
|---|---|
| `list` | Shows the scores of one stage (or all) and the banned nicknames, in the run log. |
| `remove` | Deletes a nickname's scores (one stage or all). The nickname can post again. |
| `ban` | Deletes all of a nickname's scores and refuses its future posts (`403`). |
| `unban` | Lets a banned nickname post again. |

The workflow checks the inputs (nickname `A-Z 0-9 -`, 3 to 10; a stage number from 1 to 99 or `all`; the real range is the Worker's `STAGE_COUNT`) before they reach the SQL. Spaces around a stage or nickname are trimmed; a space inside is refused. The same can be done from a terminal with a logged-in `wrangler`, for example:

```bash
cd api
npx wrangler d1 execute lynxwolf --remote --command "DELETE FROM scores WHERE nickname = 'BADNAME'"
```

**Turning it off.** Set `LEADERBOARD_API` to anything but `on` to stop deploys. To take the API offline, delete the Worker in the dashboard; the game keeps working without it.

**Spam limits.** Three layers, so one failing does not open the gate:

- 5 posts per client address per minute (Workers rate limiting binding).
- 8 admitted posts per minute across the whole board, counted atomically in the D1 table `write_quota`, so it holds even if the binding is missing and even when many posts arrive at once. A post writes at most about 8 D1 rows (an estimate: each index adds a written row), so the worst case is about 92,000 of the free 100,000 rows written a day. After launch, check rows written in the D1 dashboard and adjust `WRITES_PER_MINUTE` in `api/src/rules.rs` if needed.
- 100 rows per stage: worse rows past that are deleted on each post, so the database cannot grow without bound.

**Known limits.** Scores are self-reported by the browser, so they can be faked, and nothing in a free Worker can prove a run was played (that would need the server to replay the run, which is out of scope). The checks above stop junk and bound the damage; cheaters are removed or banned with the moderation workflow. Previews and production share this one API; the game only posts from the production page (or from a local game to a local API), so previews can show the board but not write to it. A script can still post from anywhere.

**Local run of the game against the local API:** with `wrangler dev` running, `LYNXWOLF_API_URL=http://127.0.0.1:8787 trunk serve`, then open http://127.0.0.1:8080. Posting is allowed because both are local.

## 10. Android app (M7, 9 Dec 2026)

Phones get the game as an APK; the browser build stays for PCs. The owner decided this after the browser build stayed black on their phone.

- **Build:** `.github/workflows/android.yml`, on pushes to `main` and `ccr-*` branches that touch the game. It installs the Android Rust targets and cargo-apk, then builds `android/` (a `cdylib` with `#[bevy_main]`, NativeActivity) with the NDK and SDK already on the runner, for `arm64-v8a` and `armeabi-v7a`. From `main` the APK goes on the `android-latest` pre-release; from other branches on `android-preview`, so an unmerged build never reaches production.
- **Serving:** the site deploy (`ci.yml`, "Add the Android app") copies `android-latest` into `dist/` as `lynxwolf.apk` (previews take `android-preview` when it exists). Cloudflare Pages takes files up to 25 MiB; the step fails above that. On `main` the Android workflow starts CI again when it is done, so the site serves the new APK and not the one before.
- **Signing:** with the `ANDROID_KEYSTORE_B64` (a PKCS12 keystore, base64) and `ANDROID_KEYSTORE_PASSWORD` secrets, every build has the same key and an update installs over the last one. Without them each run makes its own key, and a player must uninstall the old app first (that deletes its saves). Make the key once on your own computer and keep a copy outside GitHub: `keytool -genkeypair -keystore lynxwolf.keystore -alias lynxwolf -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Lynxwolf"`, then `base64 -w0 lynxwolf.keystore` into the secret. Never commit it (`*.keystore` is in `.gitignore`).
- **Leaderboard in the app:** the APK bakes in `LYNXWOLF_API_URL` like the web build and calls the API through Android's own `HttpURLConnection` over JNI (`src/leaderboard/android.rs`; the manifest asks for `INTERNET`). The Worker needs no change: CORS only concerns browsers. Only the APK built from `main` posts scores (`LYNXWOLF_BOARD_POSTS=on`); `android-preview` builds can read the boards but not post.
- **Locally:** `dl.google.com` (SDK and NDK downloads) may be blocked in cloud sessions. `cargo check --target aarch64-linux-android` (or `cargo clippy ... -p lynxwolf`) in `android/` still works with `CARGO_FEATURE_PURE=1 CC_aarch64_linux_android=clang CFLAGS_aarch64_linux_android=--target=aarch64-linux-android26` (blake3's C code is the only part that needs a C compiler). For 32-bit ARM: `CC_armv7_linux_androideabi=clang CFLAGS_armv7_linux_androideabi=--target=armv7a-linux-androideabi26`.
- **Version:** `version` in `android/Cargo.toml` is what Android shows under the app's details; raise it when a milestone reaches the phone, so a player can tell which build they have (0.2.0: M13 to M23; 0.3.0: M24; 0.4.0: M25; 0.5.0: M26). Android 0.6.0 includes the Swing Hall timing signs and additional checkpoints.
- **Icon (since 0.5.0):** the wolf's head, in two layers that Android cuts to its own shape: `android/res/mipmap-anydpi-v26/icon.xml`. The front layer is drawn by `cargo run --example picture -- web web`, with the site's icons.
- **Installing:** on the phone, open the site, tap DOWNLOAD THE APP, open `lynxwolf.apk`, allow installs from the browser once, tap Install.

## 11. Playtest after a deploy

A green deploy says that the build is on the site. It does not say that the live game is right: CI does not open the site, and Claude's cloud sessions cannot reach `pages.dev` unless the owner allows it in the environment's network settings. So after a deploy that changes the game, someone plays it.

1. Wait until the CI run on `main` is green ("Deploy to Cloudflare Pages").
2. Pick the brief: [PLAYTEST_ACT3.md](./PLAYTEST_ACT3.md) for stages 21 to 30, the shop and the new art; [PLAYTEST_ACT2.md](./PLAYTEST_ACT2.md) for stages 11 to 20, quests and coats; [PLAYTEST.md](./PLAYTEST.md) for stages 1 to 10.
3. Give this prompt to an agent with computer use (Codex, for example), on a computer that stays on:

   ```text
   You are a playtester for Lynxwolf, a 2D platformer that runs in the browser. Read this brief and follow it exactly:
   https://raw.githubusercontent.com/morrispes5/lynxwolf/main/docs/PLAYTEST_ACT3.md

   Use computer use to play the live game in one private browser window. Do parts A, B and C first, then D, then E if there is time. In part C, play each stage for 5 minutes before you read its route in section 6.

   Work only in that browser window. Do not sign in anywhere, install anything, change a setting of this computer, or change the repository. Write only what you saw. Mark what you did not test as "not tested", and what failed only because your input is late as "could not test: input timing".

   When you are done, or after about 2 hours, fill in the report from section 8, save it as playtest-act3-<date>.md with the screenshots next to it, tell me the folder, and print the whole report as your last message.
   ```

4. The owner sends the report to Claude, whole. "Broken" and "Got lost" are fixed first.
5. If a score was posted as `QA-TEST`, delete it: Actions > the leaderboard admin workflow > `remove`, nickname `QA-TEST`, stage `all`.
