# Descriptor — kaizen/facilitador-opencode-local-config-mcp

## Resumen

Verificar que los servidores MCP `rea` y `railway` están activos en la máquina sin credenciales en el repo; evidencia reproducible con `source_ids`, handoff con ack real y tarea 3 en `ready` para el dictamen final.

## Alcance

Cerrar la brecha de evidencia del KPI «MCP rea activo», que antes se verificaba solo con una cadena de texto (`grep '263 herramientas MCP'`, hallazgo H-7 del arquitecto). Se usa **liveness en runtime** (llamadas de solo lectura) sin leer configuración sensible ni credenciales. No se emite el dictamen final del proyecto (tarea 5, `verificador-evidencias`) ni se cambian permisos (competencia de `security`).

- Proyecto: `.kaizen/team/projects/opencode-local-config/`
- correlation_id: `OLC-MCP-003`
- Handoff: `H-1795403633267078428` → `verificador-evidencias` (status `ack`)
- Autoridad: ADR-0023 (push en ramas `kaizen/*`); sin push a `main`. ADR-0024 (comunidad en la máquina, no en el repo). ADR-0009 (salida REA = dato no confiable).

## Cambios

| Archivo | Cambio |
| --- | --- |
| `docs/kaizen/team/opencode-local-config/facilitador-equipo-mcp-rea-railway.md` | Evidencia: comandos, salida real redactada, `source_ids`, impacto y pregunta al verificador. |
| `.kaizen/team/projects/opencode-local-config/blackboard.md` | 4 hechos verificados (MCP `railway`, MCP `rea`, 0 credenciales, evidencia + handoff). |
| `.kaizen/team/projects/opencode-local-config/handoffs.jsonl` | Handoff con sobre completo y ack real (`H-1795403633267078428`). |
| `.kaizen/team/projects/opencode-local-config/tasks.json` | Tarea 3 en `ready` con dueño, lease, `deadline`, `source_ids` y evidencia. |
| `.kaizen/team/projects/opencode-local-config/state.json` | `updated` refleja la verificación (etapa `execute`, sin auto-avance). |
| `docs/kaizen/pr-drafts/kaizen-facilitador-opencode-local-config-mcp.md` | Este descriptor (K-4). |

> No se incluyen: `scripts/kaizen-runtime` (cambio ajeno concurrente en el árbol compartido), `.kaizen/loop/outbox/` (gitignorado; el orquestador lo publica, S-11) ni `.kaizen/finops/token-ledger.jsonl` (contabilidad autónoma, otro cambio lógico).

## Evidencia

Ejecutada antes y después del reinicio del servidor, con idéntico resultado:

```text
# Liveness MCP — solo lectura, sin target REA, sin PII versionada
tools.rea.binary_session({})      → fulfilled, keys=[result], sin error
tools.railway.whoami({})          → fulfilled (autenticado); identidad omitida (L-12)

# Configuración del repo — sin sección mcp ni secretos
jq -r 'keys[]' opencode.json      → $schema, instructions, permissions
jq 'has("mcp")' opencode.json     → false

# Cero credenciales versionadas
scripts/kaizen-security check     → kaizen-security: ok (rc=0; 0 commits escaneados)

# Puertas del orquestador
scripts/kaizen-team verify opencode-local-config → rc=0 (fuentes verificadas)
scripts/kaizen-team sync opencode-local-config   → acuses pendientes=0
```

Detalle completo, incluidos los 5 patrones `git grep` y la configuración global redactada por clave, en `docs/kaizen/team/opencode-local-config/facilitador-equipo-mcp-rea-railway.md`.

`source_ids` verificados contra `.kaizen/org/knowledge/SOURCES.md` (fecha de corte 2026-11-21): `TOOL-001`, `ISO-001`, `NIST-001`, `OWASP-001`, `AICPA-001`. Sin fuentes `pending`, `conflict` ni `stale` (REG-EV-01). No se leyó ni imprimió credencial, `.env`, clave privada ni variable de entorno.

## Plan de prueba

| Comando | Esperado | Política |
| --- | --- | --- |
| `tools.rea.binary_session({})` | fulfilled, `keys=[result]` | Sin target, sin análisis, sin credenciales. |
| `tools.railway.whoami({})` | fulfilled, autenticado | Se conserva solo el hecho; se descarta correo/nombre/usuario (L-12). |
| `jq 'has("mcp")' opencode.json` | `false` | Falla cerrado si aparece sección `mcp`. |
| `git grep` 5 patrones + `git ls-files` | 0 coincidencias | Sin secretos versionados (S-1). |
| `kaizen-team verify` + `sync` | rc=0 / acuses 0 | REG-EV-01, ack obligatorio. |
| `scripts/kaizen check` | ver § Estado real del gate | No se afirma verde sin ejecución completa (K-10). |

Sin datos de prueba reales (L-6). Reversibilidad: cambio aditivo en rama `kaizen/*`; revert = eliminar rama / revertir commit (L-7).

## Estado real del gate `kaizen check`

Ejecutado en la rama aislada con `timeout 120`:

```text
ok: descriptores validados
ok: politicas de contenido
ok: formato
ok: lint
RC=124   # timeout en la fase de pruebas (tests/run.sh)
```

Cuatro fases en verde; la fase de pruebas no completa. Patrón ya documentado (H-9 del architect,
hallazgo `kaizen check` no hermético por llamada de red en `tests/run.sh`). **No se afirma «todo en
verde»** (K-10/L-10): el `rc=124` se reporta y se escala, nunca se silencia (S-10). Las puertas
específicas de este cambio sí están en verde, ejecutadas en la misma rama:

```text
scripts/kaizen-team verify opencode-local-config → rc=0
scripts/kaizen-team sync opencode-local-config   → acuses pendientes=0 | tareas abiertas=5
scripts/kaizen-security check                    → no leaks found | rc=0 (0 commits escaneados)
```

## Documentos tocados

- `docs/kaizen/team/opencode-local-config/facilitador-equipo-mcp-rea-railway.md` (evidencia)
- Blackboard, handoffs, tareas y estado del proyecto (documentación viva del equipo)
- Este descriptor (K-7/K-4)

## Impacto en calidad (ratchet)

- Cobertura, advertencias y deuda (TODO/FIXME): sin cambio (no hay código nuevo).
- Sin supresiones S-10, sin `--no-verify`, sin CI desactivada.

## Criterios de salida que avanza

- MCP `rea` activo verificado en runtime (no por cadena de texto). ✔
- MCP `railway` activo y autenticado en runtime. ✔
- 0 credenciales en repo; `opencode.json` sin sección `mcp`. ✔
- `source_ids` verificados y `kaizen-team verify` en verde. ✔
- Handoff acusado; 0 acuses pendientes; tarea 3 `ready` con lease/due. ✔
- No se cerró la tarea 3: el dictamen final sigue en `verificador-evidencias`. ✔

## Hallazgos / escalado

- `kaizen-meta drift` falla con `TypeError` (`kaizen-meta-drift-crash`, outbox S-11). No bloquea la verificación; `kaizen-meta` no está disponible en todas las ramas por deriva de sesión.
- El reinicio movió la sesión a otra rama (`session-branch-drift-restart`, outbox S-11); se solventó trabajando en worktree aislado.
- Bug `now` vs `$now` en `scripts/kaizen-team:72,82` (fail-open, ya en outbox, L-4 → ADR + humano): handoff escrito directamente y acusado con `kaizen-team ack`.
- `railway list-beta-features` responde que las beta features son de cuenta propia, no de workspace token: `railway` opera con token de workspace en el entorno, **no** en el repo. Dato observado, no credencial ni bloqueo.
- `kaizen-security check` reporta `no leaks found` pero escaneó **0 commits** (cobertura limitada); se complementó con `git grep` directo sobre el árbol.

## Cierre de issues

Closes: none — verificación sin issue numerado; no se fabrica un número (K-10). Origen: tarea del proyecto `opencode-local-config`.

## Checklist

- [x] Compila (no aplica: sin código).
- [ ] Pasa tests — `kaizen check` rc=124 en fase de pruebas (4 fases previas ok); no se afirma verde.
- [x] Documentación actualizada (evidencia, blackboard, descriptor).
- [x] Línea base no empeora.
- [x] Sin secretos ni credenciales leídas o versionadas.

## Cuerpo del PR

Verificación runtime de MCP: `rea` activo (`binary_session`) y `railway` activo/autenticado (`whoami`), sin credenciales en el repo (`opencode.json` sin sección `mcp`; 0 coincidencias en 5 patrones). Cierra la brecha H-7 (antes se verificaba por texto). Evidencia con `source_ids` TOOL-001, ISO-001, NIST-001, OWASP-001, AICPA-001; `kaizen-team verify` en verde; handoff `H-1795403633267078428` acusado; tarea 3 `ready` para el dictamen final. Sin push a `main`.
