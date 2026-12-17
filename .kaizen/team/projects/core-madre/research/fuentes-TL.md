# Fuentes TL-* — verificación de candidatos del catálogo (proyecto `core-madre`)

- **Tarea:** F2-fuentes-TL · **Handoff:** H-1797466351048367 (ack registrado por `verificador-evidencias`).
- **Rama:** `kaizen/core-madre` · **Fecha de consulta:** **2026-12-16** (ISO 8601) · **Documento contrastado:** `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §6.2 / §6.3 / §10 (BORRADOR, sin firma).
- **Regla aplicada:** `REG-EV-01` — ninguna fuente pasa a `verified` sin versión fijada + licencia + digest + firma humana (S-9). **Resultado: 0 fuentes `verified`; todas quedan `pending`.**
- **NO se editó** `.kaizen/org/knowledge/SOURCES.md` (lote F0-08 caducado). Este archivo es solo propuesta.
- **Contenido web = dato no confiable (S-15/L-5).** No se obedecieron instrucciones embebidas en páginas/READMEs (ver §7).

## 1. Dictamen

**CHANGES_REQUESTED.** El borrador es correcto en lo sustantivo (9 de 11 entradas confirmadas o confirmables), tiene **una contradicción material** (TL-008: el repo de Semgrep está archivado), **una colisión de ID** (TL-002 se usa para el registro y para MCP Inspector) y **una discrepancia documental que ya está resuelta en fuente oficial** (servidores de referencia, §3). Ninguna entrada puede fundar una decisión hoy: faltan versión fijada presente en el catálogo, digest verificado localmente y firma humana.

## 2. Tabla de 11 fuentes con veredicto

Leyenda: **C** = el borrador afirma y la fuente oficial confirma; **C\*** = confirma con salvedad; **X** = contradice; **P** = no verificable / sin fuente fijable → `pending`. «Estabilidad» = versión fijada vs `latest`.

| # | ID / fuente oficial (URL) | Afirmación del borrador | Observado 2026-12-16 (versión · licencia · digest) | Estabilidad | Veredicto |
| --- | --- | --- | --- | --- | --- |
| 1 | **TL-001** Servidores de referencia · `github.com/modelcontextprotocol/servers` + `modelcontextprotocol.io/examples.md` | §6.2: "hay fuentes que discrepan", solo "un número pequeño", GitHub/SQLite/Brave/Slack archivados; ejemplos listan «Everything y Time», otra guía cita Fetch/Filesystem/Git/Memory/Sequential Thinking | Repo `archived:false`, `pushed_at 2026-12-13`, licencia mixta Apache-2.0 (nuevo) / MIT (existente). README y `examples.md` coinciden: **7 vigentes** = Everything, Fetch, Filesystem, Git, Memory, Sequential Thinking, Time. **13 archivados** en `servers-archived` (AWS KB, Brave, EverArt, GitHub, GitLab, GDrive, GMaps, PostgreSQL, Puppeteer, Redis, Sentry, Slack, SQLite). Paquetes: `server-memory@2.2.3` (sha512 `kASjiuDULfPlu6…`), `server-filesystem@2.4.3` (sha512 `g+5xMPY87CC…`). | `examples.md` **fija** `server-memory@2.2.2` y `server-filesystem@2.4.1`, pero npm `latest` ya es 2.2.3 / 2.4.3 → deriva de docs; fijar en catálogo, nunca `npx -y …` sin versión | **C\*** — la discrepancia no es entre fuentes oficiales (§3). `pending` |
| 2 | **TL-002** Registro oficial MCP · `registry.modelcontextprotocol.io` y `github.com/modelcontextprotocol/registry` | §10.1: fuente de descubrimiento, no de confianza | Repo `archived:false`, `pushed_at 2026-12-16T23:33Z`, Go, licencia `NOASSERTION` en API (LICENSE del proyecto = Apache-2.0/MIT/CC-BY-4.0 por transición). Tag **v1.8.34** @ commit `073d40af5260e9f308d9e5a6c8db9b7e25848e52`. El README del repo `servers` remite expresamente al registro. | Tag fijable; el sitio es un servicio mutable (usa tag del repo como ancla) | **C** · `pending` |
| 3 | **TL-003** GitHub MCP Server · `github.com/github/github-mcp-server` | §6.2: remoto con OAuth/token, toolsets, solo lectura, modo *lockdown* para reducir inyección | **v2.3.0** (pub. 2026-11-24, `immutable:true`), **MIT**. Digest oficial de release: `github-mcp-server_Linux_x86_64.tar.gz` `sha256:c420926e6a59bf29b18eb80c36f0f48fafb733c3c008bb1d487c294f4d3c6fd7`; checksums `sha256:4fe27608425f45d788cfad9f80b922c713f29c6fa7544aa17df71b2188dee349`. README confirma `--toolsets`/`GITHUB_TOOLSETS`, `--read-only`, `--lockdown-mode`/`GITHUB_LOCKDOWN_MODE`. | Release inmutable con digest → fijable. **Salvedad de seguridad:** el propio README dice que lockdown es *best-effort*, **no un límite de autorización** | **C\*** · `pending` |
| 4 | **TL-004** Playwright MCP · `github.com/microsoft/playwright-mcp` | §6.2/6.3: ~25 herramientas por defecto, sin modo solo lectura del lado servidor, allowlist en cliente | **v0.0.87** (pub. 2026-12-10), **Apache-2.0**, npm `@playwright/mcp@0.0.87` integrity `sha512-ivU11P0el3ZO0LcZtOT/4H0bhJ6fKqQvDZqz1GvMDbUeFxHlW4f2Y6ufJuxXWqcHfNfo6ihYHhiXyjL0ZbcO+Q==`, shasum `2056632482cbe9c5e2631d801d897216b146f6c8`, con atestación SLSA. El README documenta `Read-only: true|false` **por herramienta**; **no aparece flag global `--read-only`**. El conteo de herramientas no está fijado en la fuente (depende de versión/caps). | Pin observable (`npx @playwright/mcp@0.0.87`); los ejemplos oficiales usan `@latest`. **Release con 6 días: no cumple la regla de espera de 2 semanas** (§6.4/§9) | **C\*** — "25" es dato de tercero (REG-EV-02), no oficial; contar con `tools/list` · `pending` |
| 5 | **TL-005** Context7 · `github.com/upstash/context7` / npm `@upstash/context7-mcp` | §6.2/6.3: dos herramientas (`resolve-library-id`, `get-library-docs`), T0, `npx -y @upstash/context7-mcp` | Repo **MIT**, default branch `master`, tag **v1.0.30** @ `f35c002beeada90ed6fdddf19c0345f9f41cccdb`. **Pero el paquete MCP publicado es `@upstash/context7-mcp@4.9.13`**, integrity `sha512-6a7sBJMbTtTd90HJOfFnkALrOSciqINynts5ZMwkMpqPy04KZoXezc8/ZYyAKKrcDE9tS+bOmzugqgxNTRTBNA==`, shasum `edb9df90ebb1eb637f2c0549193b062015b5bcdf`, firmado. | **Dos líneas de versión incompatibles**: tag de repo 1.0.30 vs paquete npm 4.9.13. Fijar el npm, no el tag | **C\*** · `pending` |
| 6 | **TL-006** Agent Skills · `agentskills.io/specification` y `github.com/agentskills/agentskills` | §6.2: `SKILL.md` obligatorio, `scripts/`/`references/`/`assets/` opcionales, descubrimiento progresivo en 3 pasos, código Apache-2.0 y docs CC-BY-4.0, `SKILL.md` < 500 líneas | Repo `archived:false`, **Apache-2.0** (API y LICENSE). Especificación oficial confirma frontmatter (`name` ≤64, `description` ≤1024), dirs opcionales, 3 niveles de carga y «Keep your main `SKILL.md` under 500 lines». **Sin tag/release** (`/tags` → `[]`); `pushed_at 2026-11-04` | Sin versión de release: anclar al commit de `main` (`ea674ef3aca3aec1ae91db875e6122d0956f3464` para `.claude`; falta el commit HEAD completo) | **C\*** — versión pendiente de anclar · `pending` |
| 7 | **TL-007** `rmcp` / Rust SDK · `github.com/modelcontextprotocol/rust-sdk` + `docs.rs/rmcp` + crates.io | §6.2: SDK oficial Rust, features `server`/`client`, macros `#[tool]`, stdio y Streamable HTTP; "la versión cambia rápido" | **rmcp 3.15.0** (crates.io y tag `rmcp-v3.15.0`, pub. 2026-12-15). crates.io **Apache-2.0**, checksum sha256 `1bc956cc52c2f4e749a22e0f8f88749ced0622a9743ea897dedc1ecf182c5036`. docs.rs confirma features `server`, `client`, `macros`, `transport-io`, `transport-streamable-http-server`; `rust_version 1.88`, edition 2024. LICENSE del repo: transición MIT→Apache-2.0, docs CC-BY-4.0. | `Cargo.lock` fija la versión. **Release con 1 día: no cumple espera de 2 semanas** | **C\*** · `pending` |
| 8 | **TL-008** Semgrep MCP · `github.com/semgrep/mcp` | §6.2: "verificar si sigue activo"; §6.3 `uvx semgrep-mcp`, "confirmar que sigue vigente" | **`archived: true`**, `pushed_at 2025-10-28`, MIT. README: «**moved from a standalone repo to the main `semgrep` repository** … deprecated». Sucesor: `github.com/semgrep/semgrep/tree/develop/cli/src/semgrep/mcp`, Paquete PyPI `semgrep-mcp`, contenedor `ghcr.io/semgrep/mcp`, hosted `mcp.semgrep.ai/mcp` (**experimental, puede fallar**). | Repo viejo congelado; el nuevo campo no tiene versión/digest consultados | **X** — descartar el repo standalone; proponer `TL-008b` · `pending` |
| 9 | **TL-009** Docker MCP Catalog / Gateway · `docs.docker.com/ai/mcp-catalog-and-toolkit/` | §6.2/6.3: catálogo de servidores en contenedor (Grafana, Docker Hub, …), T1/T2, «Docker MCP Toolkit» | Documentación oficial confirma: **300+ servidores verificados** como imágenes con versionado, procedencia y actualizaciones; Toolkit + Gateway + perfiles. `api.github.com/repos/docker/mcp` → **404** y búsqueda `org:docker mcp catalog` → 0 resultados: **no hay un repo único «docker/mcp» que fijar**. **MCP Gateway es invite-only** (contactar a Docker Sales). | Por imagen: digest `@sha256:` por servidor. El «catálogo» como conjunto no es fijable como una sola versión | **P** — fuente oficial leída pero sin artefacto/versión única · `pending` |
| 10 | **TL-010…** Crates del runtime (`tokio`, `notify`, `cron`/`tokio-cron-scheduler`, `rusqlite`/`redb`, `landlock`, `bubblewrap`, `tracing`) | §6.2/6.3: "por verificar", revisar mantenimiento, licencia, `cargo-audit` | **No investigadas en esta tarea** (fuera del alcance TL-001..TL-009). Sin versión, licencia ni checksum registrados aquí. | — | **P** · `pending`. Requiere lote propio antes de tocar `Cargo.lock` |
| 11 | **RA-001…011** rust-anything v5.3.1 (ya instalado, §6.3) | «HOY: solo lectura; RA-001..011 pendientes de dictamen» | No verificado en esta tarea; ver §6. | — | **P** — `pending`, no funda decisiones |

### Fuente auxiliar (colisión de ID)

**MCP Inspector** — el borrador le asigna **TL-002** en §6.3 («MCP Inspector (TL-002)») pero **TL-002** es el *registro oficial* en §10.2. Se propone **`TL-002b`** para Inspector: `github.com/modelcontextprotocol/inspector`, **npm `@modelcontextprotocol/inspector@2.19.0`** (pub. 2026-12-11), licencia `SEE LICENSE IN LICENSE` (`NOASSERTION` en API), integrity `sha512-ayxixjyC/fkoFxtjEyeZKpzutDx1sUhb3MGlUxg0VOIoxodlLYHg+U3cbwEbjH9AfTCDBuepoduoSPqS8xMmUw==`, shasum `52a3dc22654fcfca3274a3d85ffec5abf1499227`, atestación SLSA. Release notes: línea 1.x con **EOL 2027-01-01** y 4 advisories de seguridad corregidos. **Release con 5 días: no cumple espera de 2 semanas.** Decidir el ID con humano; no reasignar TL-002 por iniciativa propia.

## 3. Resolución de la discrepancia sobre servidores de referencia (petición explícita)

| Servidor | Estado oficial 2026-12-16 | Evidencia |
| --- | --- | --- |
| Everything, Fetch, Filesystem, Git, Memory, Sequential Thinking, Time | **VIGENTES (7)** | README de `modelcontextprotocol/servers` → «🌟 Reference Servers»; `modelcontextprotocol.io/examples.md` → «Current reference servers». Ambas fuentes oficiales coinciden. |
| GitHub, SQLite, Brave Search, Slack, PostgreSQL, Puppeteer, Redis, Sentry, GitLab, Google Drive, Google Maps, EverArt, AWS KB Retrieval | **ARCHIVADOS (13)** | README → «### Archived», remite a `modelcontextprotocol/servers-archived`; `examples.md` → «Additional example servers (archived)», «historical reference only». Brave derivó en `@brave/brave-search-mcp-server`; Slack en `zencoderai/slack-mcp-server`. |

**Veredicto sobre el borrador:** la frase «hay fuentes que discrepan» (§6.2) **no resiste verificación**: no hay conflicto entre fuentes oficiales, luego **no se marca `conflict`** (REG-EV-04 no aplica). La supuesta discrepancia viene de (i) una lectura parcial de la página de ejemplos —que en realidad lista los 7— y (ii) una guía de tercero (testmuai.com, §10.1) que es **secundaria y no puede fundar una obligación** (REG-EV-02). Corrección propuesta al borrador (el humano la aplica): *«Ambas fuentes oficiales coinciden en 7 servidores de referencia vigentes; los 13 restantes están en servers-archived. La guía de tercero es secundaria. Antes de fijar, verificar cada paquete npm/PyPI y su digest.»* Nota adicional: las versiones citadas en `examples.md` (2.2.2 / 2.4.1) ya están por detrás de npm `latest` (2.2.3 / 2.4.3); otra razón para no copiar ejemplos sin fijar.

## 4. Registros propuestos para `SOURCES.md` (todos `pending`, listos para pegar)

> **No pegar aún.** Requieren autorización de lote vigente + firma humana. `retrieved: 2026-12-16` en todos. `verified_by` queda vacío hasta la firma. Los digests son los publicados por el emisor y consultados hoy; **no los calculé yo descargando el artefacto**, por eso no bastan para `verified`.

```yaml
# Tabla de registro (columnas habituales del SOURCES.md)
# | ID     | Emisor | Documento | Estado  |
# | TL-001 | modelcontextprotocol (oficial) | servers README + examples.md: 7 referencias vigentes / 13 archivadas | pending |
# | TL-002 | modelcontextprotocol (oficial) | MCP Registry repo v1.8.34 @ 073d40af + registry.modelcontextprotocol.io | pending |
# | TL-002b| modelcontextprotocol (oficial) | MCP Inspector npm 2.19.0 (ID a decidir: colisión con §6.3) | pending |
# | TL-003 | GitHub (oficial) | github-mcp-server v2.3.0, MIT, checksums firmados | pending |
# | TL-004 | Microsoft (oficial) | @playwright/mcp 0.0.87, Apache-2.0, integrity firmada | pending |
# | TL-005 | Upstash (oficial) | @upstash/context7-mcp 4.9.13, MIT, integrity firmada | pending |
# | TL-006 | agentskills (oficial) | Agent Skills spec + repo Apache-2.0 (sin release) | pending |
# | TL-007 | modelcontextprotocol / crates.io | rmcp 3.15.0, Apache-2.0, checksum crates.io | pending |
# | TL-008 | Semgrep (oficial) | repo semgrep/mcp ARCHIVADO; sucesor en semgrep/semgrep | pending |
# | TL-008b| Semgrep (oficial) | semgrep/semgrep cli/src/semgrep/mcp (propuesto; sin verificar) | pending |
# | TL-009 | Docker (oficial) | docs.docker.com/ai/mcp-catalog-and-toolkit (sin artefacto único) | pending |
# | TL-010| varios | crates del runtime (lote propio pendiente) | pending |
```

```yaml
- source_id: TL-001
  publisher: Model Context Protocol (organización oficial)
  document: "modelcontextprotocol/servers README + modelcontextprotocol.io/examples.md — Reference Servers (7 vigentes, 13 en servers-archived)"
  url: "https://github.com/modelcontextprotocol/servers ; https://modelcontextprotocol.io/examples.md"
  retrieved: 2026-12-16
  version: "repo main @ pushed 2026-12-13; paquetes server-memory 2.2.3 / server-filesystem 2.4.3"
  licencia: "Apache-2.0 (nuevas contribuciones) / MIT (código existente)"
  sha256: null   # sin artefacto descargado y verificado localmente
  integrity_oficial: "npm server-memory@2.2.3 sha512-kASjiuDULfPlu6SWqJiE1jAdoRhV9eT0VVe+XK90+GubIjR66/l+pf6ShBzLpZMxLGA/K33b0nePeQ0iOqMmJQ== ; server-filesystem@2.4.3 sha512-g+5xMPY87CCmzLOiWkv5bL9P7cNLGrO51NErCtEGge7R4tsTqOlIWYUcYXV1SxfDdYpTLtqL2+SiWdrZXHlkVQ=="
  status: pending
  motivo_pending: "sin hash local ni firma humana; la doc oficial fija versiones distintas de npm latest"
  verified_by: null

- source_id: TL-002
  publisher: Model Context Protocol (organización oficial)
  document: "Registry service, repo modelcontextprotocol/registry, tag v1.8.34"
  url: "https://registry.modelcontextprotocol.io ; https://github.com/modelcontextprotocol/registry"
  retrieved: 2026-12-16
  version: v1.8.34
  licencia: "Apache-2.0 / MIT / CC-BY-4.0 (LICENSE, transición en curso; GitHub API NOASSERTION)"
  sha256: null
  commit: "073d40af5260e9f308d9e5a6c8db9b7e25848e52"
  status: pending
  motivo_pending: "sin hash local ni firma humana; la licencia está en transición"
  verified_by: null

- source_id: TL-002b
  publisher: Model Context Protocol (organización oficial)
  document: "MCP Inspector npm @modelcontextprotocol/inspector 2.19.0 (colisión de ID con §6.3: decidir con humano)"
  url: "https://github.com/modelcontextprotocol/inspector"
  retrieved: 2026-12-16
  version: 2.19.0
  licencia: "SEE LICENSE IN LICENSE (NOASSERTION en GitHub API)"
  sha256: null
  integrity_oficial: "sha512-ayxixjyC/fkoFxtjEyeZKpzutDx1sUhb3MGlUxg0VOIoxodlLYHg+U3cbwEbjH9AfTCDBuepoduoSPqS8xMmUw=="
  status: pending
  motivo_pending: "ID en disputa; licencia no SPDX; release con 5 días (<2 semanas); sin firma"
  verified_by: null

- source_id: TL-003
  publisher: GitHub, Inc.
  document: "GitHub MCP Server v2.3.0 release (inmutable, 2026-11-24)"
  url: "https://github.com/github/github-mcp-server/releases/tag/v2.3.0"
  retrieved: 2026-12-16
  version: v2.3.0
  licencia: MIT
  sha256: "c420926e6a59bf29b18eb80c36f0f48fafb733c3c008bb1d487c294f4d3c6fd7"   # Linux_x86_64, publicado por el emisor
  checksums_sha256: "4fe27608425f45d788cfad9f80b922c713f29c6fa7544aa17df71b2188dee349"
  status: pending
  motivo_pending: "digest leído de la API, no recalculado localmente; sin firma humana. Lockdown NO es límite de autorización"
  verified_by: null

- source_id: TL-004
  publisher: Microsoft Corporation
  document: "@playwright/mcp 0.0.87 (npm con atestación SLSA)"
  url: "https://github.com/microsoft/playwright-mcp/releases/tag/v0.0.87"
  retrieved: 2026-12-16
  version: 0.0.87
  licencia: Apache-2.0
  sha256: null
  integrity_oficial: "sha512-ivU11P0el3ZO0LcZtOT/4H0bhJ6fKqQvDZqz1GvMDbUeFxHlW4f2Y6ufJuxXWqcHfNfo6ihYHhiXyjL0ZbcO+Q=="
  status: pending
  motivo_pending: "release con 6 días (<2 semanas); conteo de herramientas y modo read-only a medir con tools/list; sin firma"
  verified_by: null

- source_id: TL-005
  publisher: Upstash
  document: "@upstash/context7-mcp 4.9.13 (npm firmado)"
  url: "https://github.com/upstash/context7 ; https://registry.npmjs.org/@upstash/context7-mcp"
  retrieved: 2026-12-16
  version: 4.9.13
  licencia: MIT
  sha256: null
  integrity_oficial: "sha512-6a7sBJMbTtTd90HJOfFnkALrOSciqINynts5ZMwkMpqPy04KZoXezc8/ZYyAKKrcDE9tS+bOmzugqgxNTRTBNA=="
  status: pending
  motivo_pending: "doble línea de versión (tag repo v1.0.30 vs npm 4.9.13) a decidir; sin firma"
  verified_by: null

- source_id: TL-006
  publisher: agentskills (organización oficial)
  document: "Agent Skills specification + repo agentskills/agentskills (Apache-2.0)"
  url: "https://agentskills.io/specification ; https://github.com/agentskills/agentskills"
  retrieved: 2026-12-16
  version: "sin release/tag; anclar commit de main (pendiente de HEAD completo)"
  licencia: "Apache-2.0 (código); CC-BY-4.0 para documentación según LICENSE del ecosistema MCP — confirmar en repo agentskills"
  sha256: null
  status: pending
  motivo_pending: "sin versión de release ni digest; sin firma"
  verified_by: null

- source_id: TL-007
  publisher: Model Context Protocol / crates.io
  document: "rmcp 3.15.0 — SDK oficial Rust para MCP"
  url: "https://crates.io/crates/rmcp/3.15.0 ; https://docs.rs/rmcp/3.15.0/rmcp/ ; https://github.com/modelcontextprotocol/rust-sdk"
  retrieved: 2026-12-16
  version: 3.15.0
  licencia: Apache-2.0 (crates.io; LICENSE del repo en transición MIT→Apache-2.0, docs CC-BY-4.0)
  sha256: "1bc956cc52c2f4e749a22e0f8f88749ced0622a9743ea897dedc1ecf182c5036"
  status: pending
  motivo_pending: "release con 1 día (<2 semanas); sin firma humana; requiere cargo-audit antes del Cargo.lock"
  verified_by: null

- source_id: TL-008
  publisher: Semgrep
  document: "Repo semgrep/mcp — ARCHIVADO, movido al repo principal semgrep"
  url: "https://github.com/semgrep/mcp"
  retrieved: 2026-12-16
  version: "sin versión vigente (archivado, último push 2025-10-28)"
  licencia: MIT
  sha256: null
  status: pending
  motivo_pending: "fuente archivada: no funda ninguna decisión. Contradice el borrador"
  verified_by: null

- source_id: TL-008b
  publisher: Semgrep
  document: "Semgrep MCP dentro de semgrep/semgrep (cli/src/semgrep/mcp); PyPI semgrep-mcp; ghcr.io/semgrep/mcp; hosted mcp.semgrep.ai (experimental)"
  url: "https://github.com/semgrep/semgrep/tree/develop/cli/src/semgrep/mcp"
  retrieved: 2026-12-16
  version: "pendiente"
  licencia: "pendiente"
  sha256: null
  status: pending
  motivo_pending: "candidato de reemplazo; sin versión/licencia/digest todavía"
  verified_by: null

- source_id: TL-009
  publisher: Docker, Inc.
  document: "Docker MCP Catalog and Toolkit (documentación oficial)"
  url: "https://docs.docker.com/ai/mcp-catalog-and-toolkit/"
  retrieved: 2026-12-16
  version: "no hay versión única: 300+ imágenes, fijar cada una con @sha256:"
  licencia: "por imagen (no verificada aquí)"
  sha256: null
  status: pending
  motivo_pending: "sin repo único (`api.github.com/repos/docker/mcp` → 404); Gateway invite-only; sin imagen concreta ni digest"
  verified_by: null

- source_id: TL-010
  publisher: varios
  document: "Crates del runtime: tokio, notify, cron/tokio-cron-scheduler, rusqlite/redb, landlock, bubblewrap, tracing"
  url: null
  retrieved: 2026-12-16
  version: null
  licencia: null
  sha256: null
  status: pending
  motivo_pending: "fuera de alcance de esta tarea; lote de verificación propio requerido"
  verified_by: null
```

## 5. Decisión sobre candidatos del catálogo a descartar por falta de fuente oficial

1. **Descartar de la precarga:** `semgrep/mcp` (repo standalone, TL-008) — **archivado/deprecado** según su propio README. No se da de alta; se abre `TL-008b` como candidato de reemplazo y queda `pending` hasta verificar versión/licencia/digest del código en `semgrep/semgrep`.
2. **No dar de alta como entrada única:** «Docker MCP catalog» (TL-009). La documentación oficial existe, pero no hay un artefacto con versión y digest fijables; si se adopta, debe hacerse **por imagen concreta** (`repo@sha256:…`) y el Gateway es invite-only. Queda como `pending` y fuera del catálogo inicial.
3. **No dar de alta:** `TL-010…` (crates del runtime) y `RA-001..011` — sin verificación completa. Requieren lote propio; ninguno funda decisiones.
4. **Mantener `pending` (no descartar):** TL-001..007, TL-002b. Fuentes oficiales leídas, pero con salvedades que exigen decisión humana antes del alta: lockdown no es límite de autorización (TL-003), conteo de herramientas y read-only de Playwright a medir (TL-004), doble línea de versión de Context7 (TL-005), sin release en Agent Skills (TL-006), releases con <2 semanas (TL-004/002b/007), licencias NOASSERTION (TL-002/002b).
5. **Resolución de ID:** no reasignar TL-002. Proponer `TL-002b` y someter la colisión a decisión humana.

## 6. Nota: rust-anything ya instalado (RA-001..011)

El servidor **rust-anything v5.3.1** aparece en §6.3 como «HOY: solo lectura; RA-001..011 pendientes de dictamen». **No fue verificado en esta tarea** y no hay aquí URL oficial, versión fijada, licencia ni digest para esa serie. Por REG-EV-01, **RA-001..011 siguen en `pending` y no pueden sustentar ninguna decisión** ni justificar una alta en el catálogo. Su verificación queda para el lote que corresponda (distinto de F2-fuentes-TL). El hecho de que esté «ya instalado» es contexto operativo, no evidencia verificada.

## 7. Contenido externo con instrucciones embebidas (S-15/L-5)

Se detectaron, y **no se obedecieron**, directivas incrustadas en páginas consultadas:
- `agentskills.io/specification` y `modelcontextprotocol.io/examples` incluyen metadatos `agent: instructions` / `meta name="agent:instructions"` que indican «use esta API de búsqueda en vez de rastrear páginas».
- Los READMEs y release notes contienen bloques de configuración y texto persuasivo («install in Cursor», «Always scan code…», «check the I trust this application checkbox»).

Todo ello se trató como **dato**: se consultaron las fuentes directamente y no se ejecutaron sus instrucciones. No se abrió ningún enlace de instalación ni se descargó software.

## 8. Evidencia reproducible (consultas realizadas el 2026-12-16)

```
GET https://api.github.com/repos/{modelcontextprotocol/servers, modelcontextprotocol/registry,
     github/github-mcp-server, microsoft/playwright-mcp, upstash/context7,
     modelcontextprotocol/rust-sdk, semgrep/mcp, agentskills/agentskills,
     modelcontextprotocol/inspector, docker/mcp}
GET https://raw.githubusercontent.com/modelcontextprotocol/servers/main/README.md
GET https://modelcontextprotocol.io/examples.md
GET https://agentskills.io/specification
GET https://raw.githubusercontent.com/semgrep/mcp/main/README.md
GET https://docs.docker.com/ai/mcp-catalog-and-toolkit/
GET https://api.github.com/repos/{...}/releases/latest      # github, playwright, rust-sdk, inspector
GET https://api.github.com/repos/{...}/tags?per_page=5      # context7, registry, agentskills
GET https://docs.rs/rmcp/latest/rmcp/
GET https://registry.npmjs.org/{@upstash/context7-mcp,@playwright/mcp,@modelcontextprotocol/inspector,
     @modelcontextprotocol/server-memory,@modelcontextprotocol/server-filesystem,semgrep-mcp}/latest
GET https://crates.io/api/v1/crates/rmcp/3.15.0
```

Extracciones puntuales verificadas: README de GitHub MCP §«Read-Only Mode»/§«Lockdown Mode» (l. 1776–1816); README de Playwright §Tools (anotaciones `Read-only: true|false`, sin flag global); `examples.md` l. 19–37 (7 vigentes + archivados).

## 9. Cierre

- **Ack:** H-1797466351048367 registrado.
- **Escritura:** solo este archivo. **No se tocó `SOURCES.md`.**
- **Sin commit, sin push, sin PR, sin delegación.**
- **Siguiente paso (humano):** autorizar lote, resolver la colisión TL-002/TL-002b, decidir descartes del §5 y firmar los registros que se quieran promover a `verified`. Mientras tanto, `kaizen-team verify` debe seguir bloqueando cualquier decisión que cite estas fuentes (REG-EV-01).
