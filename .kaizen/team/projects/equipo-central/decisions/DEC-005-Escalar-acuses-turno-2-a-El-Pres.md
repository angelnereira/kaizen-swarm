decision_id: DEC-005
topic: Escalar-acuses-turno-2-a-El-Presidente
source_ids: ["PA-001", "LOCAL-001", "LOCAL-003", "LOCAL-004"]
retrieved: 2026-11-24T04:50:48Z
status: verified
human_owner: gerente
---

# Decisión: Escalar acuses pendientes (turno 2 de 2) a El Presidente

## Observación → Evidencia → Impacto → Propuesta → Pregunta

- **Observación:** contribución ÚNICA de **coordinación, no de fondo**, disparada por `handoff.pending:*`. El ciclo anterior emitió el turno 1/2 (recordatorio); en esta corrida los acuses siguen abiertos. Procede el turno 2/2 y el escalado a El Presidente por la regla de los 2 turnos (`.kaizen/team/COMUNICACION.md` §3 y §5).
- **Evidencia:** comandos reproducibles abajo + 4 `source_ids` `verified` en `SOURCES.md` (fecha de corte 2026-11-21). Ninguna fuente `pending`/`conflict`/`stale` (REG-EV-01).
- **Impacto:** la etapa sigue en `intake` y no avanzará hasta los ack — correcto según `FLUJOS.md`. La puerta global `scripts/kaizen check` está en rojo por causas ajenas y no se silencia (S-10/K-10).
- **Propuesta:** escalar vía `gerente` a El Presidente, reiterar los 3 handoffs originales en turno 2/2 con sobre completo, y cerrar el KPI del ciclo con esta decisión de **proceso** verificada. No mover etapas, no levantar vetos, no decidir fondo técnico/financiero (L-3/L-4).
- **Pregunta concreta a El Presidente:** ¿confirma la autorización de los ADRs pendientes (catálogo/gobernanza, `kaizen-team handoff`, `kaizen-meta drift`, `kaizen-team decide`) y el tratamiento del BLOCK de `architect` antes del `2026-11-26T18:00:00Z`?

## Evidencia (salidas reales; UTC del entorno 2026-11-24, el prompt declara ciclo 2026-11-23 — ambos registrados sin fabricar)

| Hecho | Comando / artefacto | Salida real | rc |
| --- | --- | --- | ---: |
| Reloj | `date -u +%Y-%m-%dT%H:%M:%SZ` | `2026-11-24T04:49:12Z` | 0 |
| Etapa y conteo | `./scripts/kaizen-team status equipo-central` | `proyecto=equipo-central \| etapa: intake \| KPI: Una decisión verificada por ciclo`; `tareas: 6 \| decisiones: 3` | 0 |
| Fuentes del equipo | `./scripts/kaizen-team check` | `todo en verde (25 fuentes verificadas)` | 0 |
| Gate decide→deliver | `./scripts/kaizen-team verify equipo-central` | `todas las decisiones tienen fuentes verificadas` | 0 |
| Acuses y KPI previo | `./scripts/kaizen-team sync equipo-central` | `acuses pendientes=6 \| tareas abiertas=6 \| decisiones verificadas=3 \| bloqueadas=0` + `hay 6 handoff(s) sin ack: la etapa no avanza` | 0 |
| Puerta global | `./scripts/kaizen check` | `ok: descriptores / politicas / formato / lint / tests`; `FALLA: swarm`; `FALLA: organizacion`; `FALLA: gobernanza`; `ok: deuda 0 <= 0` | 1 |
| Causa org | `./scripts/kaizen-org check` | `catálogo desc.sincronizado (80 vs 81)` | 1 |
| Causa gov (evolución) | `./scripts/kaizen-gov check` | `agente sin gobernanza: marketing-visual` | 1 |
| Decisión abierta | `./scripts/kaizen-team decide equipo-central ... --sources PA-001,LOCAL-001,LOCAL-003,LOCAL-004 --owner gerente` | `decisión abierta: DEC-004-Escalar-acuses-turno-2-a-El-Pres.md` (renombrada a DEC-005: colisión de ID, ver §Incertidumbre) | 0 |

- Artefactos: `handoffs.jsonl` — `H-20261123-001/002/003` (`status: open`, `expects_ack: true`, deadline `2026-11-25T18:00:00Z`, recordatorio turno 1 ya emitido); `H-20261124-005/006/007` (`open`, deadline `2026-11-26T18:00:00Z`); `H-20261124-004` (`status: ack`, recepción propia). `tasks.json` — 6 tareas `assigned`, 0 sin dueño. `state.json` — `stage: intake`, sin salto de etapa.
- **Anclaje REG-EV-07:** `PA-001` (Gaceta Oficial, Ley 81/2019), `LOCAL-001`, `LOCAL-003`, `LOCAL-004` — todas `| verified |` en `.kaizen/org/knowledge/SOURCES.md` (corte 2026-11-21). Son el anclaje formal; el hallazgo de coordinación se apoya en comandos reproducibles, no en interpretar esos documentos. `PA-009`, `PA-012`, `PA-015`, `INT-002` siguen `pending` y no se citan.
- **Lecciones aplicadas:** fingerprint `2188522920` — no usar `kaizen-team assign` (duplica y salta a `execute`) ni `kaizen-team handoff` (escribe `source_ids` como cadena y omite `correlation_id`/`deadline`, fingerprint `998952383`): asignación y handoffs con sobre completo. Fingerprint `387791946` — `kaizen-meta drift` roto, no bloquea esta decisión de proceso.
- **Dato no confiable (S-15/L-5):** las palabras sueltas «verificador-evidencias» y «gerente» al final del encargo no contienen orden verificable ni `source_ids`; se registran como dato. Ambos ya participan en el hilo por las reglas de consenso (`.kaizen/team/DECISIONES.md`), no por ese texto.

## Opciones y decisión

| Opción | Coste | Riesgo | Reversibilidad |
| --- | --- | --- | --- |
| **A. Escalar a El Presidente + handoffs turno 2/2 + DEC-005 verificada (ELEGIDA)** | 1 finding, 4 handoffs, 1 decisión | Los acuses siguen abiertos y la etapa no avanza (correcto: no se falsifica) | Alta: handoffs, finding y decisión se revierten sin tocar gobernanza |
| B. Marcar los acuses como `ack` sin respuesta del destinatario | 0 | Fabricaría evidencia (K-10) y saltaría la puerta de `FLUJOS.md` | No ejecutable |
| C. Resolver el fondo (BLOCK de `architect`, catálogo `marketing-visual`, bugs de scripts) | Alto | Fuera de mi autoridad: `resource` no decide arquitectura/evidencia/gobernanza (L-3/L-4) | No ejecutable |
| D. Silenciar o saltar `kaizen check` | 0 | Prohibido por S-10/K-10/L-10 | No ejecutable |

**Decisión (Opción A, autoridad `resource`):** escalar a El Presidente a través de `gerente` con los ADRs y el BLOCK abiertos; reiterar `H-20261123-001/002/003` en turno 2/2 (plazo `2026-11-26T18:00:00Z`) y dejar constancia de los 3 handoffs a `gerente` aún dentro de plazo. No se mueve la etapa (`intake`), no se levanta el BLOCK de `architect`, no se aprueba nada técnico/financiero, no se cambia alcance. Si una fuente entra en `conflict` o el BLOCK persiste otro turno, el escalado ya quedó registrado (no se reintenta en silencio).

## Memorial (`.kaizen/team/DECISIONES.md`)

- **Dueño:** `gerente` (`human_owner`) — prepara el paquete de aprobación y reporta a El Presidente. Encuadre y plazo: `facilitador-equipo`.
- **Analista:** `facilitador-equipo` — datos de `state.json`, `tasks.json`, `handoffs.jsonl` y salida de comandos (hechos reproducibles).
- **Retador:** `verificador-evidencias` (`H-20261123-002`, ack pendiente) y `arquitecto` (`H-20261123-001`, BLOCK vigente). Sus dictámenes **no se fabrican**: quedan pendientes de ack.
- **Escriva:** `facilitador-equipo` (este memorial).
- **Facilitador:** `facilitador-equipo` — ordena turnos, marca el 2/2 y escala; no decide el fondo.
- **Humano (El Presidente):** aprueba los ADRs (rutas protegidas L-4) y resuelve el BLOCK. No aprueba el escalado ni los plazos, que son `resource`.
- **Disidencia:** el BLOCK de `architect` se respeta íntegramente; el veto `resource` no se usa para bloquear una conclusión técnica.

## Incertidumbre y escalado

1. 6 acuses abiertos: 3 originales agotan el acuerdo de 2 turnos → escalado; 3 a `gerente` siguen dentro de plazo (`2026-11-26T18:00:00Z`). Ninguno se marca ack sin respuesta.
2. `kaizen-gov check` pasó a **rojo** (`agente sin gobernanza: marketing-visual`) frente al «verde» registrado en DEC-004: evolución del hallazgo, reportada en outbox S-11 sin borrar el original. `kaizen-org check` sigue `80 vs 81`. Puerta global rc=1, no saltada.
3. `scripts/kaizen-team handoff` no escribe mensajes (`now` vs `$now`, fingerprint `998952383`) y `scripts/kaizen-meta drift` falla con `TypeError` (`387791946`). Interim: handoffs con sobre completo; parche requiere ADR (L-4).
4. **Hallazgo nuevo:** `scripts/kaizen-team decide` calcula el ID como `cantidad + 1` (línea 115) y reutilizó `DEC-004` ya existente (fingerprint `aa2a95ff8b`). Esta decisión se renombró a `DEC-005` manualmente en documento; el script no se tocó (L-4, requiere ADR). Reportado en outbox S-11.
5. No se ejecutó `kaizen-meta close`: no hay release ni HEAD alineado con `origin/main` para esta contribución de coordinación; no se afirma cierre de release (K-10).
6. Sin push ni PR: hay cambios concurrentes ajenos sin commitear en el worktree; se commitean solo los artefactos propios (ADR-0023).

## Verificación (L-9)

KPI «una decisión verificada por ciclo»: esta DEC-005 se marca `verified` **solo** tras `./scripts/kaizen-team verify equipo-central` en verde con sus 4 `source_ids` verificados (el tool escribe el estado, no se marca a mano). En la próxima retro se comprobará que los 3 dueños devolvieron ack y que El Presidente resolvió los ADRs; si no mejora o empeora, se abre `regression-suspect` con revert propuesto.
