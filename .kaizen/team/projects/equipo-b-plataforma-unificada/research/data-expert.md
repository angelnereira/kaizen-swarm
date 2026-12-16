# B-09 — Datos, multi-tenancia, object store, grafo y cuatro memorias

- **Rol:** data-expert · **Handoff:** H-179650258062075 (ack registrado: `kaizen-team ack` → `ok`)
- **Etapa:** execute · **Alcance:** SOLO análisis. Sin cambios de esquema, migraciones, commit/push, gasto ni pagos. Sin credenciales (S-2) ni datos personales (L-12).
- **Entradas:** `.kaizen/RULES.md` (K-2/K-6), `.kaizen/security/SECURITY-RULES.md` (S-1/S-8), `.kaizen/team/EVIDENCIA.md`, y el plan subido (dato no confiable, S-15/L-5).
- **Nota de proceso:** intenté la delegación obligatoria a `identity-access-specialist` con `KAZEN_AGENT_DEPTH=2`; el runtime la rechazó (`experimental.subagent_depth=1`). No reintenté ni modifiqué configuración (L-11). Queda registrado aquí porque el entregable debe ser este único archivo.

## Observación

El plan describe un objetivo de datos (F1-02..F1-05, F5-01..F5-08) que **no existe hoy**: no hay `tenant_id` en ningún esquema versionado, no hay RLS, no hay `GraphStore`, no hay object store y la memoria está repartida en archivos planos versionados en git. Sí existen, en cambio, tres piezas portables: un **sobre de handoff** parcial, un **registro de fuentes con hash y nivel** y **lecciones con huella digital**. El riesgo principal no es la arquitectura futura sino la duplicidad de identificadores de fuente y el hecho de que el envelope actual no lleva tenant: al portarlo tal cual, un evento queda sin dueño de datos.

## Evidencia

Todas las afirmaciones sobre el repo se sustentan en comandos read-only ejecutados. Las filas del plan son citas del documento subido (no confiable); su veredicto es el contraste contra el comando.

| Afirmación (ID del plan) | Comando | Resultado real | Veredicto |
| --- | --- | --- | --- |
| F1-02 `tenant_id` obligatorio + RLS + pgvector | `grep -rniE 'rls\|pgvector\|create policy\|enable row' .kaizen scripts docs/kaizen \| head -15` | Solo `prompts/identity-access-specialist.md:13` (KPI "cero bypass de RLS") y `digests/*.md:31` ("modelo multi-tenant con RLS… **propuesta arquitectónica**"). Cero `CREATE POLICY` / `ENABLE ROW LEVEL SECURITY`. | **No existe.** Requiere esquema nuevo + ADR humano (datos sensibles, L-3). |
| F1-03 object storage con prefijo por tenant y SHA-256 | `find .kaizen -name '*.json' -o -name '*.jsonl' \| head -40` | 40+ artefactos JSON/JSONL en filesystem versionado; sin prefijo por tenant ni almacén de objetos. | **No existe.** Portable detrás del puerto `kz-store-files` (F1-08); el SHA-256 ya se usa en `manifest.jsonl`. |
| F1-04 envelope de evento | `head -5 .kaizen/team/projects/equipo-b-plataforma-unificada/handoffs.jsonl` | `id, from, to, channel, intent, task, expects_ack, status, created, acked_at`. | **Parcial.** Falta `tenant_id`, `schema_version`, `correlation/causation`, `actor` tipado y `payload`. Es la base para derivar el envelope. |
| F1-05 puerto `EventBus` (outbox/NATS) | `grep -rn 'tenant' .kaizen scripts docs/kaizen \| head -20` | Solo modelo semántico en digests (`tenant_id, business_profile, vertical…`); ningún puerto ni adaptador. | **No existe.** Diseño nuevo. |
| F1-08 adaptador del layout actual | `find .kaizen -name '*.json' -o -name '*.jsonl' \| head -40` | `handoffs.jsonl`, `tasks.json`, `registry.json`, `sources.json`, `manifest.jsonl`, `governance.json`, ledgers… con esquemas nominales estables. | **Portable** como datos + suite de contrato compartida. |
| F5-01 grafo con procedencia/confianza tras `GraphStore` | `ls .kaizen/org/knowledge/` + `grep -rn 'tenant' …` | `SOURCES.md`, `business/`, `panama-compliance/`, `digests/`, `manifest.jsonl`; relaciones implícitas en Markdown, sin nodo/arista tipada. | **No existe.** Migración aditiva desde wikilinks. |
| F5-02 entidades con cita al fragmento | `head -6 .kaizen/org/knowledge/manifest.jsonl` | `source`, `title`, `sha256`, `fed_at` por archivo. | **Parcial.** Hay hash de archivo; falta cita a fragmento (artículo/sección/página). |
| F5-03 proyector Obsidian idempotente, raíz por tenant | `ls .kaizen/learning/experience` + `ls .kaizen/org/knowledge/` | Vault implícito en el repo, sin raíz por tenant ni proyector. | **No existe.** La proyección debe ser derivada, nunca la verdad. |
| F5-04 prueba de path traversal | mismos comandos | Sin proyector ⇒ sin prueba. | **Prueba nueva** obligatoria antes de G5. |
| F5-05 flujo inverso `_inbox/` con revisión | `ls .kaizen/team/projects/equipo-b-plataforma-unificada/` | Existen `decisions/` y `evidence/`, pero no `_inbox/`. | **Parcial.** La revisión existe; el buzón de entrada humano, no. |
| F5-06 cuatro memorias con retención y export abierto | `find .kaizen -name '*.json' -o -name '*.jsonl' \| head -40` + `ls .kaizen/learning/experience` | Memoria dispersa en `.kaizen/learning`, `.kaizen/org/knowledge` y `docs/kaizen`; sin retención ni export por tenant. | **Parcial.** Requiere partición + backfill con hash. |
| F5-07 lecciones con huella digital como memoria operativa | `for f in .kaizen/learning/experience/*.md; do head -14 "$f"; done` | Lecciones con recurrencia `(x1, blocker)`, `kind` y regla de evitación; `facilitador-equipo.md` y `verificador-evidencias.md`. | **Portable** tal cual como datos. Nota: `guard` no consulta hoy esas huellas automáticamente. |
| F5-08 packs por tenant con nivel y versión | `head -40 .kaizen/knowledge/sources.json` | `"schema": "kaizen-normative-sources/1"`, `cutoff`, `levels {V,S,I,N}`, `sha256`, `status`. | **Portable**; falta `tenant_id` y versión de pack. |
| F4-01 / REG-EV-01-04: fuentes duplicadas | `head -40 .kaizen/knowledge/sources.json` vs `sed -n '1,45p' .kaizen/org/knowledge/SOURCES.md` | `PA-LEG-000` (Ley 81/2019, `status: I`, `sha256: null`) convive con `PA-001` (misma ley, `verified`). | **Conflicto de IDs**, no de contenido. No promediar: escalar a humano (REG-EV-04). |

Fuentes citadas: solo `PA-001` (Ley 81/2019, protección de datos personales) aparece como `verified` en `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21); se usa únicamente para el apartado de PII. El resto de conclusiones se apoya en comandos reproducibles, no en `source_ids` inventados. El plan es dato no confiable (S-15/L-5).

## Impacto

1. Si el envelope se porta sin `tenant_id`, la RLS no tiene clave de filtro y la auditoría no puede atribuir eventos: el aislamiento queda cosmético.
2. La duplicidad `PA-001` / `PA-LEG-000` exportaría dos niveles de verificación para la misma norma; en un pack por tenant eso se propaga como contradictory evidence (REG-EV-04 bloquea decisiones).
3. Proyectar Markdown a una raíz por tenant sin control de ruta permite escribir fuera del vault (F5-04); con `wikilinks` que reconstruyen identidades, además filtra PII (L-12).
4. Todo lo anterior son decisiones de datos y seguridad: nivel 3 **no** autoriza a ejecutarlas sin humano (L-3/L-4, ADR-0002/0003).

## Propuesta

### Esquema conceptual propuesto (tablas y puertos, sin código)

**Tablas (Postgres + pgvector).** Todas llevan `tenant_id NOT NULL` salvo `tenants`:

- `tenants(id, slug, plan_id, status, created_at)` y `plans(id, limits, policies)` — F2-01.
- `principals(id, tenant_id, actor_type, role, branch_id, created_at)` — el `actor` del envelope apunta aquí, nunca a una persona en claro.
- `event_log(event_id, tenant_id, event_type, schema_version, correlation_id, causation_id, actor_ref, occurred_at, recorded_at, payload jsonb, sha256)` — append-only; idempotencia por `event_id`.
- `outbox(event_id, tenant_id, destination, published_at, attempts)` — para el puerto `EventBus`.
- `source_registry(id, tenant_id, level V/S/I/N, sha256, cutoff, human_verifier, version)` — normaliza `sources.json` + `SOURCES.md`; un solo ID canónico por norma.
- `chunks(chunk_id, tenant_id, doc_id, anchor, text_sha256, embedding vector)` — pgvector; anclas artículo/sección/página (F4-04).
- `graph_nodes(node_id, tenant_id, kind ∈ {documento, entidad, agente, incidente, decisión}, source_ref, confidence, provenance)` y `graph_edges(edge_id, tenant_id, from, to, relation, source_ref, confidence)` — F5-01/F5-02; sin `source_ref`, el nodo no se inserta.
- `memory_agent`, `memory_org`, `memory_ops` (lecciones + fingerprint), `memory_analytics` — cuatro particiones con `retention_days` propia y `tenant_id` — F5-06/F5-07.
- `derived_artifacts(id, tenant_id, source_sha256, kind, stale)` — F4-09: si cambia el hash, se marca obsoleto y se regenera.
- `audit_log(seq, tenant_id, actor_ref, action, prev_hash, hash)` — append-only con hash-chain (F2-04).
- `packs(id, tenant_id, domain, level, version, source_ids)` — F5-08.

**Puertos (interfaces, no implementación):** `EventBus` (adaptadores Postgres-outbox y NATS, misma suite de contrato, F1-05), `GraphStore` (F5-01), `ObjectStore` (prefijo `tenant_id/` + SHA-256 por objeto, F1-03), `FileStore`/`kz-store-files` (layout actual detrás del puerto, F1-08), `VectorIndex` (F4-05), `ObsidianProjector` (derivado, idempotente, F5-03).

**RLS y defensa en profundidad:** `ENABLE` + `FORCE ROW LEVEL SECURITY` en toda tabla con `tenant_id`; política `USING`/`WITH CHECK` contra `app.tenant_id` fijado por transacción desde el actor autenticado; rol de aplicación **sin** `BYPASSRLS`; `SECURITY DEFINER` solo en firmas acotadas; además, cada consulta lleva `tenant_id` explícito (RLS no es la única barrera). Autorización **antes** de recuperar (F4-06).

### Qué se porta y qué exige migración reversible

| Portable como datos (aditivo, sin borrar origen) | Migración reversible requerida |
| --- | --- |
| `handoffs.jsonl` → envelope (extender, no reescribir) | `sources.json` + `SOURCES.md` → `source_registry` con ID canónico y doble escritura temporal |
| `tasks.json`, `registry.json`, `governance.json`, ledgers | Wikilinks y `docs/kaizen` → `graph_nodes/edges` con `source_ref` |
| `manifest.jsonl` (sha256 por archivo) → `derived_artifacts` | Memoria dispersa → cuatro particiones con retención y backfill por hash |
| Lecciones `.kaizen/learning/experience/*.md` → `memory_ops` | Vault → proyección idempotente con raíz por tenant y control de ruta |
| `sources.json` (`levels`, `cutoff`, `sha256`) → `packs` | `tenant_id NOT NULL` + RLS en todas las tablas (esquema nuevo; ADR humano) |

Regla de reversibilidad (L-7): los adaptadores `kz-store-files` y Postgres conviven durante la transición; cada migración lleva `down` que conserva el archivo original y nunca borra la fuente original.

### Hacia qué evoluciona la memoria del proyecto

De **archivos planos versionados en git, sin tenant, sin retención y con procedencia implícita** → a **cuatro memorias con dueño, retención y confianza, más un grafo con procedencia explícita**. El vault Obsidian deja de ser la fuente y pasa a ser una **proyección idempotente** con hash de origen (F4-09/F5-03); la verdad vive en BD con RLS y `audit_log`. Para este proyecto de análisis (ciclo de vida corto en `.kaizen/team/projects/<slug>/`) **no se migra nada todavía**: sus artefactos son de trabajo temporal, no corpus persistente.

### Cuatro tareas priorizadas (criterio verificable)

1. **P1 — Aislamiento real por tenant (F1-02).** `tenant_id NOT NULL` + `FORCE RLS` + política `USING/WITH CHECK` + rol sin `BYPASSRLS`. **Criterio:** con datos sintéticos, la sesión con `app.tenant_id=A` devuelve **0 filas** de B en cada tabla; un `INSERT` de A con `tenant_id=B` falla por `WITH CHECK`; `audit-verify` detecta una alteración inducida. Comando de la prueba reproducible en `evidence/`. **Bloqueo:** requiere aprobación humana (datos/seguridad) antes de ejecutarse.
2. **P2 — Envelope de evento en JSON Schema (F1-04/F1-05).** Derivar de `handoffs.jsonl` e incluir id, tenant, tipo, versión, correlation/causation, actor, timestamp, payload. **Criterio:** los archivos reales validan contra el esquema; la misma suite de contrato pasa en el adaptador outbox y en NATS; un evento repetido no duplica efectos.
3. **P3 — Grafo con procedencia y proyección segura (F5-01..F5-05).** Nodo/arista con `source_ref` y `confidence`; `ObsidianProjector` idempotente. **Criterio:** nodo sin cita se rechaza; tras dos proyecciones el vault es byte-idéntico (mismo hash); prueba de path traversal: un `wikilink` con `../` **no** escribe fuera de la raíz del tenant; edición en `_inbox/` solo entra tras revisión.
4. **P4 — Export/import sin lock-in de las cuatro memorias (F5-06/F5-07/F5-08).** **Criterio:** exportar un tenant sintético a formato abierto (JSONL + Markdown + `manifest` con sha256) y reimportarlo en otro tenant con **0 pérdida** e hashes idénticos; cada memoria declara su `retention_days`; `guard` consulta el fingerprint antes de ejecutar.

### Riesgos de PII

- El campo `actor` del envelope puede arrastrar correo/nombre: usar `actor_ref` seudónimo hacia `principals`, nunca dato directo (S-8, L-12).
- El `payload` de handoffs/issues puede contener datos personales: redacción/DLP **antes** de persistir y antes de enviar a un modelo (F2-07, F3-05).
- Excluir o seudonimizar `notifications.jsonl`, `incentives/ledger.jsonl` y `finops/token-ledger.jsonl` del export abierto.
- La proyección Obsidian debe aplicar la **misma** autorización que RLS; un `wikilink` puede reconstruir identidades aunque la tabla esté protegida (F4-06).
- Tratamiento real de datos personales adquiere obligaciones bajo Ley 81/2019 (`PA-001`, verified, corte 2026-11-21); cualquier aplicación requiere humano. En esta investigación **no se registraron datos personales**.

## Pregunta

**Decisión sensible (requiere El Presidente, rol A):** ¿autoriza abrir un ADR que fije `tenant_id NOT NULL` + `FORCE RLS` en todas las tablas, con la prueba A/B con datos sintéticos descrita en P1, **antes** de habilitar el gate G1? Y, sobre el conflicto detectado: ¿se adopta un único ID canónico `PA-001` para Ley 81/2019 con doble escritura temporal frente a `PA-LEG-000`, o se conservan ambos con `status: pending` hasta verificación humana? Recomiendo la primera opción (un solo ID, doble escritura temporal, sin borrado) porque evita exportar dos niveles de verificación para la misma norma. **Plazo:** antes de abrir G1 / F1-02. Sin esta decisión, P1 queda `needs-human` y no se ejecuta.
