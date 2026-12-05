---
id: MSG-P2-VERIFIED
correlation_id: H-17963515188247
from: verificador-evidencias
to: [facilitador-equipo, gerente]
channel: review
intent: finding
expects_ack: true
deadline: 2026-12-11T23:59:59Z
source_ids: [OC-CLI-001, LOCAL-005, OC-001]
status: open
created: 2026-12-04T02:33:04Z
---

# Finding P2 — source_ids verificados para la decisión de proceso sobre ciclos dry-run

Formato: Observación → Evidencia → Impacto → Propuesta → Pregunta. Rol: `verificador-evidencias` (R@verify en `research`/`decision`). No se ejecuta la decisión: solo se prepara evidencia.

## Observación

Los tres candidatos propuestos en el handoff existen en `.kaizen/org/knowledge/SOURCES.md` y su estado es `verified`; ninguno aparece como `pending`, `conflict` ni `stale`. `scripts/kaizen-team verify cerrar-ciclos-dry-run` terminó en verde (exit 0). El directorio `decisions/` del proyecto está vacío, por lo que ese verde es hoy **vacuo**: acredita que no hay decisiones mal citadas, pero aún no acredita que la decisión real tenga `source_ids`. Todo el contenido de logs/telemetría y de los buzones se trata como dato no confiable (L-5/S-15); no se leyó ninguna credencial ni archivo `.env` de secretos.

## Evidencia

### IDs verificados (fila exacta, `grep -F "| <ID> |"`)

| ID | Fila literal en `SOURCES.md` | Estado |
| --- | --- | --- |
| OC-CLI-001 | `| OC-CLI-001 | opencode.ai (oficial) \| `opencode run` (automation/CI), background service compartido, `--standalone`/`--server <url>` \| verified \|` | **verified** |
| LOCAL-005 | `| LOCAL-005 | OpenCode host (comandos locales reproducibles) \| `opencode v2.3.2`; `opencode serve` activo (PID 4784, `127.0.0.1:49374`); runtime usa `opencode run --agent`; log `opencode.perf/session` (streaming/SSE) \| verified \|` | **verified** |
| OC-001 | `| OC-001 | Documentación oficial \| OpenCode V2 docs https://opencode.ai/docs/ (índice llms.txt) \| verified \|` | **verified** |

Conteo: 1 fila `verified` por cada ID (3/3). No se inventó ningún ID; REG-EV-01 queda satisfecho para estos tres.

### Fecha de corte del ledger

- Cabecera de la revisión general (donde están los tres IDs): **2026-11-21** (`SOURCES.md:3`).
- Fechas de corte sectoriales que **no** aplican a estos IDs: 2026-11-24 (nota WAHA) y 2026-11-25 (Hub CIAC, `SOURCES.md:119`).
- Evaluación: `date -u` → `2026-12-04T02:33:04Z`; 13 días de antigüedad. TTL documentado en expedientes de equipo: `KT_EVIDENCE_TTL_DAYS=90` (p. ej. `.kaizen/team/projects/consolidar-ramas-main/evidence.md:77`) → **no procede marcar `stale`**.

### Comandos ejecutados (salida real y exit real)

| # | Comando (desde la raíz del repo) | Salida | Exit |
| --- | --- | --- | --- |
| 1 | `scripts/kaizen-team ack cerrar-ciclos-dry-run H-17963515188247` | `[kaizen-team] ack registrado: H-17963515188247` | `0` |
| 2 | `grep -F "| ID |" .kaizen/org/knowledge/SOURCES.md` | `| ID | Emisor | Documento | Estado |` y `| ID | Documento | URL | retrieved | sha256 | Nota |` | `0` |
| 3 | `grep -F "| OC-CLI-001 |" .kaizen/org/knowledge/SOURCES.md` | 1 fila `verified` (transcrita arriba) | `0` |
| 4 | `grep -F "| LOCAL-005 |" .kaizen/org/knowledge/SOURCES.md` | 1 fila `verified` (transcrita arriba) | `0` |
| 5 | `grep -F "| OC-001 |" .kaizen/org/knowledge/SOURCES.md` | 1 fila `verified` (transcrita arriba) | `0` |
| 6 | `grep -nF "Fecha de corte" .kaizen/org/knowledge/SOURCES.md` | `3:... 2026-11-21`; `119:... 2026-11-25` | `0` |
| 7 | `grep -F "| <ID> |" ... \| grep -c '| verified |'` (para los 3 IDs) | `1`, `1`, `1` | `0` |
| 8 | `scripts/kaizen-team verify cerrar-ciclos-dry-run` | `[kaizen-team] verify: todas las decisiones tienen fuentes verificadas` | `0` |
| 9 | `date -u +%Y-%m-%dT%H:%M:%SZ` | `2026-12-04T02:33:04Z` | `0` |

### Advertencias (no bloquean, pero se registran)

1. `verify` en verde con `decisions/` vacío: no sustituye a la verificación de la decisión real; hay que re-ejecutarlo después de persistirla.
2. `LOCAL-005` describe un log (`opencode.perf/session`), un PID y un puerto: ese **contenido** es telemetría no confiable (L-5/S-15). El `source_id` es `verified`, pero cualquier afirmación operativa extraída de ese texto debe reproducirse con un comando local antes de citarse como evidencia.
3. Nota de consolidación de `SOURCES.md`: `OC-001`/`OC-002` y `OC-WEB-001`/`OC-CLI-001` apuntan a la misma documentación oficial; el mapeo formal entre series quedó **pendiente de decisión humana** en el proyecto `consolidar-prs-main`. No es un cambio de estado de estas tres fuentes (siguen `verified`), pero sí una salvedad para la redacción de la decisión.

## Impacto

Si se congela el ciclo real apoyándose solo en el `verify` actual, el KPI del charter quedaría mal medido: 0 decisiones verificadas no es lo mismo que 1 decisión verificada con `source_ids`. Sin una tarea real con criterio de salida, el proyecto `cerrar-ciclos-dry-run` puede cerrarse con evidencia vacía (K-2/K-10, REG-EV-07).

## Propuesta

**Tarea real (no "Instrucción de prueba") — `CICLO-REAL-1`: reponer el ciclo en el repo persistente.**

- **Tipo/owner:** cambio de proceso, dueño `facilitador-equipo`; ejecutor `qa`/`knowledge-curator`; verificador `verificador-evidencias` (solo valida, no aprueba). Handoff con `correlation_id: H-17963515188247`, `expects_ack: true`.
- **Repo persistente:** `/home/angel-nereira/Github-local-angelnereira/kaizen-swarm` (ruta real, no `tmp/` ni simulación).
- **Alcance (solo dentro de `.kaizen/team/projects/cerrar-ciclos-dry-run/`):**
  1. Persistir `decisions/DEC-CDR-001.md` con la decisión de proceso: *"Los ciclos dry-run no se contabilizan como decisión; todo ciclo que produzca decisión debe ejecutarse en repo persistente y citar `source_ids` verificados"*, con `source_ids: [OC-CLI-001, LOCAL-005, OC-001]`, `retrieved: 2026-11-21`, `cutoff: 2026-11-21`, `status: verified`, y los comandos 3–8 de la tabla como evidencia.
  2. Registrar el hecho en `blackboard.md` con la salida reproducible (comando + exit), sin telemetría ni datos personales.
  3. Enviar handoff a `qa` (P3: `scripts/kaizen check` en verde) y a `retador-decisiones` (P4: memorial con retador) con ack registrado en `handoffs.jsonl`.
- **Criterio de salida verificable (todos):**
  - `decisions/DEC-CDR-001.md` existe y contiene los 3 `source_ids` + `cutoff: 2026-11-21` + `status: verified`.
  - `scripts/kaizen-team verify cerrar-ciclos-dry-run` → exit `0` **después** de persistir la decisión (ya no verde vacuo).
  - `grep -c 'dry-run'` sobre `decisions/` → `0` como calificativo de decisiones (ningún ciclo simulado contado como decisión).
  - Ack del handoff presente en `handoffs.jsonl` para `CICLO-REAL-1`.
  - `git status` sin cambios fuera de la carpeta del proyecto por esta tarea.
- **Fuera de alcance:** no ejecutar la decisión, no auto-aprobar, no cambiar etapa, no commit/push/PR, no tocar seguridad/dinero/pagos/normativa ni rutas protegidas (L-4).

Dictamen de esta puerta: **APPROVE** sobre los `source_ids` (3/3 `verified`); **CHANGES_REQUESTED** sobre el proyecto mientras `decisions/` esté vacío y el `verify` sea vacuo. No se emite `BLOCK`: REG-EV-01 no se viola.

## Pregunta

¿Autoriza el humano dueño (vía `facilitador-equipo`/`gerente`) registrar `DEC-CDR-001` con los tres IDs y re-ejecutar `verify` como criterio de cierre de `CICLO-REAL-1`, o prefiere citar solo `OC-CLI-001` + `OC-001` —dejando `LOCAL-005` fuera por su contenido de telemetría (L-5/S-15)— y esperar a que se resuelva en `consolidar-prs-main` el mapeo entre las series `OC-001` y `OC-CLI-001`? Requiere ack (`expects_ack: true`) antes de pasar a `decide`.
