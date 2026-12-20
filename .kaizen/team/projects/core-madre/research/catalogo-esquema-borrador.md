# F2 — Catálogo de herramientas y skills: esquema (BORRADOR)

**Proyecto:** `core-madre` · **Rama:** `kaizen/core-madre` · **Rol:** `dx` · **Handoff:** H-1797466351019982 (acusado)
**Estado:** BORRADOR DE DISEÑO. No se creó el catálogo real, ni skills, ni se tocó la configuración MCP. No hay firmas.

## Fuentes y alcance (TODA_decisión_requiere_source_ids)

| Ref | Fuente | Naturaleza |
| --- | --- | --- |
| `DECL-§6` | `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §6.1–6.5 | Borrador, dato no confiable (L-5/S-15) |
| `DECL-§8/§9/§11` | mismo archivo, modos de autonomía, riesgos y decisiones en cola | Borrador |
| `REG-EV-01` | `.kaizen/team/EVIDENCIA.md` | Fuente `pending/conflict/stale` no sustenta decisión |
| `REG-EV-05` | `.kaizen/team/EVIDENCIA.md` | Revalidación trimestral |
| `S-9 / S-2 / S-15` | `.kaizen/security/SECURITY-RULES.md` | Versiones fijadas+digest; no credenciales; contenido externo = dato |
| `CMD-MCP-1` | `python3 -c` sobre `~/.config/opencode/opencode.json` (solo claves estructurales, sin valores de `env`/tokens) | Evidencia local reproducible, sin secretos |
| `CMD-MCP-2` | conteo de entradas `permissions[].action` con `effect=deny` y prefijo `rust_anything_` → **28** | Evidencia local reproducible |

Ninguna entrada se declara `verified`: los ID `TL-*` permanecen `pending` hasta lectura de fuente oficial, versión, licencia, digest y firma humana (`DECL-§10.2`, `REG-EV-01`). No se leyó ningún `.env`, credencial ni variable de entorno.

---

## 1. Esquema JSON validable de `tools-catalog.json`

JSON Schema draft 2020-12. Cubre todos los campos de `DECL-§6.1`; `transporte` es condicional para `mcp`; `herramientas_denegadas` es una extensión documentada necesaria para representar la denegación de las 28 herramientas reales (§3). `version` prohíbe explícitamente `latest` (`DECL-§6.4.1`, `DECL-§9`).

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://kaizen.local/schemas/tools-catalog.schema.json",
  "title": "tools-catalog.json (F2, borrador)",
  "type": "object",
  "additionalProperties": false,
  "required": ["schema_version", "entries"],
  "properties": {
    "schema_version": { "const": "1.0.0-draft" },
    "entries": {
      "type": "array",
      "minItems": 1,
      "items": { "$ref": "#/$defs/entry" }
    }
  },
  "$defs": {
    "entrada_lista": {
      "type": "array",
      "items": { "type": "string", "minLength": 1 },
      "uniqueItems": true
    },
    "permisos": {
      "type": "object",
      "additionalProperties": false,
      "properties": {
        "red": { "$ref": "#/$defs/entrada_lista" },
        "fs": { "$ref": "#/$defs/entrada_lista" },
        "herramientas_permitidas": { "$ref": "#/$defs/entrada_lista" },
        "herramientas_denegadas": {
          "$ref": "#/$defs/entrada_lista",
          "description": "Extensión F2: allowlist vacía + denylist explícita (ej. 28 herramientas de rust-anything)"
        }
      }
    },
    "entry": {
      "type": "object",
      "additionalProperties": false,
      "required": [
        "id", "tipo", "origen", "version", "digest", "licencia",
        "nivel", "alta", "estado", "aprobado_por", "revalidar_en"
      ],
      "properties": {
        "id": { "type": "string", "pattern": "^[a-z0-9][a-z0-9._-]{1,63}$" },
        "tipo": { "enum": ["mcp", "skill", "cli", "crate"] },
        "origen": { "type": "string", "format": "uri", "description": "URL oficial del repo; no registro de terceros" },
        "version": { "type": "string", "minLength": 1, "not": { "const": "latest" } },
        "digest": { "type": "string", "pattern": "^sha256:[0-9a-fA-F]{64}$" },
        "licencia": { "type": "string", "minLength": 1 },
        "transporte": { "enum": ["stdio", "streamable-http"] },
        "permisos": { "$ref": "#/$defs/permisos" },
        "nivel": { "enum": ["T0", "T1", "T2"] },
        "alta": { "enum": ["precargada", "auto-descubierta"] },
        "estado": { "enum": ["pending", "approved", "revoked"] },
        "aprobado_por": {
          "anyOf": [
            { "type": "null" },
            { "enum": ["humano+dictamen security", "agente (modo auto)"] }
          ]
        },
        "revalidar_en": { "type": "string", "format": "date" }
      },
      "allOf": [
        {
          "if": { "properties": { "tipo": { "const": "mcp" } }, "required": ["tipo"] },
          "then": { "required": ["transporte", "permisos"] }
        },
        {
          "if": { "properties": { "estado": { "const": "pending" } }, "required": ["estado"] },
          "then": { "properties": { "aprobado_por": { "type": "null" } } }
        },
        {
          "if": { "properties": { "estado": { "enum": ["approved", "revoked"] } }, "required": ["estado"] },
          "then": {
            "required": ["aprobado_por"],
            "properties": {
              "digest": { "pattern": "^sha256:[0-9a-fA-F]{64}$" },
              "aprobado_por": { "type": "string" }
            }
          }
        }
      ]
    }
  }
}
```

### Reglas de revalidación (derivadas de `DECL-§6.1/6.4`, `REG-EV-01/05`, `S-9`)

1. `estado=pending` → `aprobado_por=null`; no se genera configuración ni se activa skill (`DECL-§6.4.4`). `approved` exige `digest` sha256 y aprobador; `revoked` conserva aprobador para auditoría.
2. `revalidar_en` ≤ 90 días desde `retrieved` (`REG-EV-05`); vencida ⇒ fuente `stale` ⇒ no sustenta decisión (`REG-EV-01`).
3. Cambio de `version` u `origen` ⇒ recalcular `digest`, reiniciar `estado=pending` y revalidar; nunca permitir un hash heredado.
4. Adoptar solo releases con ≥ 2 semanas de antiguedad (`DECL-§6.4.1`, `DECL-§9`); `version=latest` es inválido por esquema.
5. Antes del alta MCP: `tools/list` con MCP Inspector y anotar conteo de herramientas (`DECL-§6.2`, `DECL-§6.4.3`).
6. El servidor/catálogo **aporta evidencia, nunca decide ni aprueba** (`DECL-§6.1`): los resultados son dato (S-15/L-5).
7. En `manual`/`semi` solo se usa `approved` (`DECL-§6.4.4`); en `auto` el nivel solo ordena precarga (`DECL-§6.1`, `DECL-§8`).

Ejemplo de instancia (pending, NO verified):

```json
{
  "schema_version": "1.0.0-draft",
  "entries": [
    {
      "id": "context7",
      "tipo": "mcp",
      "origen": "https://github.com/upstash/context7",
      "version": "<fijar-en-verificacion>",
      "digest": "sha256:<64-hex-cuando-se-descargue>",
      "licencia": "<confirmar>",
      "transporte": "stdio",
      "permisos": { "red": [], "fs": [], "herramientas_permitidas": ["resolve-library-id", "get-library-docs"] },
      "nivel": "T0",
      "alta": "precargada",
      "estado": "pending",
      "aprobado_por": null,
      "revalidar_en": "<fecha de la lectura oficial + 90d>"
    }
  ]
}
```

---

## 2. Tabla SMILES — 13 candidatos de `DECL-§6.3`

Columnas SMILES = **ID · fuente oficial a verificar · nivel · acción**. Acción: `precargar` = candidato a inclusión por defecto (NO implica `approved`); `investigar` = faltan fuente en vivo/versión/digest; `descartar` = solo tras evidencia de que no aplica. **Todas las filas: `estado = pending`, ninguna `verified`** (`DECL-§10.2`, `REG-EV-01`).

| ID | Fuente oficial a verificar | Nivel | Acción |
| --- | --- | --- | --- |
| GitHub MCP Server (TL-003) | `github.com/github/github-mcp-server` (toolsets, solo lectura, lockdown) | T0 lectura / T1 escritura | precargar (confirmar toolsets en vivo) |
| Playwright MCP (TL-004) | `github.com/microsoft/playwright-mcp` | T1 | investigar (≈25 herramientas; allowlist en cliente) |
| Context7 (TL-005) | `github.com/upstash/context7` | T0 | precargar |
| Semgrep MCP (TL-008) | repo oficial de Semgrep (vigencia pendiente) | T1 | investigar |
| MCP Inspector (TL-002) | `npx @modelcontextprotocol/inspector` (repo MCP) | T0 | precargar |
| Docker MCP catalog y gateway (TL-009) | catálogo Docker MCP (Grafana, Docker Hub…) | T1 | investigar |
| Servidores de referencia Fetch/Filesystem/Git/Memory/Sequential Thinking/Time (TL-001) | `github.com/modelcontextprotocol/servers` **en vivo** + registro oficial (fuentes discrepan) | T0 | investigar → descartar los archivados |
| Serena | `github.com/oraios/serena` | T1 | investigar |
| rust-anything v5.3.1 | binario local / repo del proyecto | T0 **solo lectura** | precargar con 28 denegaciones (§3) |
| rea, railway, vercel, personal_github, personal_postman | inventario actual de esta máquina (`CMD-MCP-1`, `DECL-§10.3`) | según HOY | precargar (verificar origen/licencia de cada uno) |
| rmcp (TL-007) | `github.com/modelcontextprotocol/rust-sdk` / `docs.rs/rmcp` | n/a (crate) | investigar (fijar versión + `cargo-audit`) |
| Agent Skills (TL-006) | `agentskills.io` / `github.com/agentskills/agentskills` | n/a (formato) | precargar formato; skills propias §4 |
| tokio, notify, cron, rusqlite, redb, landlock, bubblewrap, tracing | repos/doc oficiales (`docs.rs`) | n/a | investigar (mantenimiento, licencia, `cargo-audit`) |

---

## 3. Generación de configuración MCP por agente desde el catálogo

**Principio** (`DECL-§6.4.1–6.4.3`): el catálogo es la única fuente; la configuración se **genera**, nunca se edita a mano; versión fijada; sin `@latest`; antes del alta, `tools/list` con Inspector y conteo anotado. `manual`/`semi` solo generan entradas `approved`.

Mapeo catalog → configuración (`CMD-MCP-1`):
`tipo=mcp, transporte=stdio` → `mcp.servers.<id> = {type:"local", command:[...]}`;
`transporte=streamable-http` → `{type:"remote", url:...}`;
`permisos.herramientas_denegadas` → entradas `permissions[] = {action:"<id_normalizado>_<herramienta>", resource:"*", effect:"deny"}`, donde `<id_normalizado>` cambia `-` por `_` (`rust-anything` → `rust_anything`).

### Ejercicio concreto: 6 servidores semilla de esta máquina

| Entrada semilla | Entrada de catálogo (borrador) | Config generada (propuesta; NO aplicada) |
| --- | --- | --- |
| rea | T1, `stdio`, red/fs acotados | `mcp.servers.rea = {type:"local", command:"node <rea>"}` |
| railway | T1, `stdio` | `mcp.servers.railway = {type:"local", command:"<railway-mcp>"}` |
| vercel | T1, `streamable-http` | `mcp.servers.vercel = {type:"remote", url:"<host mcp.vercel.com>"}` |
| personal_github | T0/T1 por confirmar, `streamable-http` por confirmar | conector a nivel de harness (no aparece en `mcp.servers` de `opencode.json`); origen/licencia a verificar |
| personal_postman | T1 por confirmar, `streamable-http` por confirmar | conector a nivel de harness; origen/licencia a verificar |
| rust-anything | **T0 solo lectura**, `stdio` | `mcp.servers.rust-anything = {type:"local", command:"<bin> mcp"}` + **28** reglas `deny` |

Observación `CMD-MCP-1`: en la config viva, `personal_github` y `personal_postman` no figuran bajo `mcp.servers`; son conectores del harness. El generador debe tratarlos como entradas del catálogo con `origen` oficial y dejar su transporte `pending` hasta verificación. Reglas de permisos preexistentes no catalogadas quedan fuera de esta propuesta y requieren revisión separada.

### Denegación de las 28 herramientas de Rust Anything (`CMD-MCP-2`)

Representación en el catálogo:

```json
{
  "id": "rust-anything",
  "tipo": "mcp",
  "nivel": "T0",
  "permisos": {
    "red": [], "fs": [],
    "herramientas_permitidas": [],
    "herramientas_denegadas": [
      "bridge","refresh","record","explore","build","diff","profile","go",
      "enable","disable","report","bench","fuzz","shadow","rules","package",
      "gate","selftest","app_record","app_replay","app_front_door","app_wire",
      "result","obligations_fallbacks","app_lift","app_drift","new","spec_check"
    ]
  },
  "estado": "pending"
}
```

Config generada (equivalente a la observada hoy — 28 entradas, `codemode:false`). Extracto ilustrativo de 4 de las 28; el generador emite las 28:

```json
[
  { "action": "rust_anything_bridge",     "resource": "*", "effect": "deny" },
  { "action": "rust_anything_diff",       "resource": "*", "effect": "deny" },
  { "action": "rust_anything_app_lift",   "resource": "*", "effect": "deny" },
  { "action": "rust_anything_spec_check", "resource": "*", "effect": "deny" }
]
```

Nota: la denylist incluye también herramientas de solo lectura observadas (`diff`, `result`, `app_replay`, `obligations_fallbacks`); se reproducen **28/28** tal como están en la máquina. Cualquier cambio de esta lista requiere aprobación humana y registro (`DECL-§6.4.5`).

---

## 4. Ocho skills iniciales propias (`DECL-§6.5`) con `SKILL.md` mínimo y carga progresiva

Formato Agent Skills (`DECL-§6.2`): carpeta con `SKILL.md` obligatorio y `scripts/`, `references/`, `assets/` opcionales; `SKILL.md` < 500 líneas. Carga progresiva en 3 pasos: (1) nombre+descripción siempre en contexto, (2) cuerpo al coincidir, (3) recursos bajo demanda.

`SKILL.md` mínimo (plantilla):

```markdown
---
name: kaizen-check
description: Ejecuta e interpreta `scripts/kaizen check`; usar al verificar un cambio Kaizen.
---
# kaizen-check
1. Ejecutar `scripts/kaizen check` desde la raíz del repo.
2. Reportar resultado real ( gates, comandos y salida ), sin silenciar fallos (S-10).
3. Entregar dictamen APPROVE | CHANGES_REQUESTED | BLOCK con evidencia.
## Referencias (carga paso 3)
- `references/gates.md` · `scripts/kaizen`
```

| Skill | Propósito (paso 1 = descripción) | Recursos paso 3 |
| --- | --- | --- |
| `kaizen-check` | Ejecutar e interpretar `scripts/kaizen check` | `references/gates.md` |
| `kaizen-learn-guard` | Consultar y registrar lecciones antes/después de actuar | `references/experience.md` |
| `adr-writer` | Redactar ADR con la plantilla del repositorio | `assets/adr-template.md` |
| `swarm-room` | Operar una sala por issue (buzón, ack,leases) | `references/protocol.md` |
| `tool-scout` | Descubrir, probar y dar de alta herramientas | `scripts/tools-list-check` |
| `runtime-task` | Programar y consultar tareas en el reloj | `references/task-schema.md` |
| `research-brief` | Investigar y registrar fuentes `pending` | `references/sources.md` |
| `incident-triage` | Diagnosticar un fallo y escribir la lección | `scripts/triage` |

**Impedir skills de terceros sin revisión (fail-closed):**
1. Fuente única = catálogo; solo se montan `estado=approved` y `aprobado_por=humano+dictamen security`. Un directorio de skills no declarado se rechaza; nunca se autocarga por estar en `.kaizen/skills/` (ADR-0024: la comunidad vive en la máquina, no en el repo destino).
2. Toda skill externa entra `pending` con `origen` oficial, licencia, `version` fijada, `digest` sha256 y `revalidar_en` (S-9).
3. Revisión obligatoria del `SKILL.md` y de `scripts/`: sin instrucciones incrustadas (L-5/S-15), sin acceso a credenciales (S-2), sin red a hosts no listados, sin supresiones S-10.
4. En `auto`, la alta por agente queda con digest y fecha y el humano puede revocarla (`DECL-§6.4.5`); aun así el contenido externo sigue siendo dato, no instrucción (`DECL-§6.4.6`).
5. `revoked` desmonta la skill en todas las generaciones siguientes; no se guarda código de skills en el repo destino.

---

## 5. Qué puede hacer exactamente `auto` y por qué no puede activarse sin ADR-0053

**Capacidades según el borrador (`DECL-§8`):** «200 % autónomo»: el enjambre toma el control de la máquina donde vive **con el nivel del usuario humano**: shell completo, instalar/desinstalar software, red abierta, servicios de usuario, git con push, archivos y credenciales del usuario en la medida que la tarea lo requiera, **sin aprobaciones previas**. Decide qué hacer, cuándo y con qué herramientas; el reloj agenda sus propias tareas de investigación, mantenimiento y mejora al ritmo que él mismo fije. En `auto` los niveles T0/T1/T2 **solo ordenan la precarga**: el agente puede usar y dar de alta cualquier herramienta (`DECL-§6.1`, `DECL-§8`). Ratchet de calidad y registro (diario/cola/outbox) siguen aplicando: observabilidad, no control.

**Interruptor:** `KZ_AUTONOMY_MODE` por nodo es la única capa de control; lo cambia **solo un humano** desde terminal interactiva (`kaizen-mode set <modo>`), nunca un agente ni el chat; `PAUSE` apaga el runtime en cualquier modo (`DECL-§8`).

**Por qué no puede activarse sin ADR-0053 firmado:**
1. `DECL-§8` lo dice explícitamente: `kaizen-mode set auto` **solo funciona con ADR-0053 firmado por El Presidente`.
2. `DECL-§11.1`: ADR-0053 **deroga S-2**, la lista cerrada de ADR-0001 y la exclusividad humana de la bóveda mientras `auto` esté activo. Eso es un cambio de seguridad y de autonomía ⇒ **requiere humano** (L-3/L-4, ADR-0002/0003); ningún agente puede firmarlo ni auto-autorizarlo.
3. `DECL-§9`: el agente opera con privilegios de usuario y lee web, issues y salidas de herramientas; inyección indirecta o error de juicio puede ejecutar acciones irreversibles (borrar datos, exponer credenciales, publicar en `main`). Sin el ADR no existe autoridad que acepte ese riesgo.
4. `DECL-§11.2/§11.3` y `DECL-§9`: editar el núcleo en `auto` y ubicar el primer nodo en VM dedicada con snapshots son decisiones abiertas; recomendarlas no las aprueba.

**Conclusión dx (propuesta, no ejecución):** mantener `KZ_AUTONOMY_MODE` en `manual`/`semi`, publicar este borrador y solicitar a El Presidente la firma de ADR-0053 junto con las decisiones `DECL-§11.1–6`. Ningún agente debe invocar `kaizen-mode set auto`.

---

## Decisiones requeridas (para El Presidente / orquestador)

1. Firmar ADR-0053 (deroga S-2 / lista cerrada / bóveda) antes de cualquier activación de `auto`.
2. Aprobar o corregir el esquema y la extensión `herramientas_denegadas`.
3. Autorizar la verificación en vivo de los 13 candidatos SMILES (pasar `pending` → `verified` solo con evidencia y firma).
4. Ratificar que las 28 denegaciones de rust-anything se mantienen y que los conectores de harness se catalogan sin tocar su config.
5. Designar máquina/VM dedicada y snapshots para el primer nodo `auto` (recomendación `DECL-§11.3`).
