# Charter: runtime-rust-eventos

## Objetivo
Evaluar un runtime ligero en Rust, event-driven y con standby/activacion por proyecto, que dispare agentes de forma proactiva en tiempo de ejecucion

## KPI verificable
ADR de viabilidad con 3 fuentes de evento, latencia p95 reproducible, cadencia por proyecto, 0 secretos y 0 duplicados; prototipo de event loop con evidencia; costo estimado y firma humana antes de implementar

## Restricciones
- Solicitud de El Presidente (2026-12-03): analizar la viabilidad de un runtime Rust liviano, event-driven, con standby/activación por proyecto y agentes disparados en tiempo de ejecución; levantar equipo analista y decir qué puede aportar él.
- Este proyecto es de ANÁLISIS: no se implementa ni se modifica el runtime real sin ADR y firma humana (L-3/L-4).
- El bloqueo actual del runtime (`AGENTE_NO_DISPONIBLE opencode`) y de CI (facturación de GitHub) requiere proveedor/cuota y humano: no se salta con reintentos ni `--no-verify`.
- Decisiones con fuentes verificadas: .kaizen/team/EVIDENCIA.md (REG-EV-01).
- Vetos: security, architecture, qa, compliance, scope, resource.
- Proactividad con frenos: .kaizen/team/FLUJOS.md.
- Entrega: ADR propuesto + prototipo de event loop en shadow mode + firma del dueño humano antes de cualquier cutover.
