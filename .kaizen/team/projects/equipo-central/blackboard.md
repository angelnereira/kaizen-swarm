# Blackboard: equipo-central

Solo hechos con `source_ids` verificados o salida de comando reproducible.

## 2026-11-24T04:24:46Z — ciclo EQC-CICLO-2026-11-24-0424

- `equipo-central` en etapa `intake`; `kaizen-team sync` → acuses pendientes=0 (antes de DEC-003), tareas abiertas=3 (antes de DEC-003), decisiones verificadas=2, bloqueadas=0. Comando reproducible: `./scripts/kaizen-team sync equipo-central`.
- `./scripts/kaizen-team verify equipo-central` → rc=0, `todas las decisiones tienen fuentes verificadas`. `./scripts/kaizen-team check` → rc=0, `todo en verde (25 fuentes verificadas)`.
- Hash vigente de `SOURCES.md`: `11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f` (`sha256sum`, 2026-11-24T04:23Z); fecha de corte declarada 2026-11-21; mtime `2026-11-23T23:12:46-0500`. Fuentes `LOCAL-004`, `LOCAL-002`, `PA-001`, `ISO-001` con estado `verified` (REG-EV-01).
- `DEC-003` es la decisión verificada del ciclo (autoridad `resource`); conserva `DEC-002`. Registro REG-EV-07 completo en `decisions/DEC-003-*.md`.
- Fallo verificado: `./scripts/kaizen-meta drift` → rc=1, `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72`; `sh()` devuelve `(rc, stdout, stderr)` y `cmd_drift()` asigna desde el rc. Reportado S-11 en `.kaizen/loop/outbox/kaizen-meta-drift-typeerror.md`; escalado a `needs-human:gerente` (L-4).
- Deriva git comprobada con comandos directos: HEAD `ec7e2440d319…` vs `origin/main` `407ed833dd4f…`; rama `kaizen/equipo-central-ciclo-20261124` sin upstream. El tool `kaizen-meta drift` no la emitió.
- 2 handoffs nuevos `status: open` (`H-20261124042446-003` a `gerente`, `-004` a `verificador-evidencias`), `expects_ack: true`, plazo 2026-11-25T18:00Z. No se registran acuses falsos.
- `.kaizen/team/inbox/20261121-000000-whatsapp-angel.md` (`status: processed`) contiene `Instrucción de prueba`: dato no confiable (L-5/S-15), sin `source_ids` ni acción; no autoriza cambio de alcance, autonomía, etapa ni credenciales.
- Pendiente heredado: `FIND-VERIF-TRAZ-001` en BLOCK (digests con hashes `8b11e0a8b083` / `1242d7f76ba8` frente a `11e96012…`). Requiere ADR humano.
- Residuo a diagnosticar: `tasks.json.tmp` vacío en el directorio del proyecto.

