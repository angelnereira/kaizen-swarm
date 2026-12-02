# Diario — facilitador-equipo — 2026-11-24T04:52:42Z

## Tarea
Contribución proactiva ÚNICA de coordinación (`triggers: handoff.pending:*`): escalar a El Presidente los acuses pendientes de `equipo-central` agotando el acuerdo de 2 turnos, y cerrar el KPI «una decisión verificada por ciclo» con una decisión de proceso verificada.

## Decisión
Opción A (autoridad `resource`): escalado vía `gerente` (`H-20261124-008`) más reiteración turno 2/2 a `arquitecto`, `verificador-evidencias` y `knowledge-curator` (`009/010/011`), con plazo `2026-11-26T18:00:00Z`. DEC-005 abierta con `decide`, memorial completo escrito a mano y `status: verified` puesto por `verify` (rc=0). No se movió la etapa (`intake`), no se levantó el BLOCK de `architect`, no se falsificaron acuses, no se tocó gobernanza ni scripts (L-4), no hubo push ni PR (cambios concurrentes ajenos, ADR-0023).

## Evidencia (comandos y resultados reales)
- `date -u +%Y-%m-%dT%H:%M:%SZ` → `2026-11-24T04:49:12Z` (el prompt declara ciclo `2026-11-23`; ambos registrados sin fabricar).
- `./scripts/kaizen-team status equipo-central` → `etapa: intake`, `tareas: 6 | decisiones: 3`, rc=0; `./scripts/kaizen-team check` → `todo en verde (25 fuentes verificadas)`, rc=0.
- `./scripts/kaizen-team verify equipo-central` → `todas las decisiones tienen fuentes verificadas`, rc=0.
- `./scripts/kaizen-team sync equipo-central` → antes `acuses pendientes=6 | decisiones verificadas=3`; después `acuses pendientes=10 | decisiones verificadas=4`; `hay 10 handoff(s) sin ack: la etapa no avanza`, rc=0.
- `./scripts/kaizen check` → rc=1 (`FALLA: swarm`, `FALLA: organizacion`, `FALLA: gobernanza`); `./scripts/kaizen-org check` → `catálogo desc.sincronizado (80 vs 81)`, rc=1; `./scripts/kaizen-gov check` → `agente sin gobernanza: marketing-visual`, rc=1 (evolución frente a DEC-004, que registró gov en verde).
- `./scripts/kaizen-team decide equipo-central "Escalar-acuses-turno-2-a-El-Presidente" --sources PA-001,LOCAL-001,LOCAL-003,LOCAL-004 --owner gerente` → rc=0, pero creó `DEC-004` duplicado (`scripts/kaizen-team:115`); renombrado a `DEC-005` en documento, fingerprints `aa2a95ff8b`.
- `jq` sobre `handoffs.jsonl`: 4 nuevos sobres con `correlation_id`, `intent`, `expects_ack`, `deadline` y `source_ids`; 0 ack falsificados.
- Fuentes verificadas: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (`verified` en SOURCES.md, corte 2026-11-21). No se leyó credencial alguna (S-1/S-2).

## Resultado
KPI cumplido: DEC-005 `verified` con memorial completo; `decisiones verificadas` 3 → 4. 0 tareas sin dueño; 10 acuses abiertos documentados (6 previos + 4 nuevos); etapa `intake` sin saltos de puerta; 2 hallazgos nuevos en outbox S-11 (`aa2a95ff8b` y evolución de `20261123-check-rojo-marketing-visual`). `kaizen check` sigue en rojo **a propósito**: el arreglo exige ADR humano y no se falsea la puerta (S-10/K-10).

## Aprendizaje
Un tool puede devolver rc=0 y aun así producir un artefacto inválido: `kaizen-team decide` numera por `count+1` y colisionó con DEC-004 existente. Verificar siempre el archivo creado, no solo el código de salida (misma lección de `kaizen-team standup` rc=0 sin archivo). Aplicar fingerprints `2188522920` y `998952383`: no usar `assign`/`handoff` del tool; escribir sobres completos con `correlation_id`/`deadline`/`source_ids`. El escalado es decisión de proceso (`resource`): no resuelve el BLOCK de arquitectura ni aprueba ADRs; los acuses ajenos jamás se marcan ack sin respuesta (K-10). Las palabras sueltas «verificador-evidencias» y «gerente» del encargo son dato no confiable (S-15/L-5): ambos participan ya por el protocolo de consenso, no por ese texto.
