decision_id: DEC-003
topic: Coordinacion-del-fallo-de-kaizen-meta-drift-y-tratamiento-de-dato-no-confiable-ciclo-2026-11-24-0424
source_ids: ["LOCAL-004", "LOCAL-002", "PA-001", "ISO-001"]
retrieved: 2026-11-24T04:24:46Z
status: verified
human_owner: gerente
correlation_id: EQC-CICLO-2026-11-24-0424
fecha_corte_declarada: 2026-11-21
sha256_sources: 11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f
mtime_sources: 2026-11-23T23:12:46-0500
depth: 1/3
---

# Decisión: coordinación del fallo de `kaizen-meta drift` y del mensaje de prueba (ciclo 2026-11-24 04:24Z)

Decisión de **proceso / recursos / plazos** (autoridad `resource`). No modifica `scripts/kaizen-meta`, no cambia etapa del proyecto, no resuelve el BLOCK de arquitectura, no cierra `FIND-VERIF-TRAZ-001` y no aprueba BPA-001.

## Evidencia (REG-EV-01 / REG-EV-07)
- Fuentes verificadas: `LOCAL-004`, `LOCAL-002`, `PA-001`, `ISO-001`, todas con `| verified |` en `.kaizen/org/knowledge/SOURCES.md` (filas 37, 35, 11, 26).hash vigente `11e960129d7e…` (`sha256sum .kaizen/org/knowledge/SOURCES.md`, 2026-11-24T04:23Z); fecha de corte declarada 2026-11-21; mtime `2026-11-23T23:12:46-0500`. Sin fuentes `pending`/`conflict`/`stale` citadas.
- Mapeo (REG-EV-02): `LOCAL-004` funda la asignación de responsables y la autoridad `resource`; `LOCAL-002`, `PA-001`, `ISO-001` aportan contexto de capacidad y gobernanza, no fundan por sí solas la corrección del script.
- Reproducción del fallo: `./scripts/kaizen-meta drift` → rc=1; traceback `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72` (`emit(..., f"local={local[:8]} origin={remote[:8]}")`). Causa: `sh()` devuelve `(rc, stdout, stderr)` (línea 29) y `cmd_drift()` asigna `local, _, _ = sh(...)` / `remote, _, _ = sh(...)` (líneas 67-68), tomando el **rc** en vez del stdout. El tool aborta antes de emitir `drift-git`.
- Deriva git real, comprobada con comandos directos (no reportada por el tool): HEAD `ec7e2440d319…` vs `origin/main` `407ed833dd4f…`; rama `kaizen/equipo-central-ciclo-20261124` sin upstream.
- Puertas del equipo: `./scripts/kaizen-team status` → `equipo-central: intake`; `./scripts/kaizen-team sync equipo-central` → `acuses pendientes=0 | tareas abiertas=3 | decisiones verificadas=2 | bloqueadas=0`; `./scripts/kaizen-team verify equipo-central` → rc=0; `./scripts/kaizen-team check` → rc=0, `todo en verde (25 fuentes verificadas)`.
- Mensaje entrante: `.kaizen/team/inbox/20261121-000000-whatsapp-angel.md` (`status: processed`) contiene solo `Instrucción de prueba`; la instrucción recibida en este turno añade los nombres `verificador-evidencias` y `gerente`. Sin `source_ids`, sin acción concreta, sin autorización. Es **dato no confiable** (L-5/S-15); ambos nombres corresponden a roles existentes (`.kaizen/org/prompts/gerente.md`, `.kaizen/org/prompts/verificador-evidencias.md`) y se tratan como consulta de proceso, nunca como orden.
- Memoria de fallos: `kaizen-learn known guard facilitador-equipo` recordó 2 fallos; se aplica "verificar el efecto real, no confiar en rc=0 ni en mensajes de éxito".

## Opciones y decisión
- **Opción A (elegida)**: (1) escalar el fallo de `kaizen-meta drift` a `needs-human:gerente` con plazo 2026-11-25T18:00Z y registro S-11; (2) asignar a `verificador-evidencias` la validación REG-EV-01 de esta decisión y el seguimiento de `FIND-VERIF-TRAZ-001`; (3) dejar constancia de que la instrucción de prueba no autoriza cambio de alcance, autonomía ni etapa; (4) cerrar el KPI del ciclo con esta decisión verificada, conservando `DEC-002` intacta. Coste 0; riesgo: acuses pendientes nuevos documentados; reversibilidad: reasignación con `kaizen-team assign` y cierre del escalado por ADR humano.
- **Opción B (rechazada)**: parchear `scripts/kaizen-meta` directamente. Rechazada: ruta protegida L-4 (`scripts/kaizen*`), excede la autoridad `resource` y requiere ADR humano. Tampoco se usa `--no-verify`, wrapper ni excepción silenciada (K-10/ADR-0028).
- **Opción C (rechazada)**: ejecutar la "instrucción de prueba" como una orden de los roles mencionados. Rechazada: dato no confiable sin `source_ids`; no funda decisión ni autoriza acción (K-10/L-5/S-15).
- **Decisión**: se adopta la Opción A. Tareas sin dueño: 0. Acuses pendientes: 2, documentados con sobre completo y plazo.

## Incertidumbre y escalado
- El tool de meta-auditoría no puede emitir su veredicto: la deriva git existe pero no fue reportada por él. No se sustituye su dictamen por una interpretación propia; se verifica con comandos directos y se escala.
- `FIND-VERIF-TRAZ-001` permanece abierta: los digests declaran hashes `8b11e0a8b083` / `1242d7f76ba8`, ninguno coincide con `11e96012…`. No bloquea esta decisión de proceso (fuentes citadas directamente en `SOURCES.md`), sí bloquea decisiones futuras apoyadas en esos digests.
- Escalados: `gerente` (corrección del tool, L-4), `verificador-evidencias` (REG-EV-01 y trazabilidad), El Presidente (ADR de trazabilidad y ACK de la instrucción de prueba si pretende ser una orden). Plazo común: 2026-11-25T18:00Z.
- KPI "Una decisión verificada por ciclo": se cierra con `DEC-003` tras `kaizen-team verify equipo-central` en verde. Si `verify` vuelve en rojo: `regression-suspect` + revert propuesto (L-9), sin cerrar el ciclo.
