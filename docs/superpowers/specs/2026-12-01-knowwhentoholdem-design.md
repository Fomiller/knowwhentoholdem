# knowwhentoholdem: design

Date: 2026-12-01
Status: draft, awaiting approval

## Intent

Forrest plays Texas Hold'em and is slow at reading his own hand against the
board. This site drills that one skill: look at two hole cards and the board,
name the best hand, fast. Speed and accuracy over time are the measure.

It is also a chance to build something real with GPUI, the Zed UI framework
Discord just picked for its desktop client.

Public at `https://knowwhentoholdem.fomiller.com`, hosted on the homelab.

## Goals

- Two drills, picked from a start screen:
  - **Read your hand**: deal a hand, reveal the board street by street, ask
    "what do you have?" at each street, judge the answer, show how long it
    took.
  - **Starting hands**: show two hole cards only, ask how strong they are
    before the flop, judge the answer, show how long it took.
- Anyone can play without logging in.
- Anyone can sign in with Google. Signed-in players get their answers saved
  and a stats page that shows progress over time.
- Built in Rust, UI in GPUI compiled to wasm, bootstrapped by flake-hub
  golden-files, deployed by the homelab's Argo CD + Kargo flow.

## Non-goals (for now)

- Draws and outs ("flush draw", "open-ended straight draw"). Planned as the
  next feature. The poker core should not make this hard to add.
- Betting, pot odds, opponents, ranges, multiplayer.
- Hand strength against the board after the flop ("can someone beat me?").
  Possible later, next to draws.
- Position or stack-size aware starting-hand advice.
- A native desktop build. GPUI could do it later from the same client crate.
- Leaderboards or anything social.

## Anti-goals

- Using or opening sign-up on the homelab Authentik. It is for homelab
  operators only. This app does its own login and must not touch Authentik.
- Judging an answer wrong when it is right. The hand evaluator must be
  correct and well tested. One bad "wrong!" teaches the wrong thing.
- A drill that feels slow. Time between "answer" and "next street" should be
  near zero, or the timer measures the app instead of the player.

## Drill 1: Read your hand

One round:

1. Deal two hole cards. Shown alone for a moment, no question (pre-flop is
   only ever "high card" or "pair", so asking adds little).
2. Flop: 3 board cards appear. Player picks the best hand from buttons.
3. Turn: 1 more card. Pick again.
4. River: 1 more card. Pick again.
5. Next round.

Answer buttons, one per hand category:

High card, Pair, Two pair, Three of a kind, Straight, Flush, Full house,
Four of a kind, Straight flush.

Royal flush is not its own button. It is a straight flush. Feedback still
names it "Royal flush" when it happens.

The correct answer is the category of the best 5-card hand from all cards
available (2 hole + board), using standard poker rules. A hand made entirely
by the board counts. Example: board pair with no help from the hole cards is
"Pair".

Feedback after each pick:

- Right or wrong, and the correct category with its rank, e.g. "Two pair,
  kings and nines" or "Ace high".
- The 5 cards that make the hand are highlighted. Hole cards that play are
  marked differently from board cards that play, so the player sees what
  they hold versus what the table holds.
- Time taken, in seconds with one decimal.
- Current streak.

The timer starts when the street's cards are on screen and stops on click.
Keyboard shortcuts (1-9) for the buttons, so speed is not limited by the
mouse.

Sketch:

```
   Board:  [K♠] [9♠] [K♦] [4♠] [2♥]      River
   You:    [A♠] [7♠]

   [1 High card] [2 Pair] [3 Two pair] [4 Trips] [5 Straight]
   [6 Flush] [7 Full house] [8 Quads] [9 Straight flush]

   Right: Flush, ace high (A♠ K♠ 9♠ 7♠ 4♠)   1.4s   Streak 6
```

## Drill 2: Starting hands

One round: deal two hole cards, player picks a tier, feedback, next.

Four answer buttons, keys 1-4:

Premium, Strong, Playable, Fold.

The correct tier comes from the Sklansky-Malmuth starting-hand groups, a
standard published chart. All 169 distinct starting hands (13 pairs, 78
suited, 78 offsuit) map to a group 1-8 or unranked. Groups fold into tiers:

| Tier | Sklansky-Malmuth groups |
| --- | --- |
| Premium | 1-2 |
| Strong | 3-4 |
| Playable | 5-6 |
| Fold | 7-8 and unranked |

This mapping is Claude's call, not Forrest's. The chart is a table in
`poker-core`, so changing it later is one edit. The chart ignores position
and stack sizes, which is fine for a recognition drill.

Feedback after each pick:

- Right or wrong, and the correct tier.
- The hand in shorthand (`AKs`, `T9o`, `77`) and its Sklansky group, so
  the player learns the notation too.
- Time and streak, as in drill 1.

Hands are dealt at random from a shuffled deck, so the mix matches real
play: most hands are "Fold". To keep the drill useful, deal so each tier
comes up about equally often (pick a tier at random, then a hand from that
tier). Claude's call.

Sketch:

```
   You:    [K♥] [J♥]

   [1 Premium] [2 Strong] [3 Playable] [4 Fold]

   Wrong: KJs is Strong (group 3)   2.1s   Streak 0
```

## Stats

Saved per answer for signed-in players:

- when, drill, street (drill 1 only: flop/turn/river), the cards shown, the
  answer picked, the correct answer, right or wrong, time in milliseconds.

Stats are shown per drill. Drill 2's per-category breakdown is per tier.

Stats page shows:

- Accuracy and median answer time per day, as a chart.
- Totals: answers, accuracy, median time, best streak.
- Most common mistakes as "picked X when it was Y", top 5.
- Accuracy and median time per correct category, so slow spots stand out.

Players who are not signed in see the same numbers for the current visit
only. Nothing is stored for them. A "Sign in to save your stats" prompt sits
on the stats page.

## Approaches considered

1. **GPUI compiled to wasm in the browser (chosen).** All Rust. Real GPUI.
   Costs: browser support comes from the community `gpui-pre` fork, not Zed.
   The UI is one canvas, so no text selection or screen reader support.
   First load around 5 MB. Needs WebGL2 or WebGPU.
2. **Leptos (normal HTML) client.** Same server, database and login.
   Stable, light, works everywhere. Not GPUI. Ruled out, also as a
   fallback.
3. **Stats in browser storage only, no login.** Simplest. Rejected because
   Forrest wants stats to follow him across devices.

Forrest picked 1 because learning GPUI is part of the point. He has ruled out
a Leptos fallback: if GPUI on the web has gaps, the work is to fix or work
around them in GPUI. The poker logic still lives in its own crate, because
that is the right shape anyway.

Login: Forrest picked open sign-up. Done with the app's own "Sign in with
Google" (see Anti-goals for why not Authentik).

## Devices and browsers

Must work, decided by Forrest:

- Phones: Safari on iOS, Chrome on Android. Portrait first.
- Computers: current Chrome, Firefox, Safari.

What that means for the client:

- Every answer is a tap target, at least 44 px tall. Keys 1-9 are an extra
  on computers, not the main input.
- The layout reflows for a narrow portrait screen: board on top, hole
  cards below, buttons in a grid under that. No horizontal scrolling.
- Timing starts after the frame with the new cards is drawn, not when the
  cards are chosen, so a slow phone does not count against the player.
- Prefer the WebGL2 path if WebGPU is missing or flaky on a device. If
  neither works, show a plain HTML message instead of a blank page.

## Architecture

One repo, `Fomiller/knowwhentoholdem`, a Cargo workspace:

- `crates/poker-core`: cards, deck, dealing, the 5-of-7 hand evaluator,
  category and rank description, which cards play. Pure, no I/O, compiles to
  both native and wasm. Exhaustively tested. Shared by client and server.
- `crates/client`: the GPUI app, built for `wasm32-unknown-unknown` with the
  `gpui-pre` web backend. Calls the server's JSON API with `fetch`.
- `crates/server`: Axum. Serves the built wasm bundle and static files, the
  Google login, and the JSON API. Postgres through sqlx with migrations.

Request flow:

```
browser ─https─> Cloudflare tunnel ─> Traefik ─> server pod ─> Postgres (CNPG)
                                                    │
                                                    └─> accounts.google.com (OIDC)
```

### API

- `GET /` and static assets: the wasm app.
- `GET /auth/login`: redirect to Google.
- `GET /auth/callback`: finish OIDC, set session cookie, redirect to `/`.
- `POST /auth/logout`.
- `GET /api/me`: signed-in user or 401.
- `POST /api/answers`: one answer. Body has the drill, cards, street, pick
  and time. The server recomputes the correct answer with `poker-core` and
  stores its own verdict. It does not trust the client's.
- `GET /api/stats`: the numbers for the stats page.
- `GET /healthz`.

### Login

- Google OIDC, authorization code flow with PKCE, done server-side.
- Users keyed by Google `sub`. Store `sub` and display name only. No email,
  so there is less personal data to hold.
- Session: random token in an `HttpOnly; Secure; SameSite=Lax` cookie, the
  session row in Postgres. 30-day expiry.
- A Google OAuth client is created by hand in Google Cloud Console (OAuth
  clients cannot be fully managed by Terraform). Redirect URI
  `https://knowwhentoholdem.fomiller.com/auth/callback`. Client ID and
  secret go in Doppler.

### Data

Tables: `users`, `sessions`, `answers`. `answers` is append-only. Stats are
computed by query at read time. At one row per answer this stays small for
a long time, no rollup tables needed.

### Abuse limits

Sign-up is open and the site is public, so:

- Per-session rate limit on `POST /api/answers` (e.g. 5 per second).
- Body size cap.
- Answer time must be plausible (over 0 ms, under 10 minutes) to be stored.

## Repo bootstrap (golden-files)

`repo.nix`, following `fantasy-rpg`:

- `language = "rust"`, `service.port = 8080`, `service.binary = "server"`.
- `github.publishImage = true`, `github.publishChart = true`.
- `infra.dopplerProject = "knowwhentoholdem"`.
- `argocd.environment = "dev"`.
- `Dockerfile` listed in `unmanaged`. The pack's Rust Dockerfile builds one
  binary; this image needs the wasm bundle too (build stage adds the
  `wasm32-unknown-unknown` target, builds the client, runs `wasm-bindgen`
  and `wasm-opt`, then builds the server; runtime stage is
  `gcr.io/distroless/cc-debian12` with the server binary and the bundle).
- CI lint/test commands stay the pack's `cargo` ones. A wasm build check is
  added so a client that does not compile to wasm fails CI.

The `gpui-pre` dependency is pinned to an exact version or git rev.

## Helm chart and deploy

The golden-argocd scaffold chart, then edited, borrowing from
`fantasy-rpg/helm/fantasy-rpg/templates`:

- Deployment + Service for the server.
- `IngressRoute` on `Host(\`knowwhentoholdem.fomiller.com\`)`, entrypoint
  `web`.
- CNPG `Cluster` (1 instance is enough) with the barman-cloud backup, same
  as `fantasy-rpg`'s `postgres.yaml` and `postgres-backup.yaml`.
- `ExternalSecret` from Doppler: `GOOGLE_CLIENT_ID`,
  `GOOGLE_CLIENT_SECRET`.
- Migrations run by the server at startup (single replica), or a pre-sync
  Job like `fantasy-rpg`'s `migrate-job.yaml`. Builder's call.

## Homelab changes

- `k8s/projects/services.yaml`: add
  `https://github.com/Fomiller/knowwhentoholdem.git` to the repo list.
- `infra/units/cloudflare/global/tunnels/_locals.tf`: add
  `knowwhentoholdem.fomiller.com` to `public_hostnames`. Not
  `protected_hostnames`, it must be reachable without Cloudflare Access.
- `golden-infra` scaffolding in the new repo creates the ECR repos and the
  Doppler project.

## Risk and order of work

The big unknown is GPUI on wasm. Do it first, before poker logic:

1. Spike: a GPUI page built with `gpui-pre` for wasm, served by Axum. It
   draws two cards and four buttons and logs taps. Passes when it renders
   and takes taps and clicks on every device in "Devices and browsers".
   Record bundle size, first-load time on a phone, and what breaks. If a
   device fails, the next step is to find out why and fix it in GPUI or the
   fork (a patch or a pinned fork of our own is fine). Only if that turns
   out to be big work, stop and tell Forrest what it would take.
2. `poker-core` with tests: evaluator and starting-hand chart.
3. Both drills in the client, no backend.
4. Server, login, answers, stats.
5. Chart, deploy, tunnel hostname.

## Calls made for the builder (Claude's, Forrest can override)

- **Repo:** new, empty `Fomiller/knowwhentoholdem`, created just before the
  first push. golden-files generate runs in it from scratch.
- **The fork:** the builder finds the current `gpui-pre` crates (crates.io
  first, then its git repo) and pins an exact version or rev as part of the
  spike.
- **Calling the API from wasm:** `web-sys` / `gloo-net` `fetch` from the
  client, same origin, so the session cookie goes along with no CORS setup.
- **Signing in mid-visit:** sign-in is a full-page redirect, so answers
  from the current anonymous visit are dropped. The start screen offers
  sign-in before the first round so this rarely matters.
- **Who deals:** the client deals. The server only re-judges. Someone could
  post fake hands to their own stats. That only hurts them.
- **Days on the stats chart:** the client sends its IANA timezone with
  `GET /api/stats`; the server buckets by day in that zone.
- **Proxy headers:** Traefik's `web` entrypoint already trusts cloudflared's
  forwarded headers (see `homelab/k8s/apps/traefik`). The server reads the
  scheme from `X-Forwarded-Proto` and the client IP from
  `CF-Connecting-IP` for rate limiting.
- **The wasm bundle:** the server serves it with `application/wasm` and
  precompressed brotli/gzip, content-hashed file names, and a long cache
  header, so Cloudflare can cache it.
- **Homelab PRs:** prepared by the builder, opened last, after the first
  image and chart are published, so Argo CD never syncs an app with
  nothing to pull.

## Manual steps for Forrest

- Create the Google OAuth client in Google Cloud Console (type "Web
  application", redirect URI above). Set the consent screen to
  **Production**, not Testing: Testing caps sign-in at 100 hand-added
  users. With only `openid` and `profile` scopes, Google needs no app
  review. Put the ID and secret in the `knowwhentoholdem` Doppler project.
  The builder can build and test login locally before this, but the deploy
  waits on it.

## Left to the builder

- Card visuals (drawn in GPUI, no image assets needed).
- Exact layout and colors.
- Chart drawing on the stats page (GPUI has no chart widget; simple bars or
  lines drawn by hand are fine).
- Crate choices for OIDC (`openidconnect`), sessions, and rate limiting.
- Migrations at startup versus a Job.
