# 2026-11-24 — facilitador-equipo — ciclo EQC-2026-11-24-C7

## Tarea
Coordinar (no resolver) el BLOCK de arquitectura —aislamiento, profundidad constante, buzón no atómico y check no hermético— para el equipo `equipo-central`: evidencia con `source_ids`, handoff con acuse y tarea lista, con KPI «una decisión verificada por ciclo».

## Decisión
Mantener el veto abierto y la etapa `plan`; recibir y acusar el sobre del veto como receptor legítimo; abrir `DEC-005` como propuesta de proceso (`resource`) y dejarla lista para el retador; no delegar porque `KAZEN_AGENT_DEPTH=3` alcanza `KR_MAX_DEPTH=3`. No fabricar acuses ajenos (K-10). No re-ejecutar `kaizen-meta drift` (stop-the-line, ADR-0028).

## Evidencia (comandos y resultados reales)
- `kaizen-learn known guard facilitador-equipo "…"` → `1 fallo(s) recordado(s)`, RC 0.
- `kaizen-team status equipo-central` → `plan`, 3 tareas, 4 decisiones, RC 0.
- `kaizen-team check` → 25 fuentes verificadas, RC 0.
- `kaizen-team sync equipo-central` → 4 decisiones verificadas, 0 acuses, 0 bloqueadas, RC 0.
- `kaizen-gov can facilitador-equipo approve` → `True`, RC 0.
- `grep KR_MAX_DEPTH` → `3`, RC 0; `grep` anclado de `SOURCES.md` → 4 filas `verified`, RC 0.
- `kaizen check` → `FALLO` por artefactos ajenos, **RC 1** (reportado, no silenciado).
- `git rev-parse --short HEAD` → `03b00bd` → `d974623`: sesión concurrente detectada.

## Resultado
Standup C7, handoff `MSG-ARQ-2026-11-24-001` con acuse del receptor, `DEC-005` propuesta, tarea con dueño y plazo, 3 S-11 nuevos y escalado `needs-human` actualizado. KPI cubierto por `DEC-001`…`DEC-004`. PR no abierto (`kaizen check` RC 1). Sin push a `main`.

## Aprendizaje
Cuando el tope de recursión se alcanza, la coordinación no se detiene: se consolida y reporta. Un acuse es legítimo solo si lo escribe quien recibe; suplantar al receptor contamina la evidencia (K-10, lección `556633705`). Verificar HEAD antes y después de cada ciclo evita atribuir artefactos de sesiones concurrentes como propios.
