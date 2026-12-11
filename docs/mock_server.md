# Aura Local & Production Mock Server

Aura includes a full-featured **Local & Production Mock Server** (`aura-mock` + `aura mock` CLI) with an Outlook-style **When / Then** rule engine, per-collection `.toml` profiles, two-way **Visual ↔ Code (`.toml`)** synchronization, and live request inspection.

---

## 1. Opening the Mock Server Workspace

- Click **Mock LIVE** in the top toolbar or open the Command Palette (`Ctrl+K` / `Cmd+K`) and run **Mock Server**.
- The Mock Server opens as a dedicated workspace in the main pane with four areas:
  1. **Toolbar**: Collection profile selector (`<collection>/mocks/<profile>.toml`), `Host:Port`, **Start / Stop Server**, `Visual | Code (.toml) | Split` mode toggle, **CORS: On/Off**, **Unmatched Policy** (`404 JSON` or `Proxy Passthrough`), and **+ From Tabs**.
  2. **Left Pane (`Rules`)**: Searchable, top-to-bottom ordered list of rules with Up/Down (`↑`/`↓`) reordering, `On/Off`, `Dup`, and `Del`.
  3. **Right Pane (`Visual` / `Code (.toml)` / `Split`)**:
     - **Visual**: Outlook-style **WHEN** condition group builder and **THEN** response editor.
     - **Code (`.toml`)**: Syntax-highlighted TOML editor with live **`Synced`** / **`Invalid: <err>`** indicator, **Format**, **Copy**, and **Revert**.
  4. **Bottom Pane (`Live Hit Inspector`)**: Real-time request log showing method, path, matched rule, status, latency, and request/response body previews.

---

## 2. Per-Collection `.toml` Profiles & Two-Way Sync

Mock server configurations are stored per collection under:

```text
<collection>/mocks/<profile>.toml   (e.g. default.toml, error-cases.toml)
```

- **UI → TOML → Disk → Live Server**: Any edit in the Visual rule builder re-serializes to `.toml`, updates the Code Editor, saves to `<collection>/mocks/<profile>.toml`, and hot-pushes the new rules to the running server.
- **Code Editor → UI → Disk → Live Server**: Editing the TOML directly parses live. Valid TOML shows **`Synced`** and updates the Visual UI and running server; invalid syntax shows **`Invalid: ...`** without breaking the running server.

---

## 3. Outlook-Style "When / Then" Rules

Rules are evaluated **top-to-bottom** (ordered by `priority` descending, then list order):

### `WHEN` (Request Matching)
- **Methods & Path**: Match HTTP methods (`GET`, `POST`, `*`, etc.) and path via `Exact`, `Pattern` (`:param`, `{param}`, `*`, `**`), or `Regex`.
- **Condition Groups**: Combine conditions with **`ALL (AND)`** or **`ANY (OR)`**, plus optional **`NOT`** negation and nested sub-groups.
- **Targets**: `Header`, `Query Param`, `Body JSONPath` (e.g., `$.user.role`), `Body Text`, `Route Param`, `Cookie`, `Method`, `Path`, `Client IP`.
- **Operators**: `equals`, `not equals`, `contains`, `not contains`, `starts with`, `ends with`, `matches regex`, `exists`, `does not exist`, `>`, `>=`, `<`, `<=`.

### `THEN` (Response & Flow Control)
- **Delay (`delay_ms`)**: Simulate network latency per rule.
- **Stop Processing More Rules (`stop_processing`)**:
  - `true` (default): Return this response immediately and stop evaluating further rules.
  - `false` (fallthrough): Apply this rule's delay and response headers (like middleware), then continue to subsequent rules.

#### Response Modes Comparison

| Mode | TOML `mode` | Dynamic? | Stateful? | Best For |
| :--- | :--- | :--- | :--- | :--- |
| **Static** | `"static"` | No | No | Fixed JSON/text payloads, error responses, middleware headers |
| **Template / Faker** | `"template"` | Yes | No | Request-echoing payloads, random IDs/dates/fake user data, rotating dataset rows |
| **User Dataset / CRUD** | `"dataset"` | Yes | Yes (in-memory) | Stateful REST resources (`GET`/`POST`/`PUT`/`PATCH`/`DELETE`) backed by JSON/CSV/NDJSON |
| **JS Script (deno_core)** | `"script"` | Full JS logic | Read-only dataset access | Conditional responses, validation, custom status/headers, computed payloads |
| **File / Binary** | `"file"` | No (reads file) | No | Serving images, PDFs, ZIPs, or large static files from disk |

1. **`Static` (`mode = "static"`)**
   - Returns the exact `status`, `headers`, and `body` verbatim without any variable substitution or script execution.
   - Fastest mode; ideal for fixed error payloads (`401`, `404`), health checks, or fallthrough header-injection rules.

2. **`Template / Faker` (`mode = "template"`)**
   - Renders `{{...}}` placeholders in both **headers** and **body** on every request:
     - Request context: `{{req.method}}`, `{{req.path}}`, `{{req.body}}`, `{{req.params.<name>}}`, `{{req.query.<name>}}`, `{{req.headers.<lowercase-name>}}`.
     - Built-in generators: `{{$uuid}}`, `{{$isoTimestamp}}`, `{{$faker.*}}` (e.g. `{{$faker.internet.email}}`).
     - Optional dataset row: if `dataset_name` is set, `{{data.<column>}}` pulls the next row from that dataset.

3. **`User Dataset / CRUD` (`mode = "dataset"`)**
   - Connects the route to a named dataset (`dataset_name`) loaded from a JSON array, CSV, or NDJSON file (configured under `[[datasets]]`).
   - When `stateful_crud = true` on the dataset, the mock server automatically handles REST CRUD in memory:
     - `GET /items` → `200` with all rows as a JSON array.
     - `GET /items/:id` → `200` with matching row (by `id_field` or `:id`), or `404`.
     - `POST /items` → parses JSON body, inserts row into memory, returns `201`.
     - `PUT` / `PATCH /items/:id` → updates matching row in memory, returns `200` or `404`.
     - `DELETE /items/:id` → deletes matching row in memory, returns `200` or `404`.
   - When `stateful_crud = false` (or for other methods), it picks the next row and either returns it as JSON (if `body` is empty) or renders `body` as a `Template` with `{{data.*}}`.

4. **`JS Script (deno_core)` (`mode = "script"`)**
   - Executes sandboxed JavaScript in `deno_core` (V8) using the `script` field instead of `body`.
   - Pre-injected globals:
     - `req`: `{ method, path, rawPath, params, query, headers, body, json() }`
     - `dataset`: array of rows if `dataset_name` is configured (empty array otherwise).
     - `respond({ status, headers, body })` (or simply `return { status, headers, body }` from the script).
   - Example:
     ```javascript
     const payload = req.json();
     if (!payload.email) {
       return { status: 400, body: { error: "email is required" } };
     }
     return {
       status: 201,
       headers: { "X-Created-By": "aura-mock" },
       body: { id: "usr_1", email: payload.email }
     };
     ```

5. **`File / Binary` (`mode = "file"`)**
   - Reads `file_path` from disk and streams the raw bytes as the response body.
   - Automatically detects `Content-Type` from the file extension unless you explicitly set a `Content-Type` header.

---

## 4. Production & Headless CLI (`aura mock`)

Run the exact same collection `.toml` (or `.json`) file headlessly in CI, Docker, or staging servers:

```bash
# Run a collection mock profile with hot-reload on file changes
aura mock -c workspaces/my-api/mocks/default.toml --watch

# Bind all interfaces for Docker / containers and override port
aura mock -c default.toml --host 0.0.0.0 -p 8080 --watch

# Forward unmatched routes to an upstream API
aura mock -c default.toml --passthrough https://api.example.com
```

### Built-in Observability & CORS
- **`GET /_mock/health`**: Returns JSON `{ "status": "ok", "uptime_secs": ..., "routes": ..., "hits": ... }` for Docker/Kubernetes liveness probes.
- **`GET /_mock/logs`**: Returns the recent `MockHitLog` entries as JSON.
- **`cors_preflight = true`**: Automatically responds `204 No Content` to `OPTIONS` preflight requests and injects `Access-Control-Allow-*` headers.

---

## 5. Complete `.toml` Example

```toml
version = 1
host = "127.0.0.1"
port = 18080
cors_preflight = true

[unmatched]
type = "not_found"

[[routes]]
id = "trace-mw"
name = "Trace Header Middleware"
enabled = true
priority = 0
stop_processing = false

  [routes.rule]
  methods = ["*"]
  path = { type = "pattern", value = "/**" }

  [routes.response]
  mode = "static"
  status = 200
  headers = { "X-Mock-Trace" = "aura" }
  body = ""

[[routes]]
id = "vip-user"
name = "VIP User Profile"
enabled = true
priority = 0
stop_processing = true

  [routes.rule]
  methods = ["GET"]
  path = { type = "pattern", value = "/api/users/:id" }

    [routes.rule.when]
    combinator = "any"
    negate = false

      [[routes.rule.when.conditions]]
      kind = "leaf"
      target = "header"
      property = "X-Tier"
      operator = "equals"
      value = "vip"
      case_sensitive = false

      [[routes.rule.when.conditions]]
      kind = "leaf"
      target = "query"
      property = "vip"
      operator = "equals"
      value = "1"
      case_sensitive = false

  [routes.response]
  mode = "template"
  status = 200
  delay_ms = 50
  headers = { "Content-Type" = "application/json" }
  body = """
  {
    "id": "{{req.params.id}}",
    "tier": "vip",
    "email": "{{$faker.internet.email}}"
  }
  """
```
