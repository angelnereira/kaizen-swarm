# Experiencia acumulada: facilitador-equipo

Generado: 2026-11-24T04:24:31Z | Lecciones: 5

## Lecciones con mayor recurrencia
- BLOCK arquitectura: 3 tareas sin dueno y proyecto sin state.json (x1, blocker): Si el orquestador pre-crea projects/<slug>/ con tasks.json, kaizen-team init no inicializa: respaldar tasks.json, rmdir, init, restaurar. Asignar con lease/due y escribir handoffs en datos porque assign/handoff usan now (jq) y pierden acuses; centralizar acuses para evitar carrera.
- Cerrar KPI con decision de proceso y escalado adjunto (x1, decision): Una decision resource puede cerrarse con verify en verde y fuentes verificadas directamente; adjuntar el escalado needs-human sin bloquearla ni resolver fondo tecnico.
- Equipo-central: decisión verificada del ciclo (BPA-001) (x1, decision): Equipo-central: la detección de fricción está limitada a .kaizen/team/projects/* (sin proyectos → sin handoffs, tareas ni decisiones activas); la decisión del ciclo se registra en el standup con source_ids verificados (kaizen-team check verde: 23 fuentes verificadas, 2026-11-22).
- Orquestador reporta exito sin escribir (x1, blocker): Verificar siempre el efecto de standup/handoff/assign con ls o jq; rc=0 y klog no prueban que el archivo existe (scripts/kaizen-team sin -e, now sin dollar).
- Verificación KPI local con CLI de equipo fail-open (x1, blocker): Los comandos de configuración (find/jq) completan y dan verde, pero la CLI kaizen-team handoff/assign reporta éxito sin escribir (now vs $now) y kaizen check no completa (rc=124). Para no fabricar evidencia: verificar con comandos de solo lectura, escribir el handoff directamente con sobre completo, acusar con kaizen-team ack y reportar el rc real del check.

## Cómo usarla
Antes de proponer, revisa estas lecciones. Si aplican, cita el fingerprint y evita repetir el error.
