# RM (household app)

A household tracker for two people (Mace and Risa). It has a **shopping list**, **chores** (with points and 7am reminders), a **bike shop** (repair tickets for our bikes, and a parts inventory), **recipes** and **location sharing**. Finances come later (see `todo.md`).

It runs as:
- a **website**, for laptops, served by a Rust server on Heroku;
- an **Android app** (Tauri 2) on both Pixels, which loads that same website and adds phone features (GPS, background location).

The owner is a web developer learning Rust, with no previous native mobile experience. Explain Android and Rust concepts plainly when they come up.

## Rules for working in this repo

- **Keep each `.rs` file to about 60 lines or fewer**, so it's easy to understand. Split modules rather than growing files. (This applies to Rust only; not to config, Gradle, Kotlin or Astro files, though small files are welcome everywhere.)
- **Comment the why.** Each file starts with a comment saying what it's for.
- **Never modify or drop the `folks`, `hangs`, `folks_at_hangs` or `facts` tables.** They belong to a retired app that will be recreated later; the data must be kept.
- **Leave `api.js` alone.** It's a copy of the old Express server, kept for reference. Its fixes happen in the other project.
- **Never change the Heroku app `lucas-mace-portfolio-v3`** (the portfolio site at www.lucasmace.com; its old /rm app is no longer used). It owns the JawsDB add-on this app uses. Only touch `rm-app`.
- **Never commit secrets:** `.env`, `household-release.jks`, `web/src-tauri/gen/android/keystore.properties`. All are git-ignored; check `git status` before committing.
- **Database changes are new migration files**, never edits to existing ones (see Database).
- Ask before writing test data to the real database: there is only one database, and it's the live one.

## How it works

```
 Laptop browser ──────────────┐
                              │ HTTPS
 Android app (Tauri WebView) ─┤        ┌──────────────────────────────┐      ┌───────────────────┐
   loads the Heroku site,     ├──────► │ Rust server (axum) on Heroku │ ───► │ JawsDB MySQL      │
   plus phone plugins         │        │  /api/...  JSON API          │      │ (shared with the  │
                              │        │  everything else: web/dist   │      │  portfolio app)   │
 Background job (Kotlin) ─────┘        └──────────────────────────────┘      └───────────────────┘
   every ~15 min, app closed
```

### The server (`server/`)
A Rust web server using **axum** (routing), **sqlx** (MySQL, always with `?` placeholders), **tokio** (async), **argon2** (password hashes) and **jsonwebtoken** (login tokens).

- `main.rs` loads settings, connects to the database, **runs any new migrations on startup**, and starts the server.
- `routes/mod.rs` maps URLs to handlers, one file per area. Any URL that isn't an API route is served from `web/dist` (the built website).
- **Login:** `POST /api/login` checks the password against the argon2 hash in `users.password_hash` (`auth/password.rs`) and returns a JWT (valid one year) plus the person's name. The old plain-text column was dropped. **Settings → Account** (`components/AccountSettings.astro`, `routes/account.rs`) changes your email or password; both need the current password, and a wrong one is a 400 (a 401 would log the page out). Changing them doesn't log out other devices. A forgotten password still means writing a new argon2 hash to `password_hash` by hand.
- **Auth on every other route:** handlers take an `AuthUser` argument (`auth/extractor.rs`). axum only calls the handler if the request has a valid `Authorization: Bearer <token>` header; otherwise it returns 401.
- **Errors:** handlers return `Result<_, AppError>` (`error.rs`), which becomes a JSON `{ "error": "..." }` response. Internal error details are logged, never sent to the client.
- **CORS** (`cors.rs`): allows `http://tauri.localhost`, where the app's pages come from during `tauri android dev`.

| Endpoint | What it does |
|---|---|
| `GET /health`, `GET /health/db` | Server and database checks (no login) |
| `POST /api/login` | `{email, password}` → `{token, name}` |
| `GET /api/me` | Who the token belongs to |
| `GET /api/account`, `PUT /api/account/email`, `PUT /api/account/password` | `{email, name}`; change `{email, current_password}`; change `{current_password, new_password}` (8 to 128 characters) |
| `GET /api/shopping` | Unbought items, priority first |
| `POST /api/shopping` | Add `{item_name, quantity?, notes?, priority?}`; `added_by` comes from the login |
| `POST /api/shopping/got` | `{ids: [...]}` marks items bought; `got_by` comes from the login |
| `POST /api/shopping/bulk` | `{items: [names], notes?}` adds several items (quantity 1) with **one** activity alert; used by recipes |
| `PUT /api/shopping/{id}`, `DELETE /api/shopping/{id}` | Edit `{item_name, quantity, notes, priority}` or delete an item nobody has bought yet (no alerts) |
| `GET /api/chores` | Unfinished chores, soonest first, each with `last_done_by`/`last_done_at` (the previous occurrence: latest finished row with the same name and repeat) |
| `POST /api/chores` | Add `{chore_name, points?, notes?, kind, ...}` where kind is `once` + `due_date`, `weekly` + `weekday` (0 = Sunday), or `hours` + `every_hours` |
| `POST /api/chores/{id}/done` | Finish; optional `{done_by: "Mace"\|"Risa"}` says who gets the points (default: whoever is logged in). Creates the next occurrence if it repeats. Returns `{points, next_due, took_lead}` (`took_lead`: see Lead alerts) |
| `PUT /api/chores/{id}` | Edit an unfinished chore: same fields as adding (`once` needs no `due_date`), plus `next_due` (`YYYY-MM-DD`) |
| `DELETE /api/chores/{id}` | Delete an unfinished chore (added by mistake) |
| `POST /api/chores/{id}/defer` | Skip this occurrence of a repeating chore: no points, no alert; it moves to the date finishing would give → `{next_due}` |
| `GET /api/chores/points` | All-time points per person: `users.banked_points` plus their finished chores still in the table |
| `GET /api/frequent-chores`, `POST /api/frequent-chores` | The frequent chores menu, most used first: `[{id, name, points, notes, uses, last_done_at, last_done_by, mace_week, risa_week, my_last_at}]`; add `{name, points?, notes?}` |
| `PUT`/`DELETE /api/frequent-chores/{id}` | Edit (new points count from the next tap) or remove from the menu (points earned are kept) |
| `POST /api/frequent-chores/{id}/done`, `DELETE /api/frequent-done/{chore_id}` | Do it: points for whoever is logged in, at most once an hour each → `{chore_id, name, points}`; undo your own within 10 minutes |
| `GET`/`PUT /api/settings` | The logged-in person's server-side settings: `{frequent_alerts, lead_alerts}` |
| `POST /api/lead-alerts/{event_id}` | `{message}` (or null): the new chore points leader sends their held "You just lost the lead" alert, with the message added |
| `POST /api/location` | `{latitude, longitude, accuracy_m?}`; also deletes that person's reports older than 24 h |
| `GET /api/locations` | Newest report per person |
| `GET /api/events?after=<id>` | `{latest_id, events: [{id, message}]}`: what the *other* person did after event `id` (at most 20). Without `after`, only `latest_id` |
| `GET /api/bikes`, `POST /api/bikes` | All bikes (retired last); add `{owner, brand, model, year?, serial_number?, nickname?, color?}` |
| `PUT /api/bikes/{id}`, `DELETE /api/bikes/{id}` | Edit (same fields plus `retired`); delete only a bike with no tickets |
| `GET /api/bikes/{id}/tickets` | One bike's work history, newest first |
| `PUT /api/bikes/{id}/distance` | `{strava_bike_id, start_distance_m?}`: link a bike to a Strava bike (null unlinks); setting a starting total also records when |
| `GET /api/bikes/{id}/rides` | The bike's 30 most recent imported rides |
| `POST /api/rides/import` | The JSON pasted from Strava's activities page → `{imported, already_had, without_bike, new_distance_m, pages, unlinked}` (`pages` = `{page, of, activities}` from the paste's `page`, `perPage` and `total`, or null) |
| `GET /api/rides/last-year` | `[{name, distance_m}]` for Mace and Risa: rides in the last 365 days on bikes each owns (linked bikes only); used by the heads up display |
| `GET /api/rides/unlinked` | Strava bikes with imported rides that aren't linked to one of our bikes |
| `GET /api/parts` | Every stock row with its item's details (`item_id`, name, type...), A to Z, each with `reserved`, `reserved_ticket_id` and `on_bikes: [{bike_id, bike, count}]` |
| `GET`/`PUT`/`DELETE /api/parts/{id}` | One stock row; edit `{condition, owner, quantity, location?, price_cents?, notes?}` (`quantity` = free to use); delete one never reserved or installed (an item's last row deletes the item) |
| `POST /api/items` | `{item: {name, brand?, part_number?, type_id?, upc?}, stock: {...as above}}` → `{item_id, part_id}` |
| `GET`/`PUT`/`DELETE /api/items/{id}` | `{item, stock: [Part], installed: [{bike_part_id, bike_id, bike, position, condition, owner, installed_by, installed_at, ticket_id}], average_price_cents, bought_with_price}`; edit the item's details; delete one none of whose stock was ever reserved or installed |
| `POST /api/items/{id}/stock`, `POST /api/items/{id}/merge` | Add stock (merged into a row with the same condition, owner, price and location) → `{item_id, part_id}`; `{from_item_id}` moves that item's stock here and deletes it |
| `GET /api/part-types`, `POST /api/part-types`, `PUT`/`DELETE /api/part-types/{id}` | Part types `[{id, name, positioned, used}]`; add or edit `{name, positioned}`; delete unused |
| `GET /api/upc/{code}` | `{upc, existing: Item \| null, found: {name, brand, part_number} \| null, problem}`: our item with that barcode, else the online lookup |
| `POST /api/bike-tickets/{id}/parts`, `DELETE /api/ticket-parts/{id}` | Reserve one of an item `{part_id, position?}` (`front`/`rear`, required for positioned types) on an unfinished ticket; take a reserved one back off (both return the ticket) |
| `GET /api/bikes/{id}/parts`, `POST /api/bikes/{id}/parts` | The bike's parts, current and past; install one from the inventory `{part_id, position?, replaced: [{bike_part_id, to}]}` |
| `POST /api/bike-parts/{id}/remove` | `{to: "discarded" \| condition}` takes a part off a bike |
| `GET /api/bike-tasks`, `POST /api/bike-tasks`, `PUT`/`DELETE /api/bike-tasks/{id}` | The labor list; add `{name, category?}` (an existing name gets the new category); edit (rename or recategorize); delete only unused tasks |
| `GET /api/bike-tickets`, `POST /api/bike-tickets` | The repair queue (unfinished tickets); create `{bike_id, notes?, needed_by?, labor: [{name, note?}], notify?}` (`notify` defaults to true) |
| `GET`/`PUT`/`DELETE /api/bike-tickets/{id}` | One ticket; edit `{bike_id, notes, needed_by}` or delete, both only while not done |
| `POST /api/bike-tickets/{id}/status` | `{status_id, done_by?, notify?, replaced?}`: any status from the list; Done records who and when and installs the ticket's reserved parts (`replaced` says what happened to parts they replace), any other status on a done ticket reopens it |
| `GET /api/bike-statuses`, `POST /api/bike-statuses` | Statuses `[{id, name, stage, builtin_stage, used}]`, in menu order (Done last); add `{name, stage: "open"\|"in_progress"}` |
| `PUT`/`DELETE /api/bike-statuses/{id}`, `POST /api/bike-statuses/order` | Rename (built-ins keep their stage) or delete an unused added status; `{ids: [...]}` sets the order |
| `POST /api/bike-tickets/{id}/labor` | Add a labor item `{name, note?}` to an unfinished ticket |
| `POST /api/bike-labor/{id}`, `DELETE /api/bike-labor/{id}` | Tick an item `{done: true/false}` (the first tick moves an open ticket to in progress); remove it |
| `PUT /api/bike-labor/{id}/note` | `{note}` sets or clears an item's note (unfinished tickets only) |
| `GET /api/hud/trains` | The heads up display's train board: `{directions: [{label, departures: [{time, live, destination, route, problem}]}], alerts: [{text, stop_closed}], stale, problem}` (38th Street Station, both platforms; cached 30 s) |
| `GET /api/hud/weather` | Weather for 55406: `{current: {temp, feels_like, code, is_day, wind_mph}, hours: [{time, temp, code, rain_chance}] (17, from the current hour), days: [{date, high, low, code, rain_chance, sunrise, sunset}] (today, tomorrow), stale}` (°F, WMO codes; cached 10 min), or `{problem}` |
| `GET /api/storage` | Database size: `{used_bytes, limit_bytes, folks_bytes, tables: [{name, rows, bytes}], shopping_cleanup, rides_cleanup, chores_cleanup}` (the last three: rows each cleanup would delete) |
| `POST /api/cleanup/shopping`, `/rides`, `/chores` | Delete bought items older than 30 days, rides over 365 days old from before their bike's starting distance, or chores finished over 30 days ago (points banked first); then `OPTIMIZE TABLE` → `{deleted}` |
| `GET /api/recipes`, `POST /api/recipes` | All recipes `[{id, title}]`, A to Z; add `{title, source?, body?}` |
| `GET`/`PUT`/`DELETE /api/recipes/{id}` | One recipe `{id, title, source, body, added_by}`; edit (same fields) or delete. No alerts |

### The website (`web/`)
**Astro**, built as static files (`npm run build` → `web/dist`). Data loads in the browser with `fetch`; there is no server-side rendering.

- `layouts/Layout.astro`: page shell and styles (phone-first, automatic dark mode). Sends logged-out visitors to `/login` unless the page passes `requireAuth={false}`.
- `pages/`: `index` (grid of buttons, `components/TileGrid.astro`; a tile with a `badge` id gets a count bubble, which the Bike shop and Repair queue tiles use for the repair queue, via `lib/bikes/queue-count.ts`), `shopping`, `chores`, `bikes/` (the bike shop, see below), `recipes/` (see below), `where` (location sharing), `hud` (the kitchen heads up display, see below), `transit` (the same trains for phones and laptops, see below), `settings` (notifications, chore alerts (frequent chores, losing the lead), bike reminders, Account (email and password), and the Database section: `components/DatabaseSettings.astro`), `login`. `PageHeader` shows breadcrumbs ("Home ‹ Bike shop ‹ Repair queue"): pass `trail`, the pages between Home and this one; the last crumb follows the h1 if a page renames it.
- `lib/api.ts`: `fetch` wrapper that adds the token and turns errors into exceptions. A rejected saved token logs you out.
- `lib/auth.ts`: token and name in `localStorage`.
- `lib/tauri.ts`: `inTauri()` tells the app from a browser; `openExternal()` opens links outside the app.
- `lib/location.ts`: gets the position (Tauri plugin in the app, browser API on laptops) and posts it.
- `lib/background.ts`: calls the background-location plugin.
- `lib/activity.ts`: `ensureActivityAlerts()` switches on activity alerts in the background job (see Notifications).
- `layouts/Layout.astro` runs two phone tasks on every logged-in page load: `refreshRemindersIfStale()` and `ensureActivityAlerts()`. Both do nothing in a browser.
- Item text is always set with `textContent`, never `innerHTML`. The exceptions are bike ticket notes and recipes, which are formatted HTML that the server cleans before storing (`server/src/rich_text.rs`).

### Chores
**Each row in `chores` is one occurrence.** Finishing sets `done_by` and `date_complete`; if the chore repeats, the server inserts the next occurrence in the same transaction (`server/src/chores/finish.rs`, with `SELECT ... FOR UPDATE` so two phones can't both finish it). Only one occurrence of a recurring chore exists at a time, so the list never shows a pile of future "Take out trash".

- **Types**, stored as the old app did: one-time = `repeats_every_hours` 0; weekly = `repeats_day_of_week` 0–6 (Sunday = 0); every N hours = `repeats_every_hours` N. `Repeat` in `chores/mod.rs` converts both ways.
- **Next due date** (`chores/schedule.rs`) keeps the original rhythm: a Saturday chore finished early or late comes back on the next Saturday after its due date, skipping occurrences that have passed. Every-N-hours chores add N hours to the due time. Days are counted in the home timezone (`TIMEZONE`, default `America/Chicago`), and due dates are stored as midnight at home.
- **Last done:** repeating chores show "Last done 3 days ago by Risa". Occurrences aren't linked, so it's the latest finished row with the same name and repeat (`LAST_DONE` in `chores/row.rs`); renaming a chore starts afresh.
- **Defer** (`chores/defer.rs`, a button in the edit form for repeating chores): no points; the same row moves to `schedule::next_due`, exactly where finishing would put the next occurrence.
- **Editing** (`chores/edit.rs`): only unfinished chores. An unchanged next-due date keeps the exact due time; a new date means midnight at home; a weekly chore moves to its weekday on or after the chosen date. Input checks shared with adding are in `chores/validate.rs`.
- **Tests:** `cargo test -p server` runs `chores/schedule_tests.rs` (early/late finishes, daylight saving) and `chores/edit_tests.rs`. Add a test when changing the date maths.
- **Old data:** the old app saved due dates as midnight *UTC*. Reading converts any due date at exactly 00:00:00 UTC to midnight at home on that date (`chores/row.rs`). It also used MySQL's zero date, read as NULL.
- **Points** are set per chore by how annoying it is (default 10); a person's total is `users.banked_points` plus the points of their finished chores still in the table (`chores/points.rs`). Each finished row keeps the points it earned, so editing a chore's points only affects later occurrences. Redeeming points is planned but not built (nothing records spending yet).
- **Frequent chores** (`server/src/frequent/`, `components/FrequentChores.astro`): a menu of things done too often to schedule (Dishes, Laundry), added in the chore form with Repeats → "Frequent". "Done" saves an ordinary finished row in `chores` (with `frequent_id`) for whoever is logged in, so the points totals include it; the item stays. Each person can do each item once an hour (`tap.rs`, against double taps), and Undo appears for 30 seconds (the server allows 10 minutes). Each item shows when it was last done and by whom, and each person's count for the last 7 days; most used first. No reminders. Alerts ("Mace did Dishes (+5)") are on unless turned off, per person on Settings (`components/ChoreAlertSettings.astro`, stored in `user_settings`): events have `kind` = `frequent`, and `GET /api/events` leaves them out for anyone who turned them off (no `user_settings` row = on).
- **Lead alerts** (`server/src/lead/`, `lib/lead.ts`): after a chore Done or a frequent chore tap, `lead::check` compares the totals with who last led (`chore_lead`, one row). Ties change nothing, so passing through a tie, or leaving a 0–0 start, still counts. If the person acting took the lead, the reply has `took_lead: {event_id, from, gap, last_message}`, and the page plays a "You took the lead!" animation with a box for an optional message (pre-filled with their last one). The other person's alert, "You just lost the lead by N points." plus the message, is recorded straight away but held (`events.hold_until`, 5 minutes) until Send/Skip; if neither, it goes out with the fixed text when the hold runs out. If the person acting gave the other person the lead ("done by" them), nobody is alerted. Undoing a frequent tap cancels its lead alert and quietly puts the lead back (`lead/undo.rs`). Opt-out per person on Settings → Chore alerts (`user_settings.lead_alerts`, on by default). No limit on how often.
- Anyone can do any chore (no assignment). Tapping **Done** asks "Done by: Me / <other person>", so you can tick off a chore the other person did and they get the points.
- **Page:** points panel ("Your points" / the other person's), a collapsible form (`components/ChoreForm.astro`, for adding, and for editing when a chore card is tapped anywhere but its buttons (`editOnTap` in `lib/chores.ts` sends an `edit-chore` or `edit-frequent` event); Delete is in the form while editing), then Overdue (on fire: `components/chore-fire.css`, calmer with "reduce motion"), Today and Upcoming. Grouping is by day at home, in `lib/chores.ts`.
- **Reminders** (`lib/reminders.ts`): on the phone, for the next 7 mornings at 7am, one "Chores due today" and one "🔥 N overdue chores" notification, with fixed ids (2000+day, 3000+day) so each run replaces the last. They're rescheduled when the chores page loads or changes, when notifications are turned on, and on any page load if the last run was over 30 minutes ago. Both phones get them.

### Bike shop
Repair tickets for our bikes. Pages are in `web/src/pages/bikes/`, a grid like the home page: **Repair queue**, **New work request** (`request`), **Bikes**, **Inventory** (its "＋ Add item" link opens `add-item`), **Import rides**, **Bike shop settings** (`settings`, a grid of **Statuses**, **Labor list** and **Part types**), plus `bike/?id=` (one bike: distance, rides and work history) and `ticket/?id=` (one repair ticket with its Status menu, plus, while it isn't done, an editable Notes box above Labor and a "＋ Add labor" button under it that opens the picker (both moved inside the card); Edit and Delete). The server code is `server/src/bikes/` (one small file per job) and `routes/bike*.rs`.

- **Bikes** belong to Mace or Risa, and either person can request or do work on any bike. The Bikes page lists them and adds new ones; tapping a bike's card opens its page, which has "＋ New work request" and Edit. Retiring a bike (in its edit form) hides it but keeps its history; only a bike with no tickets can be deleted.
- **A ticket** is a bike, formatted notes, an optional needed-by date, and **labor** line items.
- **Statuses** (`bike_statuses`, `bikes/statuses.rs`, `status_edit.rs`; edited on the Statuses page, or added from a ticket's Status menu with "＋ New status…"): the built-ins Open, In progress and Done, plus any added ("Waiting for parts"). Each has a **stage**, and `bike_tickets.status` stays that stage, so all the rules below use stages: an added status counts as not started (`open`) or `in_progress`, and only the built-in Done finishes a ticket. `bike_tickets.status_id` is the chosen status, NULL meaning the built-in one for the stage (so code that only changes the stage sets it to NULL). Built-ins can be renamed but not deleted; an added one can be deleted only while no ticket uses it. Items are ticked off one at a time (recording who and when), and the first tick moves an open ticket to in progress. **Done** asks "Done by: Me / <other person>", like chores. A done ticket can be reopened, but not edited or deleted.
- **Picking labor** (`components/bikes/LaborPicker.astro`): checkboxes in a fold-out section per category (each shows how many are ticked) plus a box for a new task, added in one go; each item then has its own note box in the form (saved straight away when editing a ticket).
- **Labor list:** `bike_tasks` is a shared list of common tasks, by category. A new name typed on a ticket is added automatically (under "Other"); the Labor list page edits names and categories. Labor items point to their task, so **renaming a task renames it on every ticket**, past work included. Seeded with 17 common tasks.
- **Parts inventory** (`server/src/parts/`, pages `inventory/` (the list), `inventory/item/?id=`, `add-item`, `part-types`; tables below):
  - An **item** is the product: name, brand, model/part number, **type** and UPC (`items`; **one UPC = one item**). Its **stock** is rows in `parts`, each with a **condition** (New, Good, Fair, For parts, Unspecified), **owner** (Mace, Risa or Communal), quantity, price each (per piece, not the total), location and notes. So the same chain bought again at a new price is a second row of the same item. No photos (5 MB database).
  - **Adding stock** that matches a row's condition, owner, price and location adds to that row's quantity (`queries::add_stock`); anything else makes a new row. A part taken off a bike goes back the same way.
  - **The item page** (`pages/bikes/inventory/item.astro`, or `?upc=` to find one) shows the details (Edit changes them everywhere, past installs included), the average price per item (`parts/average.rs`: each row's price weighted by the pieces bought at it, whether in stock, reserved, on a bike or thrown away; a piece put back after coming off a bike counts once), a Stock table of every row (Edit, Delete), "On bikes now", "＋ Add stock" and "Merge a duplicate" (for the same part entered twice without a UPC; `parts/merge.rs`). The inventory list shows one card per item.
  - **Choosing a part** (`partPicker` in `lib/bikes/part-ui.ts`) shows each item once; if it has several rows in stock, it asks which, starting on the bike owner's own stock, then Communal.
  - **Quantity is what's free to use.** Adding a part to a ticket (ticket page, Parts → "＋ Add part") *reserves* one: it leaves `quantity` at once and shows as "N on repair ticket" in the inventory. Removing it from the ticket, or deleting the ticket, puts it back. **Marking the ticket Done installs** its reserved parts on the bike (`parts/install.rs`). Reopening a done ticket leaves installed parts on the bike; parts added after that are installed at the next Done.
  - **The type decides what a part replaces:** a bike has one current part per type, so a new Chain replaces the old Chain. Types marked **Front or rear** (`part_types.positioned`: Brake, Brake pads, Brake rotor, Tire, Tube to start; set on the Part types page) ask which end when a part goes on a ticket or a bike (`whichEnd` in `part-ui.ts`, checked by `parts/position.rs`), and only replace the part of that type at the same end. Before that happens the page asks what became of the old part (`fateRows` in `lib/bikes/part-ui.ts`): back into the inventory as a new item in a chosen condition, or thrown away (`parts/remove.rs`). Parts without a type replace nothing.
  - **A bike's page** lists its current parts with the miles each has done (the bike's distance is recorded at install and removal), "＋ Add part" straight from the inventory (no ticket), Remove, and Past parts.
  - **Alerts:** installing a **communal** part alerts the other person ("Mace used communal KMC X11 chain on Risa's Surly", `parts/alert.rs`); adding stock never does.
  - **Add item:** *Scan UPC* (phone app ≥ 0.3.0: Tauri's barcode-scanner plugin, `lib/bikes/scan.ts`), a UPC box (laptops, or typing), or *Enter manually*. `GET /api/upc/{code}` first checks our items (a barcode we have goes to that item's page, to add stock there), then **UPCitemdb's free trial API** (`parts/upc.rs`, no key, about 100 lookups a day, weak on small brands). Typing a name offers existing items with similar names ("Same as one of these?"). A scanned item is assumed New. Coming from a ticket or a bike ("Not in the inventory?"), `?ticket=` / `?install=` is passed through Add item and the item page, and the stock chosen or added goes straight there (`lib/bikes/use-stock.ts`). Codes are stored as 12-digit UPCs (a 13-digit EAN with a leading 0 is trimmed).
  - Outgoing HTTPS (the UPC lookup) uses `reqwest` with rustls on **ring**, installed as the crypto provider in `main.rs`; this avoids building the aws-lc C library.
- **Notes** use a small toolbar (`components/bikes/RichText.astro`: bold, italic, underline, lists, links; no images, because of the 5 MB database). The server keeps only those tags with **ammonia** (`rich_text.rs` with `Kind::Notes`, tested in `rich_text_tests.rs`), so nothing harmful reaches the other person's page.
- **Queue order:** by needed-by date (soonest first), then undated work, oldest first. There's no priority field: the date is the priority.
- **Alerts:** creating a ticket ("Mace requested work on Risa's Surly Cross-Check: Lube chain") and finishing one go through activity alerts. Each has a checkbox, ticked by default: "Send notification of assigned bike" on the Request work form, and "Send notification of finished bike" next to Done by. Unticked, the page sends `notify: false` and no alert is recorded. Editing a ticket never alerts.
- **Reminders** (`lib/bikes/reminders.ts`): opt in on the Settings page (stored per phone). At 7am on the needed-by day, and every morning after until it's done, one "🚲 Bike work needed" notification, ids 4000 + day.
- Ticket cards are drawn by `lib/bikes/ticket-card.ts` (styles in `ticket-card.css`). In the queue they're brief (bike, status, needed-by, requested by, "Labor: 1 of 3 done", and the whole card opens the ticket); on a bike's page they also show notes, labor (which can be ticked) and parts, with a **View** link; the ticket page passes `{ deleted }` to get the buttons.
- **Distance from Strava, by copy and paste** (not the Strava API: new API apps are limited to one person, and its rules only allow showing someone's data to that person). On the **Import rides** page you paste the JSON of the `training_activities` request from Strava's My Activities page (instructions are on the page). `server/src/rides/parse.rs` keeps only each ride's id, bike number, distance, date, name and type; rides without a bike are skipped, and a ride imported twice counts once. Never store or automate a Strava login: this only works because a person copies their own data.
  - Strava gives only a number for each bike, so the first time a new one appears the Import page asks which of our bikes it is (`bikes.strava_bike_id`, unique).
  - **A bike's distance = its starting distance + rides that started after that was set** (`SELECT_BIKE` in `bikes/queries.rs`). The starting distance is copied from Strava's gear page on the bike's page, so rides from before it are listed but never double-counted.
  - Distances are stored in metres and shown in miles (`miles()` in `lib/bikes/types.ts`).
  - Next step (not built): maintenance intervals per labor task ("Lube chain every 300 mi"), using distance since the task was last done on a ticket.

### Heads up display
A full-screen kitchen screen (`pages/hud.astro`, tile "Heads up display"; an iPad in landscape now, maybe a Raspberry Pi later). Log in on the device once as either person; the wording is neutral. `Layout`'s `wide` prop drops the phone-sized column. A grid of tiles: the time and date, a score table (columns Chores, the all-time points, and "Miles 365", ridden on their own bikes in the last 365 days from imported rides; rows Risa and Mace, the leader's number in green with the gap, "+5"), the next 5 chores (`lib/hud/chores.ts`: Overdue in orange with 🔥, Today, Tomorrow, then weekday or date; "All chores ›" opens the chores page), the weather, and live trains. The screen stays awake (`lib/wake-lock.ts`). **At night (11pm–6am, by the device's clock)** it dims and stops asking for trains, weather and points.

- **Trains** (`server/src/transit/`, `lib/hud/trains.ts`): Metro Transit's public NexTrip JSON for 38th Street Station's two platforms (`STOPS` in `transit/mod.rs`: 51429 northbound, 51414 southbound). No key and no published rate limit, so our server fetches each stop **at most every 30 seconds**, however many screens are open (`transit/cache.rs`); after a failure it shows the last good reply for up to 5 minutes, marked stale, and waits 30 seconds before trying again. Screens never call Metro Transit themselves. (The GTFS-realtime `.pb` feed covers the whole network; the JSON is all we need.)
- **Weather** (`server/src/weather/`, `lib/hud/weather.ts`): [Open-Meteo](https://open-meteo.com/en/docs), free for non-commercial use with no key; its limits are 10,000 calls a day and 600 a minute ([terms](https://open-meteo.com/en/terms); the reply headers say `X-RateLimit-Limit: 600`). Zip 55406 is stored as coordinates (`LATITUDE`/`LONGITUDE` in `weather/mod.rs`), since Open-Meteo works by position. Our server fetches at most every 10 minutes (`weather/cache.rs`; Open-Meteo's current conditions update every 15) and keeps the last good forecast for 2 hours if it's down (marked stale). The tile shows now (temperature, feels like, wind, today's high and low, sunrise and sunset), then every 2 hours for the next 16, with rain chances of 20% or more. No multi-day forecast, to save room.
- **Transit page** (`pages/transit.astro`, tile "Transit"): the same board at phone size, for checking away from the kitchen; refreshes every 30 s while showing (our cache means no extra requests to Metro Transit). **Service alerts are only here**, in a red fold-out above the station name ("2 service alerts"; a closed stop says so in the summary). The board's styles are shared (`lib/hud/trains.css`, sized in em; each page sets the base size; the directions stack on narrow screens).
- Each direction shows the next 3 trains you can still make (plus one you can't, greyed) on the Transit page, and just the next 3 you can make on the heads up display, as "4 min" and the clock time, with a cue from the walk to the station (12 min walking, 8 running): "Leave by 8:30", "Leave now", "Run!", "Too late". Timetable-only times say "scheduled"; skipped or cancelled trips are highlighted in red. Countdowns tick on the page between fetches (the display asks every 30 s).
- **Sources** for the API and its (lack of) limits, checked Dec 2026: [Metro Transit API docs (Swagger; NexTrip v2 spec at `/swagger/docs/v2/nextrip`)](https://svc.metrotransit.org/swagger/index.html), [Metro Transit GTFS extensions](https://www.metrotransit.org/resources/gtfs-extensions/), [NexTrip terms (the SMS service; nothing on API limits)](https://metrotransit.org/nextrip-terms), and a third-party summary saying no numeric limits are published: [apis.io, Metro Transit rate limits](https://apis.io/rate-limits/metro-transit/metro-transit-rate-limits/). If Metro Transit ever publishes limits, adjust `FRESH` in `transit/cache.rs`.

### Recipes
A title, an optional source link and formatted instructions. Pages are in `web/src/pages/recipes/`: the list (`index`, A to Z, with a search box that filters titles in the page, ignoring case and accents), one recipe (`recipe/?id=`) and the add/edit form (`edit/`, `edit/?id=`, with Delete). Server code is `server/src/recipes/` and `routes/recipes.rs`. Either person can edit or delete any recipe; recipes never send alerts.

- **Editor:** `RichText.astro` with `headings` (H2, H3, and Text to go back to a paragraph; the recipe page's h1 is the title) and `richPaste`: pasting from a website keeps headings, paragraphs, lists, bold, italic and links, and drops the rest (`lib/rich-paste.ts`). Without `richPaste` (ticket notes) pasting is plain text. The server cleans it again with `rich_text::clean(.., Kind::Recipe)`, which also allows h2/h3 and up to 60,000 characters.
- **Crossing off:** tapping any list item (ingredient or step) strikes it through and dims it (`lib/recipes/recipe.css`). This is deliberately **not saved**: refreshing the page clears it. Links in the recipe open outside the app.
- **Text size:** A− / A+ next to the title (`lib/recipes/text-size.ts`, six steps, saved per device in `localStorage`). Zooming is off on that page (`Layout`'s `noZoom` prop), so the buttons are the way to make text bigger. `PageHeader` has an `actions` slot for controls in line with the title.
- **Screen stays on** while a recipe is open (`lib/wake-lock.ts`, shared with the heads up display, the browser's Screen Wake Lock, asked for again when you come back to the page). Where the WebView doesn't support it, the screen sleeps as usual.
- **Add to shopping list** (`lib/recipes/shopping.ts`): a checkbox for each bulleted item (or every list item if there are no bullets), sent to `POST /api/shopping/bulk` with notes "For <recipe>", so the other person gets one alert ("Mace added Flour, Eggs and 3 more to the shopping list").

### The Android app (`web/src-tauri/`)
A **Tauri 2** app. In release builds it opens the Heroku site (`build.frontendDist` in `tauri.conf.json` is the Heroku URL), so **website changes reach the phones with a normal Heroku deploy**, without reinstalling. The site is served with `Cache-Control: no-cache` (`server/src/routes/web_files.rs`), so the app checks for a new version whenever it loads a page. An app left open in the background keeps showing the page it has until it's swiped away and reopened, or until you move to another page. A new APK is only needed when Rust, Kotlin, plugins, permissions or Tauri config change.

- `src/lib.rs` registers the plugins: `notification` (phone notifications), `opener` (open Maps), `geolocation` (location while the app is open), `barcode-scanner` (phones only, `#[cfg(mobile)]`; brings the CAMERA permission with it) and our own `background-location`.
- `capabilities/default.json` (local pages, used in dev) and `capabilities/remote.json` (the Heroku site, used in release) list exactly what pages may ask the phone to do. A new plugin command must be added to **both**.
- The app is called **RM** on the phone (`productName` in `tauri.conf.json`, and `gen/android/app/src/main/res/values/strings.xml`, which isn't regenerated automatically). Its package ID stays `com.lucasmace.household`: changing that would make Android treat it as a different app.
- **Icon:** a black "RM" monogram on white, drawn as shapes in `icons/source/rm-icon.svg`. After editing it, regenerate every size (including Android's adaptive icon in `gen/android/.../res/mipmap-*`) with `npm run tauri icon src-tauri/icons/source/rm-icon.svg` in `web/`, then build a new APK. Keep the letters inside the middle ~55%, because Pixels crop app icons to a circle. The website's `public/favicon.svg` is the same design with bigger letters; update it to match.
- `gen/android/` is the generated Android Gradle project. It's committed, and has these manual edits: release signing in `app/build.gradle.kts`; the `USE_EXACT_ALARM` permission in `app/src/main/AndroidManifest.xml`; `android.enableR8.fullMode=false` in `gradle.properties` (R8's newer "full mode" deleted code that libraries create by name, so the release app crashed on launch); and two `-dontwarn java.beans...` lines in `app/proguard-rules.pro`, which that mode needs. **Re-running `tauri android init` would overwrite them**, so re-add them if you ever regenerate.

### Notifications
Tauri's notification plugin is in the app (since 0.1.1), so new notification features are **website code** and ship with a Heroku deploy, without a new APK.

- `web/src/lib/notifications.ts`: `ensureNotificationPermission()`, `notifyNow(title, body)`, `notifyAt(date, title, body, id)`. Only call them when `inTauri()` is true.
- Scheduled notifications are stored by Android, so they fire with the app closed, offline, or after a restart (the plugin re-schedules them on boot). Use a stable `id` per reminder (a 32-bit integer, e.g. the chore's database id), so rescheduling replaces it rather than duplicating it.
- `USE_EXACT_ALARM` (app manifest) makes them fire on time; without it Android may delay them.
- Both capability files allow the plugin's default commands plus `create-channel`, so reminders can later get their own categories (channels) in Android settings without a new APK.
- `components/NotificationSettings.astro` (on the Settings page) turns notifications on and sends a one-minute test. In a browser it just says notifications are in the phone app.
- **Activity alerts** ("Risa added Milk to the shopping list", "Mace finished Take out trash (+15)") tell each person what the other did, even with the app closed. No Firebase is needed:
  1. The server records an event when someone adds a shopping item, marks items bought, adds a chore or finishes one (`events::record` in those handlers, `server/src/events/`). Recording is best effort: if it fails, the action still succeeds.
  2. The plugin's 15-minute background job asks `GET /api/events?after=<last seen>` and shows each event as a notification (`ActivityAlerts.kt`, `Notifier.kt`), with id 100000 + event id, in its own **Household activity** channel. A phone's first check only records where things stand, so it doesn't announce old history.
  3. They're switched on by `ensureActivityAlerts()` once notifications are allowed (Settings page, or any page load), and off by logging out.
  - **They arrive up to ~15 minutes late,** like background location.
  - **To announce a new kind of action,** call `events::record(&state.pool, user.id, message).await` in its handler. That's server code only: no new APK.

### Background location plugin (`web/src-tauri/plugins/background-location/`)
Our own Tauri plugin. The Rust side (`src/lib.rs`) only registers the Kotlin code; the page calls Kotlin commands directly with `invoke("plugin:background-location|<command>")`.

Despite the name, it now runs both background tasks: location sharing and activity alerts. Each has its own switch.

- `BackgroundLocationPlugin.kt`: commands `start` / `stop` (location sharing on/off), `watch` (activity alerts on), `reset` (logging out: everything off, login forgotten), `status` (`{enabled, allTheTime, alerts}`, where `enabled` means location sharing), `settings` (opens the app's Android settings page). `start` and `watch` take `{token, apiUrl}`.
- `Schedule.kt`: Android **WorkManager** runs `BackgroundWorker` every 15 minutes (Android's minimum) when online, while either switch is on, and cancels it when both are off. The schedule survives app closes and reboots.
- `BackgroundWorker.kt`: runs `LocationReport.kt` (reads the location in battery-saving mode with Google's fused provider and POSTs it to `/api/location`) and `ActivityAlerts.kt` (see Notifications), whichever are switched on.
- `Http.kt`: a small HTTP helper. `Notifier.kt` shows an alert; its status-bar icon is `res/drawable/ic_stat_household_activity.xml` (the RM shapes).
- `Prefs.kt`: token, server address, both switches and the last event seen, in app-private SharedPreferences. The job runs without the web page, so it can't use the page's login.
- `Permissions.kt`: checks location permissions. Background reports need **"Allow all the time"**, which Android only offers in Settings, not as a pop-up.
- There is **no permanent notification**. Android may delay the job when the battery is low or the phone has been idle.
- Logging out of the app stops background sharing and alerts.
- New commands must also be listed in `build.rs` and `permissions/default.toml`.
- **Release builds shrink the code with R8**, which deletes anything it thinks is unused. If a release APK crashes or does nothing where the dev app works, suspect R8 first: `adb logcat -b crash` usually shows a `NoSuchMethodException` or `ClassNotFoundException`. WorkManager creates `BackgroundWorker` by name at run time, so `android/consumer-rules.pro` keeps it; without that rule the release job silently does nothing (debug builds aren't shrunk, so live reload won't show it). A new class that Android or WorkManager creates by name needs a rule there too.

## Database

The JawsDB MySQL database is used only by this app (the server, the website and the phone apps); the old Express app is retired, so schema changes no longer need to suit it. Its data formats are still in old rows (see Chores and `shopping_list`). The folks tables stay untouched.

- Migrations live in `server/migrations/` as numbered `.sql` files. The server applies new ones on startup and records them in `_sqlx_migrations`. To change the schema, **add a new file** (e.g. `20270105120000_create_chores_v2.sql`); never edit one that has already run.
- `users`: `email_address` (unique, ignoring case), `password_hash` (argon2), `banked_points` (points from cleaned-up chores), `display_name` (`ENUM('Risa','Mace')`). Account 1 is Mace, account 3 is Risa, and account 2 is an old test account with no `display_name`, so it can't log in here.
- `shopping_list`: `added_by` and `got_by` are `ENUM('Risa','Mace')`. `date_complete` defaults to MySQL's "zero date" `0000-00-00 00:00:00`, which Rust's date types reject: don't select it without handling it (e.g. `NULLIF`).
- `locations`: one row per report; only the last 24 hours per person are kept.
- `events`: activity alerts (`user_id`, `message`, `kind`: activity/frequent/lead, `hold_until`, `created_at`); rows older than 7 days are deleted when new ones are added. `GET /api/events` never moves a phone past a held event (`latest_id` stops just before it), so it's picked up once released.
- `frequent_chores` (unique `name`, `points`, `notes`, `added_by`); `chores.frequent_id` (nullable, set NULL if the item is deleted) links each tap to its item. `user_settings` (`user_id`, `frequent_alerts`, `lead_alerts`, `lead_message`): per-person settings the server acts on. `chore_lead` (`leader`): who last led in chore points.
- Bike shop: `bikes` (with `strava_bike_id`, `start_distance_m`, `start_distance_at`), `bike_rides` (imported rides, about 100 bytes each), `bike_tickets` (status ENUM `open`/`in_progress`/`done`, `needed_by` DATE), `bike_ticket_labor` (deleted with its ticket), `bike_tasks` (unique `name`), `bike_statuses` (`stage`, `position`, `builtin_stage` set on the three built-ins; tickets point to one with `status_id`).
- Parts: `part_types` (unique `name`, `positioned`), `items` (unique `upc`, `type_id`), `parts` (stock rows: `item_id`, `part_condition` because `condition` is a reserved word; `owner` ENUM with `Communal`; `quantity` = free), `ticket_parts` (reservations; `position`; `installed_at` set at Done; deleted with the ticket) and `bike_parts` (installs: `position`, `installed_*`, `removed_*`, `removed_to` inventory/discarded; `removed_at` NULL = on the bike now).
- `recipes`: `title`, `source`, `body` (cleaned HTML, TEXT), `added_by`, `created_at`, `updated_at`.
- ENUM columns are selected with `CAST(col AS CHAR)` so they map to a Rust `String`.
- **JawsDB's free plan is limited to 5 MB**, so avoid tables that grow without limit. Settings → Database shows the usage (`server/src/storage/`): it reads `information_schema` with `information_schema_stats_expiry = 0`, because MySQL 8 otherwise caches those numbers for a day. The folks app's tables are left out of the list (`FOLKS_TABLES`) but counted in the total. Every InnoDB table and index takes at least 16 KB, so most of the space is fixed cost per table.
- **Cleanups** (`storage/cleanup.rs`, buttons on Settings): bought shopping items older than 30 days (the old app's undated ones count as old), rides from before their bike's starting distance (same rule as the distance sum) that are also over 365 days old (the heads up display's Miles counts every ride of the last year; re-importing an old page brings them back), and finished chores over 30 days old (`storage/chores.rs`: in one transaction with one cutoff time, it adds each person's points from those rows to `users.banked_points`, then deletes them, so totals never change; the last 30 days stay because "Last done", the frequent chores' stats and Undo read them). Each ends with `OPTIMIZE TABLE`, since deleting alone leaves the space inside the table. Any other way of deleting finished chores must bank their points the same way. **Never** add a cleanup for the folks tables.

## Local development

**One-time setup** (already done on this Mac): Rust, Node, Android Studio with SDK, NDK and command-line tools, Rust Android targets, and these lines in `~/.zshrc`: `JAVA_HOME` (Android Studio's bundled Java), `ANDROID_HOME`, `NDK_HOME`, and `platform-tools` on `PATH`. A terminal opened before those were added won't find `adb`; run `source ~/.zshrc`.

**`.env`** (copy `.env.example`): `DATABASE_URL` (same as Heroku's `JAWSDB_URL`), `PORT=3000` (the web server's port, *not* MySQL's 3306), and `JWT_SECRET`. It's the **live** database.

**Run the server:** `cargo run -p server` from the repo root → http://localhost:3000. It serves `web/dist`, so run `npm run build` in `web/` first to see current pages.

**Work on the website:** `cd web && npm run dev` starts both the Rust server and the Astro dev site (`web/scripts/dev.mjs`; Ctrl+C stops both) → http://localhost:4321. Pages reload as you edit, and `/api` is forwarded to the Rust server. Rust changes still need a restart. `npm run dev:web` starts only the Astro site (when the server is already running elsewhere); `tauri android dev` uses that one, so the phone flow below still runs the server in its own tab.

**Run the app on a phone with live reload:**
1. Plug in a Pixel with USB debugging on; `adb devices` should list it.
2. Tab 1: `cargo run -p server`.
3. Tab 2: `cd web && npm run tauri android dev`. Pick the Wi-Fi address if asked; the phone must be on the same Wi-Fi.

This installs a separate **debug** app (`com.lucasmace.household.debug`) next to the real one. In dev the page comes from `tauri.localhost`, and Android drops POST bodies sent to that address, so the dev command sets `PUBLIC_API_URL` to the Mac's address. Live reload connects to the Mac on port 1421 (see `astro.config.mjs`). The debug app's background job also reports to the Mac, so it only works while the server is running.

**Phone logs:** `adb logcat -s BackgroundLocation` shows background reports; pages' console errors appear as `Tauri/Console` in the dev terminal.

**Checks before committing:** `cargo build -p server` (no warnings), `cargo test -p server`, and `npx astro check` plus `npm run build` in `web/`.

## Adding a feature (e.g. finances)

1. **Database:** a new migration file in `server/migrations/`.
2. **Server:** a module like `server/src/finances/` with `mod.rs` (types, validation) and `queries.rs` (SQL); handlers in `server/src/routes/finances.rs` taking `AuthUser`; routes in `routes/mod.rs`; the module declared in `main.rs`. Copy the shopping list's, chores' or bike shop's pattern, and keep files around 60 lines.
3. **Website:** a new page in `web/src/pages/`, components in `web/src/components/`, and a TypeScript type matching the Rust struct. New sections get a tile in the `sections` list in `pages/index.astro`.
4. **Deploy:** commit, then `git push heroku master`. The phones pick it up the next time the app opens; no new APK is needed unless phone features changed.
5. **Reminders:** schedule them on the phone with `notifyAt()` from `lib/notifications.ts`, as `lib/reminders.ts` does for chores. Use your own fixed range of ids. This is website code: no new APK needed.

## Deploying the server

Heroku app **`rm-app`**: https://rm-app-eeb931f0755b.herokuapp.com. It uses the container stack (`heroku.yml` + `Dockerfile`), a **Basic** dyno (never sleeps; Eco would sleep and use the portfolio's shared hours), and the JawsDB add-on attached from the portfolio app.

```
git push origin master
git push heroku master
```

The Dockerfile builds the Astro site, compiles the server (`cargo build --release -p server`), and copies only the results into a small image. The first build after dependency changes takes several minutes. Config vars: `JAWSDB_URL` (from the attachment), `JWT_SECRET` (different from the local one, so local and live logins aren't interchangeable). Check with `/health/db` after deploying.

## Building the app and installing it on phones

### Build the APK
Increase `version` in `web/src-tauri/tauri.conf.json` first for an update (e.g. `0.1.0` → `0.2.0`), then:
```
cd web
npm run tauri android build -- --apk --target aarch64
```
The output is `web/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk`. `aarch64` is the Pixels' processor. The first build takes 10–15 minutes. (In Claude's sandbox, release builds get killed unless run in the background with `CARGO_BUILD_JOBS=1`.)

**Signing:** release builds are signed with `household-release.jks` in the repo root. Its password is in `web/src-tauri/gen/android/keystore.properties`. Both are git-ignored, and the owner keeps a backup. **Updates must be signed with the same key**: if it's lost, the app has to be uninstalled and reinstalled on both phones.

### Install on your own phone (USB)
```
adb install -r web/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk
```
`-r` replaces an installed copy and keeps its data. If the debug app is also installed and you don't need it, remove it with `adb uninstall com.lucasmace.household.debug`.

### Install on Risa's phone (no cable)
1. Send the APK file, e.g. share it from Google Drive or attach it to a message.
2. On the phone, download it and open it from **Files** or the download notification.
3. When asked, allow **Install unknown apps** for the app it was opened from, go back, and tap **Install** (or **Update**).
4. If Google Play Protect warns that the app is unknown, tap **More details → Install anyway**. It's only unknown because it isn't from the Play Store.

### After the first install, on each phone
1. Open **RM** and log in with your usual email and password.
2. Go to **Where are we** and turn on **Share my location in the background**. Allow location when asked.
3. Tap **Open settings** → **Permissions** → **Location** → **Allow all the time**, then return to the app.
4. Open **Settings**, tap **Turn on notifications** and allow them. **Send a test in 1 minute** checks they work; close the app and wait for it.

Updates installed over the old version keep the login and settings.

## Troubleshooting

- **`could not bind port` / Address already in use:** another server is already running (often in another terminal), or `PORT` in `.env` is wrong (it must not be 3306).
- **`adb: command not found`:** that terminal predates the `~/.zshrc` changes; run `source ~/.zshrc`.
- **Login gives 400 in `tauri android dev`:** requests are going to the relative `/api` from `tauri.localhost`; the dev command must set `PUBLIC_API_URL` (see `beforeDevCommand` in `tauri.conf.json`).
- **"Failed to fetch" on the phone in dev, but fine on the laptop:** the request was blocked by CORS. In `tauri android dev` the page (`tauri.localhost`) and the API (the Mac) are different addresses, so the server must allow the request's method and headers in `server/src/cors.rs` (currently GET, POST, PUT, DELETE with `Content-Type` and `Authorization`). The installed app and laptops aren't affected: there the page and the API share an address.
- **"failed to connect to websocket" in the dev terminal:** live reload can't reach the Mac. Check the phone is on the same Wi-Fi and macOS allowed `node` to accept connections.
- **A plugin call fails with a permissions error:** the command is missing from `capabilities/default.json` or `remote.json` (or from the plugin's `permissions/default.toml`).
- **Notifications don't appear:** check Android Settings → Apps → RM → Notifications is on. After "Don't allow", Android won't ask again; it has to be turned on there.
- **No activity alerts:** they need the new APK, notifications allowed, and the other person to have done something in the new app; then wait up to 15 minutes. `adb logcat -s BackgroundLocation` shows "Events check: N new". Check Android Settings → Apps → RM → Notifications → Household activity is on.
- **Background location never updates:** check the toggle says "On", location is set to "Allow all the time", and `adb logcat -s BackgroundLocation`. Android may hold jobs back for a while on a phone that's idle or low on battery.
