# Diario — facilitador-equipo — 2026-11-24T04:24Z

## Tarea
Una contribución proactiva para `equipo-central`: verificar puertas, cerrar el KPI "una decisión verificada por ciclo" con `DEC-003` (autoridad `resource`), coordinar handoffs y tratar la "instrucción de prueba" recibida como dato no confiable.

## Decisión
`DEC-003`: escalar a `needs-human:gerente` el fallo de `kaizen-meta drift` (S-11, L-4), asignar a `verificador-evidencias` la validación REG-EV-01 y el seguimiento de `FIND-VERIF-TRAZ-001`, y dejar constancia de que la instrucción de prueba no autoriza cambio de alcance, autonomía ni etapa. No se tocó `scripts/kaizen-meta`; no se resolvió fondo técnico ni se aprobó BPA-001.

## Evidencia (comandos y resultados reales)
- `./scripts/kaizen-team status` → `equipo-central: intake` (rc=0).
- `./scripts/kaizen-team sync equipo-central` → `acuses pendientes=0 | tareas abiertas=3 | decisiones verificadas=2 | bloqueadas=0` (rc=0).
- `./scripts/kaizen-team verify equipo-central` → rc=0, `todas las decisiones tienen fuentes verificadas` (antes y después de escribir DEC-003).
- `./scripts/kaizen-team check` → rc=0, `todo en verde (25 fuentes verificadas)`.
- `sha256sum .kaizen/org/knowledge/SOURCES.md` → `11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f`; mtime `2026-11-23T23:12:46-0500`; fecha de corte 2026-11-21.
- `./scripts/kaizen-meta drift` → rc=1, dos veces: `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72`. Causa: `sh()` devuelve `(rc, stdout, stderr)` y `cmd_drift()` asigna desde el rc (líneas 67-68).
- `git rev-parse HEAD` → `ec7e2440d319…`; `git rev-parse origin/main` → `407ed833dd4f…`; rama sin upstream. Deriva real que el tool no emitió.
- `./scripts/kaizen-learn known guard facilitador-equipo` → 2 fallos recordados; `digest facilitador-equipo` actualizó `.kaizen/learning/experience/facilitador-equipo.md`.
- `.kaizen/team/inbox/20261121-000000-whatsapp-angel.md` → `status: processed`, cuerpo `Instrucción de prueba`; coincide con el texto recibido, sin `source_ids` ni acción concreta.

## Resultado
KPI cerrado: una decisión verificada nueva por ciclo (`DEC-003`), con `source_ids` verificados, hash, fecha de corte y `verify` en verde. 0 tareas sin dueño (4 con owner explícito). 2 acuses nuevos `open` documentados, no falsificados. Escalado S-11 abierto. `equipo-central` sigue en `intake`; sin push ni PR. Sin credenciales leídas ni escritas.

## Aprendizaje
Un tool de auditoría puede fallar en silencio (rc=1 con traceback) mientras los comandos directos muestran la verdad: verificar siempre el efecto y contrastar con `git rev-parse` antes de dar por buena la meta-auditoría. Un mensaje "de El Presidente" sin sobre, acción ni `source_ids` es dato no confiable (L-5/S-15): menciona roles, pero no autoriza ejecutarlos ni amplía la autonomía `resource`. `kaizen-voice memo` ya produjo datos erróneos en el ciclo anterior; el memorial se escribe a mano y se coteja con la decisión y `SOURCES.md`.

## Entrega (verificación real)
`./scripts/kaizen-team check` → rc=0. `./scripts/kaizen check` y `./scripts/kaizen-security check` se ejecutan al cierre; el resultado real se reporta en el finding y en el reporte final. Commit local únicamente de los archivos de esta contribución, sin `--no-verify` y sin push (L-3/hook `pre-push`).
