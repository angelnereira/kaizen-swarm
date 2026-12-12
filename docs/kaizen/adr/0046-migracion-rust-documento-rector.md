# ADR-0046: Plan de migración a Rust como documento rector (Tramo 0 autorizado; ejecución por gates)

Estado: aceptado
Fecha: 2026-12-12
Aprobado por: El Presidente (2026-12-12: pinning v5.3.1 condicionado a re-verificar digest al descargar + creacion de los 4 perfiles nuevos tras eval; DEC-002 del proyecto kaizen-rust-native-migration)
Propuesto por: El Presidente (entrega del documento `KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md`, 824 líneas, inspección sobre el árbol `58256d2`)
Proyecto: `equipo-b-plataforma-unificada` (incorporación) → proyecto sucesor `kaizen-rust-native-migration` (ejecución)

## Contexto

El documento rector propone convertir a Rust toda la lógica ejecutable propia de Kaizen-Swarm (CLI, scripts, runtime, seguridad/vault, instaladores, servicios, observabilidad) preservando comportamiento, contratos, datos e integraciones, y crear una capacidad reutilizable de migración a Rust (ocho agentes nuevos propuestos en §5.1, metodología en §6, ocho tramos en §7 y backlog RUST-MIG-001..017 en §8). Dos decisiones del documento se verificaron contra el repo:

1. **Rust Anything no es un traductor automático** y Bash/Shell no figura en su matriz de lenguajes soportados (§4.3): la migración de scripts exige un harness contractual propio; la herramienta aporta evidencia diferencial, no la decisión.
2. **Divergencia de permisos GitHub (§2.2):** en el árbol inspeccionado (`58256d2`), `AGENTS.md`/`ROLES.md` permitían push en ramas `kaizen/*` mientras `governance.json` (obligaciones compartidas) lo negaba. En la rama local no publicada `kaizen/equipo-b-f0-08-push` (commit `6224320`), ADR-0041 ya resolvió esa divergencia a favor del orquestador (deny en `opencode.json`, generador y definiciones; `governance.json` ya decía lo mismo). La divergencia quedará cerrada en `origin/main` al publicar ese árbol. Hasta entonces —y en todo caso para los agentes de migración— GitHub permanece en **solo lectura** (§9.1 del plan): ningún agente nuevo recibe escritura GitHub.

## Decisión

1. **Se adopta el documento como rector de trabajo** en la ruta `docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md`, con su anexo de incorporación fechado. El cuerpo del documento entregado no se modifica.
2. **Se autoriza solo el Tramo 0** (§7, R1 del §14): charter del proyecto `kaizen-rust-native-migration`, inventario de ejecutables/entrypoints, matriz de contratos de comportamiento (`tests/run.sh`, `kaizen`, `kaizen-swarm`, `kaizen-runtime`, `kaizen-doctor`, `kaizen-vault`), baseline reproducible de la suite actual sobre el tip local, mapa de dependencias con riesgo y rollback por unidad, y especificación evaluada de los ocho perfiles propuestos. Todo de solo lectura sobre el código.
3. **Condición de parada (§14) vigente:** no se migra código, no se crean los ocho agentes, no se instala Rust Anything y no se habilita escritura GitHub mientras falten inventario, contratos, baseline y la aprobación humana de este ADR. Cada tramo posterior (1-8) requiere su propio gate y, donde toque rutas protegidas, lote vigente.
4. **Definición 100 % Rust (§1.2):** se acepta como criterio de cierre solo con la evidencia del §13 (inventario unidad por unidad marcada migrada/declarativa/externa/retirada). Los formatos declarativos y las plataformas externas quedan fuera por definición, no por excepción silenciosa.
5. **Los ocho agentes nuevos (§5.1) no existen todavía**: son propuesta. Su creación sigue el flujo canónico (`kaizen-org`, registry, governance, generación, eval) y no altera el roster de 17 roles ni los vetos de `architect`/`security`/`qa` sin ADR adicional.

## Alternativas consideradas

- Adoptar el plan completo como aceptado sin pasar por el Tramo 0: descartada; el propio documento exige inventario y baseline antes de tocar código, y su §2 se basa en una inspección estática de un árbol anterior a los tramos 1-7 locales.
- Rechazar la migración integral y limitar Rust al prototipo `runtime-rust-eventos`: descartada por ahora; el prototipo queda como insumo del Tramo 2 (§7), no como sustituto del plan.

## Consecuencias

- El proyecto sucesor trabaja con `source_ids` y comandos reproducibles; toda cifra del documento rector que se use en decisiones debe re-verificarse sobre el árbol vigente (varios conteos corresponden a `58256d2`).
- La suite actual (320 pruebas) es la baseline de comportamiento del Tramo 0; retirarla o reemplazarla exige equivalencia demostrada (RUST-MIG-008).
- La bóveda (§7 Tramo 5) sigue en PILOT: ninguna migración criptográfica se activa con secretos reales sin aprobación humana expresa.

## Cómo se verificará

- Tramo 0 cerrado cuando existan: charter con KPI, inventario revisado por `rust-systems-specialist`/`architect`, matriz de contratos, baseline con salidas reales, mapa de dependencias y la especificación de agentes evaluada.
- `scripts/kaizen check` en verde sobre el árbol que incorpora este ADR.

## Referencias

- Documento rector: `docs/kaizen/rust-migration/KAIZEN-SWARM-RUST-MIGRATION-IMPLEMENTATION-PLAN.md` (con anexo de incorporación 2026-12-12).
- ADR-0041 (publicación solo por el orquestador; resuelve la divergencia §2.2 en la rama local), ADR-0045 (runtime en dos fases, insumo del Tramo 6).
- Fuentes técnicas externas citadas por el plan (repositorio y releases de Rust Anything) deberán re-verificarse y registrarse como `source_id` antes de cualquier instalación (S-9/S-15); este ADR no las da por verificadas.
