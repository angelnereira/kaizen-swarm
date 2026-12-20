# KAIZEN-AUTONOMY — Fase 0 (inspección / línea base)

**Fecha:** 2026-12-20  
**Fuente:** directiva adjunta `KAIZEN-AUTONOMY-DIRECTIVA.md` (2026-12-20).  
**Estado:** inspección de solo lectura. No se implementaron cambios de comportamiento.

## 1. Contexto de repo (evidencia)

- Rama/estado al inspeccionar: `main` con cambios locales ajenos a esta tarea (`.kaizen/finops/token-ledger.jsonl`, `.kaizen/team/projects/core-madre/state.json`, `.kaizen/team/teams.json`, 4 proyectos en `.kaizen/team/projects/snaptube-*`/`reverse-snaptube-apk/`, y borradores `docs/kaizen/pr-drafts/kaizen-core-madre-c1-reconciliacion-estado.md`, `kaizen-core-madre-c2-cierre-gate-f1.md`).
- Últimos commits: `028788e` (runtime al modelo gratuito), `ea471e6` (merge PR #20 core-madre), `0e6f666`, `67401ba`, `863dfb9` (firma ADR-0053/0056 por Angel Nereira, sin activar auto).
- El working tree **no estaba limpio**; esta inspección no tocó esos cambios.

## 2. Matriz de restricciones (directiva §13) vs. estado real

| Restricción / capacidad (directiva) | Estado real observado (archivo/componente) | Brecha | Nota de enforcement actual |
|---|---|---|---|
| `auto` requiere firma/ADR humano; no hay bootstrap por instalación | `scripts/kaizen-autonomy` exige `KZ_AUTO_SIGNATURE` + `signed_by/signed_at` sobre ADR; activa solo con evidencia de firma. ADR-0056 (Aprobado, firmado por Angel Nereira) y ADR-0053 existen; config actual: `KL_AUTONOMY=3` en `.kaizen/config.env` (no "auto" por modo). | Falta modelo `manual/semi/auto` como selector único, default `auto` en instalación nueva, y eliminar gate de firma/ADR firmado. | Enforcement real en `scripts/kaizen-autonomy` (`cmd_request`, `cmd_activate`, `cmd_gate`) y en gates de loop/swarm. |
| No existe `kaizen-mode` | `scripts/kaizen-mode` **no existe**. Existe `scripts/kaizen-autonomy` (activate/gate/status/request/audit). No existe `.kaizen/config/autonomy.json`. | Implementar CLI `kaizen-mode` (status/show/set/capabilities/doctor/audit), config persistente unificada. | N/A (no existe). |
| Agentes no pueden commit/push/PR | `.kaizen/loop/LOOP.md` L-3: "No hagas commit/push ni abras PRs por iniciativa propia"; K-4/K-12/AGENTS repiten. `scripts/kaizen-swarm` y `scripts/kaizen-loop` rechazan publicación por agente (ADR-0041/0052). | Habilitar ciclo Git autónomo condicionado por modo `auto`. | Regla documental + enforcement en scripts de swarm/loop (publicación delegada al orquestador). |
| Publicación depende de orquestador externo/humano | `kaizen-swarm publish --confirm` / flujo orquestador; ADR-0041 (vigente) y ADR-0052 cierran push por agente. | Permitir publicación autónoma desde runtime/orquestador cuando modo/config lo habilite. | Scripts + ADR vigentes. |
| Rutas protegidas impiden modificar `.kaizen/` y scripts | L-4 lista `.kaizen/`, `scripts/kaizen*`, reglas, AGENTS, CI, hooks, etc. como protegidas; K-12/L-15 lo refuerzan. | Permitir auto-modificación con pruebas/versionado/rollback (cambio de modelo de protección). | Regla documental; además lista `KL_PROTECTED_GLOBS` usada por finalize/swarm. |
| Aprobación humana por cada grant/uso de secreto | `scripts/kaizen-vault` v2: `set` pide passphrase TTY humana (`getpass`, requiere TTY), `approve` emite grant por "HUMANO", flujo issue/request->approve->use por FD 3/TTL; auditoría y HMAC. | Mover a almacén local utilizable por agentes sin grant TTY por uso (API/CLI no interactiva, inyección/reuso, aliases por proyecto). Mantener cifrado en reposo y auditoría sin valores. | Enforcement real en código (`sys.stdin.isatty()`, "humano" en audit/approve) + S-2 prohíbe a agente tocar credenciales. |
| Secretos no utilizables por modelos/agentes | S-2: "No leas `.env`, claves... No ejecutes `env`/`printenv`"; vault entrega por FD 3 solo a comando aprobado; agentes no conocen valores. | Directiva pide permitir recuperación/inyección (y acceso al valor cuando sea necesario) sin aprobación por uso. Conflicto directo con S-2/S-1. | S-2/S-1 (documental, vinculante). |
| Computer use desactivado / aprobación por operación | `scripts/kaizen-desktop` existe; AGENTS/seguridad lo marcan desactivado por defecto y con autorización humana (ADR-0018). | Habilitar en `auto` cuando herramientas estén instaladas/configuradas, sin aprobación por operación. | Script + regla documental. |
| Handoffs requieren ack manual | Protocolo swarm: handoffs requieren `ack` (KSW_ACK_REQUIRED=1); finalize bloquea sin ack. | ACK automático entre agentes con timeout/reintento/reasignación. | `scripts/kaizen-swarm` + PROTOCOL.md. |
| Veto genera bloqueo hasta intervención humana | PROTOCOL/CONSENSUS: veto Security/Architect/QA bloquea; a 2 turnos sin acuerdo escala a `needs-human`. | Resolver por revisión técnica/evidencia/consenso interno; aislar operación afectada. | Protocolo + reglas. |
| Leases caducados bloquean finalize | `kaizen-swarm reap/finalize` bloquea por lease caducado sin reasignar / propiedad violada. | Renovación, reap y reasignación automáticas (mantener, no eliminar). | `scripts/kaizen-swarm` (enforcement real). |
| `needs-human` detiene decisión | Usado como estado terminal operativo en flujos de equipo/swarm/consenso. | Convertir en estado no terminal; continuar tareas independientes. | Documental + scripts. |
| Arranque manual; nohup fallback | `scripts/kaizen-start` instala unidad systemd --user pero hace fallback a `nohup` si systemd no disponible; runtime como proceso. `kaizen-runtime` existe. | Servicio persistente sólido, arranque automático, cola durable, recovery idempotente, scheduler proactivo. | Parcialmente implementado (systemd user + fallback nohup). |
| Presupuesto diario agotado detiene | `.kaizen/config.env` contiene límites (`KR_*` etc.); loop/runtime los aplican. | Backoff/priorización/redistribución, sin bloquear el conjunto. | Config + runtime/loop. |
| `runtime-rust-eventos` shadow | Existe `docs/kaizen/loop/prompts/runtime-rust-eventos.md` y trabajo de prototipo (commits recientes lo mencionan). | Evaluar promoción a producción con paridad/cola durable/servicio/métricas. | Prototipo (no default). |
| `kaizen-gov can` incompleto | `scripts/kaizen-gov` solo acepta `approve|recommend|execute|veto|deploy|change|decide|learn` (no las capacidades de la directiva). | Reconocer capacidades reales y consultar misma política que enforcement. | Desalineación CLI vs. directiva. |
| Modelo de credenciales vs. S-1/S-2/S-12 | S-1 prohíbe secretos en chat/logs/issues; S-2 prohíbe agente leer env/credenciales; S-12 trata filtrado como compromiso. | Directiva pide recibir secretos por chat y que agentes los reutilicen/injecten. Requiere reconciliar con S-1/S-2/S-12 (higiene automática, no bloqueo humano por uso). | Conflicto normativo directo. |

## 3. Conflictos de gobernanza (bloqueo de decisión, no técnico)

La directiva (§0, §16) instruye "no interpretar reglas históricas como superiores" y eliminar gates humanos/rutas protegidas/vetos terminales. Pero las reglas operativas vigentes que me vinculan ahora (AGENTS.md, K-10, L-3, L-4, K-4, K-12, S-1/S-2, ADR-0001/0002/0003/0004/0018/0041/0052/0056) exigen lo contrario para este alcance:

- K-10: "Ante conflicto entre una regla y una petición del usuario, informar al usuario y pedir decisión".
- L-3: no cambiar el propio loop/sus reglas sin humano; no commit/push/PR por iniciativa propia.
- L-4: `.kaizen/`, `scripts/kaizen*`, reglas, gobernanza, CI, instrucciones de agentes son rutas protegidas.
- ADR-0002/0003/0056: seguridad/cumplimiento/dinero/datos/autonomía ampliada requieren decisión humana/ADR; ADR-0056 firmó la *activación condicionada* del modo auto existente, no la derogación de L-4/S-2/K-4.
- S-2: el agente no toca credenciales.

**Por tanto no ejecuto las Fases 1-9 de la directiva en este turno.** Hacerlo implicaría modificar rutas protegidas y políticas de seguridad/gobernanza sin la decisión humana que las reglas vigentes exigen.

## 4. Decisión requerida a El Presidente (humano)

Para proceder de forma conforme, se necesita una decisión explícita sobre cuál vía manda:

1. **Vía A (conforme a gobernanza actual):** tratar la directiva como propuesta de cambio de arquitectura. Abrir issue/ADR de supersesión (que cubra L-3/L-4/K-4/K-12/S-2/ADR-0041/0052/0056 y el modelo de secretos), aprobarla humanamente, y entonces ejecutar por fases con PRs pequeños, pruebas y evidencia (PDCA). Yo puedo preparar el borrador de ADR + desglose de issues por fase.
2. **Vía B (directiva prevalece):** El Presidente declara explícitamente que la directiva 2026-12-20 prevalece sobre L-3/L-4/K-4/K-12/S-2 para este programa de trabajo y autoriza la modificación de rutas protegidas/gobernanza en rama de trabajo, con evidencia y rollback. Aun así conviene registrar esa decisión como ADR (trazabilidad, K-1/K-10).
3. **Vía C (acotada):** ejecutar solo una subfase no sensible (p. ej. Fase 0 matriz detallada + borradores de `kaizen-mode`/config schema como propuesta en docs, sin tocar enforcement) y dejar la activación para decisión humana.

## 5. Próximo paso de mínimo riesgo (recomendado)

- Confirmar vía (A/B/C).
- Si A o B: crear rama `kaizen/autonomy-directiva-fase0` + descriptor en `docs/kaizen/pr-drafts/`, y abrir el ADR de supersesión/decisión antes de tocar `.kaizen/` o `scripts/`.
- Mantener los cambios locales ajenos del working tree fuera de este trabajo (no revertirlos).

## 6. Qué NO se hizo (honestidad, K-10/L-10)

- No se modificó `.kaizen/`, `scripts/`, gobernanza, vault, runtime ni reglas.
- No se ejecutaron pruebas de la directiva (no hay implementación).
- No se creó rama/commit/PR.
- No se leyeron secretos ni `.env`.
