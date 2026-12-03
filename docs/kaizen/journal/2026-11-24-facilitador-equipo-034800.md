# Diario — facilitador-equipo — 2026-11-24T03:48:00Z

## Tarea
Ciclo `EQC-2026-11-24-C6` de `equipo-central`: coordinar (no resolver) el BLOCK de arquitectura —aislamiento, profundidad constante, buzón no atómico y check no hermético— produciendo evidencia con `source_ids`, handoff con acuse del receptor, decisión verificada y tarea lista.

## Decisión
Decisión de proceso (`resource`, `DEC-004`): mantener el BLOCK abierto, renovar dueño de trazabilidad (`verificador-evidencias`) y plazo `2026-11-26T18:00:00Z`, cerrar `DEC-004` **a mano** —sin `kaizen-team verify`— registrando el `CHANGES_REQUESTED` real del retador (integridad de artefactos, no fuentes ni fondo) conforme a su propuesta, y escalar el fondo a El Presidente. Etapa `plan` sin cambio (no se salta la puerta `plan → squad`).

## Evidencia (comandos y resultados reales)
- `scripts/kaizen-meta drift` → RC 1, `TypeError` en `scripts/kaizen-meta:72` (6ª ocurrencia → `stop-the-line`). Reportado S-11 `kaizen-meta-drift-stop-the-line-ciclo6.md`; no se parchea (L-4/ADR-0028).
- `scripts/kaizen-gov can facilitador-equipo approve` → RC 0, `True`.
- `scripts/kaizen-learn known guard facilitador-equipo "…"` → RC 0, `1 fallo(s) recordado(s)` (la versión canónica del ciclo registró 2 con otra cadena; ambas salidas reales).
- `scripts/kaizen-team status` → RC 0, `equipo-central: plan`.
- `grep -nE '^\| *(LOCAL-001|LOCAL-003|LOCAL-004|PA-001) *\|' SOURCES.md` → RC 0, 4 filas `verified`, corte 2026-11-21.
- `grep -n 'KR_MAX_DEPTH' .kaizen/team/runtime.env` → RC 0, `KR_MAX_DEPTH=3` (una delegación, depth 1).
- `scripts/kaizen-team check` → RC 0, `todo en verde (25 fuentes verificadas)`.
- `scripts/kaizen-team sync equipo-central` → RC 0, `etapa=plan | acuses=0 | tareas=3 | decisiones verificadas=3 | bloqueadas=0`.
- `scripts/kaizen check` → RC 1, `kaizen check: FALLO` por artefactos ajenos preexistentes (descriptor incompleto, `swarm`, `organizacion`). No se silencia (S-10); PR no abierto.
- Acuse y dictamen **reales del receptor**: `ACK-VERIF-2026-11-24-003` y `REV-VERIF-2026-11-24-C6` (`CHANGES_REQUESTED`), escritos por el subagente `verificador-evidencias` (depth 1 < 3); el facilitador no redactó ninguno (K-10, lección `556633705`). El retador declaró apócrifa la copia anterior (escrita por el subagente de la sesión hermana) y la reemplazó: plazo 27th vs 26th, frontmatter no conforme y un `grep` documentado que no reproduce (escape `\|` en tabla Markdown). Se acepta el dictamen, se corrige el cierre y se escala.

## Resultado
KPI cubierto: `DEC-004` verificada con 4 `source_ids`, fecha de corte 2026-11-21 y responsable (REG-EV-07); `handoffs.jsonl` y `state.json` actualizados; 0 tareas sin dueño. Handoff `MSG-FAC-2026-11-24-003` cerrado con acuse real. Escalados vigentes: BLOCK técnico (ADR-0002), `stop-the-line` (6ª ocurrencia), aprobación humana de `DEC-001` (FIND-BPA-001 §8) y `kaizen check` en rojo.

## Aprendizaje
Se detectó una **colisión de sesiones hermanas**: varios `kaizen-runtime work equipo-central` en background generaron dos facilitadores y dos verificadores simultáneos para el mismo C6, con artefactos divergentes (deadline 26th vs 27th) y escrituras en la misma décima de segundo. Es la materialización de los frentes «aislamiento» y «buzón no atómico» del propio veto. Se consolidó en la versión canónica en disco, se alinearon standup y `needs-human`, y se levantó el incidente S-11 `facilitadores-concurrentes-ciclo-c6.md` (fingerprint `facilitador-concurrente-c6-EQC`) con propuesta `needs-human` de lease único por ciclo. Regla para la próxima iteración: **antes de despachar trabajo, verificar que no exista ya una sesión activa para el mismo proyecto/ciclo**; no lanzar otro `kaizen-runtime work` mientras haya hermanos en curso. Lección previa aplicada: `556633705` (acuse del receptor, nunca del facilitador) y `2637121106` (comandos en serie, sin concurrencia).
