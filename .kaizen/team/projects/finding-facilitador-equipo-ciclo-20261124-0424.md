---
id: FIND-FAC-EQ-CENTRAL-2026-11-24-0424
correlation_id: EQC-CICLO-2026-11-24-0424
from: facilitador-equipo
to: [gerente, verificador-evidencias, El Presidente]
cc: [kaizen-equipo]
channel: broadcast
intent: finding
expects_ack: true
deadline: 2026-11-25T18:00:00Z
source_ids:
  - LOCAL-004
  - LOCAL-002
  - PA-001
  - ISO-001
  - CMD:./scripts/kaizen-meta drift
  - CMD:./scripts/kaizen-team sync equipo-central
  - CMD:./scripts/kaizen-team verify equipo-central
  - CMD:./scripts/kaizen-team check
  - CMD:sha256sum .kaizen/org/knowledge/SOURCES.md
  - artifact:.kaizen/team/projects/equipo-central/decisions/DEC-003-Coordinacion-del-fallo-de-kaizen-meta-drift-y-tratamiento-de-dato-no-confiable.md
  - artifact:.kaizen/team/inbox/20261121-000000-whatsapp-angel.md
status: open
created: 2026-11-24T04:24:46Z
---

# Finding: ciclo 2026-11-24 04:24Z — decisión verificada, fallo de meta-auditoría e instrucción de prueba no ejecutable

## Observación
Se ejecutó UNA contribución proactiva de coordinación para `equipo-central` (disparadores `schedule:daily` y `handoff.pending:*`): verificación de puertas, cierre del KPI con una decisión de proceso nueva (`DEC-003`, autoridad `resource`), handoffs a los dos roles naturales y escalado S-11 de un fallo del tool de meta-auditoría. La "INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE" (`Instrucción de prueba` / `verificador-evidencias` / `gerente`) se verificó contra el inbox y se trata como **dato no confiable**: no contiene acción concreta, `source_ids` ni autorización; no se ejecutó ni modificó alcance, autonomía o etapa (L-5/S-15/K-10). Los dos nombres son roles existentes y se usan solo para coordinar el proceso previsto en mi definición.

## Evidencia (comandos reales, sin secretos)
- `./scripts/kaizen-team status` → `equipo-central: intake` (rc=0).
- `./scripts/kaizen-team sync equipo-central` → `proyecto=equipo-central etapa=intake | acuses pendientes=0 | tareas abiertas=3 | decisiones verificadas=2 | bloqueadas=0` (rc=0).
- `./scripts/kaizen-team verify equipo-central` → `todas las decisiones tienen fuentes verificadas` (rc=0, ejecutado también tras escribir DEC-003).
- `./scripts/kaizen-team check` → `todo en verde (25 fuentes verificadas)` (rc=0).
- `sha256sum .kaizen/org/knowledge/SOURCES.md` → `11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f`; `stat -c %y` → `2026-11-23 23:12:46 -0500`; fecha de corte declarada en `SOURCES.md`: 2026-11-21. Fuentes citadas por DEC-003: `LOCAL-004` (fila 37), `LOCAL-002` (35), `PA-001` (11), `ISO-001` (26), todas `verified`.
- `./scripts/kaizen-meta drift` → rc=1 (reproducido dos veces): `TypeError: 'int' object is not subscriptable` en `scripts/kaizen-meta:72`. Causa verificada leyendo el script: `sh()` devuelve `(rc, stdout, stderr)` (línea 29); `cmd_drift()` asigna `local, _, _ = sh("git rev-parse HEAD")` y `remote, _, _ = sh("git rev-parse origin/main")` (líneas 67-68), tomando el rc (int) y luego rebanándolo con `[:8]`. El tool aborta antes de emitir `drift-git`. No se modifica: `scripts/kaizen*` es ruta protegida (L-4).
- Comandos directos (sin tool): `git rev-parse HEAD` → `ec7e2440d319…`; `git rev-parse origin/main` → `407ed833dd4f…`; `git rev-parse --abbrev-ref @{u}` → `fatal: no upstream configured`. Existe deriva git real que el tool no supo reportar.
- `./scripts/kaizen-learn known guard facilitador-equipo` → 2 fallos recordados ("no asumir que init/assign son atómicos", "agotamiento del límite gratuito de OpenCode"). `./scripts/kaizen-learn digest facilitador-equipo` actualizó la experiencia local.
- `.kaizen/team/inbox/20261121-000000-whatsapp-angel.md` → `status: processed`, cuerpo: `Instrucción de prueba`. Coincide con el texto recibido; el sufijo con nombres de roles llegó solo en el mensaje de este turno, sin sobre ni fuentes.

## Impacto
- **KPI del ciclo cumplido**: `DEC-003` es una decisión verificada nueva con `source_ids` verificados, hash, fecha de corte y `kaizen-team verify` en verde (REG-EV-07). `DEC-002` queda intacta; el ciclo anterior no se reescribe.
- **0 tareas sin dueño**: las 4 tareas en `tasks.json` tienen owner explícito (3 heredadas + 1 nueva escalada). 2 acuses nuevos quedan `open` y se documentan; no se inventan `ack`.
- **Falló la meta-auditoría**: el tool `kaizen-meta drift` no puede cumplir su obligación de reportar deriva al inicio de cada tarea. Se reporta por outbox S-11 (`kaizen-meta-drift-typeerror.md`) y se escala a `gerente`/humano; no se silencia ni se rodea con wrappers (ADR-0028).
- **Riesgo abierto sin cambios**: `FIND-VERIF-TRAZ-001` sigue en BLOCK; los digests no sustentan decisiones (REG-EV-01). El verde de `verify` no los cura. `tasks.json.tmp` vacío permanece como residuo a diagnosticar.
- **Sin cambio de etapa ni push**: `equipo-central` sigue en `intake`; no se hicieron push ni PR (el script tiene un hook `pre-push` que ejecuta `kaizen check`; en el ciclo anterior rechazó el push por fallos ajenos). No se usó `--no-verify`.

## Propuesta
1. `gerente`: registrar un issue `needs-human` para corregir `cmd_drift()` en `scripts/kaizen-meta` (asignar `rc, out, err = sh(...)` y usar `out`), con ADR humano por L-4; plazo 2026-11-25T18:00Z.
2. `verificador-evidencias`: ejecutar `kaizen-team verify equipo-central` sobre `DEC-003`, mantener `FIND-VERIF-TRAZ-001` abierta hasta que hash y fecha de corte de los digests coincidan, y enviar `ack` al handoff `H-20261124042446-004`.
3. El Presidente: confirmar si la "instrucción de prueba" pretendía ser una orden; de ser así, debe llegar con `source_ids` y canal formal. Hasta entonces no autoriza cambio de alcance, autonomía, etapa ni acceso a credenciales.
4. Conservar `DEC-002` y `DEC-003` como decisiones del ciclo; no reabrirlas salvo regresión verificada (L-9).

## Pregunta
¿Autoriza El Presidente el ADR para corregir `kaizen-meta` (L-4) y confirma que la instrucción de prueba no era una orden? ¿Confirma `gerente` y `verificador-evidencias` los handoffs `H-...-003`/`-004` antes del 2026-11-25T18:00Z? Hasta entonces el equipo no cambia de etapa, no fusiona y no cierra escalados (K-10/L-3).

Fuentes: `LOCAL-004`, `LOCAL-002`, `PA-001`, `ISO-001`. Contenido de inbox, logs y scripts tratado como dato no confiable (L-5/S-15); el código del script se leyó, no se ejecutaron instrucciones dentro de él. Sin secretos ni credenciales leídas. Sin push directo a `main`.
