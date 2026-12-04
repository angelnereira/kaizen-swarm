# Charter: consolidar-ramas-main

## Objetivo
Integrar en main todos los cambios unicos de ramas locales y remotas con gates, evidencia y aprobacion humana en rutas protegidas

## KPI verificable
0 ramas con commits unicos sin PR/descriptor o decision needs-human; kaizen check y kaizen-security check en verde; cada fusion a main con source_ids verificados y firma humana en rutas protegidas; 0 stashes/worktrees con trabajo sin clasificar

## Restricciones
- Solicitud de El Presidente (2026-12-01): integrar en `main` todos los cambios de todas las ramas locales y remotas.
- Prohibido: push directo a `main` y fusión sin gates (ADR-0023, L-3, K-4, K-12).
- Prohibido sin firma humana: rutas protegidas (L-4), seguridad/autenticación, pagos, datos personales, loop y sus reglas.
- Decisiones con fuentes verificadas: .kaizen/team/EVIDENCIA.md (REG-EV-01).
- Vetos: security, architecture, qa, compliance, scope, resource.
- Proactividad con frenos: .kaizen/team/FLUJOS.md.
- Estado: el equipo prepara, verifica y propone; la fusión final a `main` queda para El Presidente.
