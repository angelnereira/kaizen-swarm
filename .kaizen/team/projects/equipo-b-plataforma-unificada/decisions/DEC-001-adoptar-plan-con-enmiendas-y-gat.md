decision_id: DEC-001
topic: adoptar-plan-con-enmiendas-y-gate-humano
source_ids: ["PA-001", "PA-013", "ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-06T01:14:45Z
status: verified
human_owner: El Presidente
---

# Decisión: adoptar-plan-con-enmiendas-y-gate-humano

## Evidencia
- Fuentes verificadas: 5 (`PA-001` Ley 81/2019, `PA-013` Codigo de Trabajo, `ISO-001` ISO/IEC 27001:2022, `NIST-001` NIST CSF 2.0, `OWASP-001` OWASP ASVS 4.0; fecha de corte 2026-11-21).
- Fuentes rechazadas: ninguna de las citadas. `PA-009`, `PA-012`, `PA-015` e `INT-002` estan `pending` y no pueden fundar esta decision (REG-EV-01).
- Evidencia tecnica: 12 informes en `research/`, 17 hechos verificados por comando propio en `blackboard.md`, 39 entradas S-11 en `.kaizen/loop/outbox/equipo-b-*.md`, capturas en `evidence/`. `bash tests/run.sh` da 293/293 y `./scripts/kaizen check` esta en verde.
- No hay `source_id` verificado para la arquitectura de esta plataforma: las recomendaciones tecnicas descansan en comandos reproducibles, no en fuentes normativas.

## Opciones y decision
- **Opcion A, recomendada, PROPUESTA pendiente de firma:** adoptar el plan como direccion, con cinco enmiendas y ejecucion por fases con gates G0..G8. Enmiendas: (1) nuevos ADR numerados 0041..0047, (2) `KZ_SRC_GLOBS` ampliado en un solo lote autorizado, (3) envolver el prototipo `runtime-rust-eventos` en vez de duplicarlo, (4) conservar ADR-0023 y excluir `main`/merge/rebase en la capa de permisos, (5) reconciliar los dos catalogos de fuentes con un ID canonico por norma antes de F4-08.
- **Opcion B, rechazada:** adoptar el plan literal. No es ejecutable: tres de sus afirmaciones "VERIFICADO" son falsas en este checkout, `crates/` quedaria fuera del ratchet, los numeros de ADR propuestos estan ocupados y la capa de permisos mantiene un hallazgo CRITICAL con veto de seguridad.
- **Opcion C, diferida:** crear un repositorio nuevo. Solo si se elige licencia cerrada, si el lote de rutas protegidas crece mas de un PR o si el CI de la plataforma domina al framework. La salida futura por rutas requiere `git filter-repo`, hoy no instalado; alternativa `git subtree split`.
- **Retadores:** `security` emitio `BLOCK` sobre F2-03, F2-06, F6-03 y F6-05; `qa` emitio `CHANGES_REQUESTED` con tres condiciones de BLOCK; `architect`, `cumplimiento-panama` y `ai-rag-engineer` emitieron `CHANGES_REQUESTED`. Ningun retador fue levantado por un agente.
- **Escriva:** la funcion la ejercio `kaizen-equipo` porque `verificador-evidencias` no pudo emitir dictamen por cuota; su informe es por sustitucion y requiere revision independiente.
- **Estado real:** PROPUESTA. El `status: verified` que escribe `kaizen-team verify` certifica solo que estos `source_ids` existen y estan verificados en `SOURCES.md` (REG-EV-07), **no** que El Presidente haya aprobado. La autoridad A en seguridad, cumplimiento, datos, dinero y rutas protegidas sigue siendo humana (L-3/L-4, ADR-0002/0003).

## Incertidumbre y escalado

| Dominio | Que requiere al humano | Artefacto | Plazo |
| --- | --- | --- | --- |
| Seguridad | Mantener o sustituir ADR-0023; lote para excluir `main`, merge y rebase; DLP fail-closed; hash de autorizacion verificado | `equipo-b-opencode-push-merge-allow-vs-k12.md`, `equipo-b-vault-redact-fail-open.md`, `equipo-b-authorize-hash-sin-verificar-en-lectura.md` | Antes de F0/G0 |
| Cumplimiento | ID canonico para Ley 81, promocion a nivel V solo con firma humana, veto sobre F4-08 y F5-08 | `research/cumplimiento-panama.md`, `equipo-b-dos-catalogos-de-fuentes-conflicto-ids.md` | 2026-12-12 |
| Datos | `tenant_id NOT NULL` + `FORCE RLS` y prueba A/B sintetica antes de G1 | `research/data-expert.md` | Antes de G1 |
| Dinero | Licencia open-core, modelo local por defecto y presupuesto de instrumentacion; precios y cuotas | `research/finops.md`, `research/architect.md` | Antes de G0 / G3 / G8 |
| Rutas protegidas | Lote unico F0-08 con alcance, caducidad y revocacion para config, workflows, `opencode.json`, instrucciones y Compose | `research/platform-engineer.md`, `research/architect.md` | Antes de F0 |
| Configuracion del host | Cuota del proveedor y tope de delegacion (`experimental.subagent_depth=1` frente a `KR_MAX_DEPTH=3`) | `equipo-b-subagentes-free-limit.md`, `equipo-b-delegacion-profundidad-bloqueada-por-host.md` | Para revalidar dictamenes independientes |

- Incertidumbre abierta: no hay `source_id` verificado para motor de politicas, bus ni modelo local; esas tres decisiones no pueden cerrarse con fuentes normativas y requieren ADR humano (REG-EV-01).
- Sin commit, push ni PR. El proyecto permanece en `review`: existe un BLOCK abierto, asi que no se avanza a `decide`/`deliver`.

## Actualizacion 2026-12-06 — decisiones de El Presidente

El Presidente respondio a las cuatro preguntas del informe ejecutivo:

- **D-1 = sustituir ADR-0023 por publicacion solo por orquestador** (DEC-002, ADR-0041). Por tanto, la Opcion A de este memorial queda **superada en ese punto**: ya no se recomienda mantener ADR-0023.
- **D-2 = open-core con LICENSE en la raiz** (DEC-003, ADR-0042), coincidente con la recomendacion.
- **D-3 = ID canonico por norma** (DEC-004, ADR-0043), coincidente con la recomendacion.
- **D-4 = modelo local por defecto y modo shadow** (DEC-005, ADR-0044), coincidente con la recomendacion.

La implementacion queda condicionada al lote F0-08 para rutas protegidas (`LOTE-F0-08.md`), con pruebas que fallan antes del cambio. Sin commit, push ni PR por parte del equipo (ADR-0041).
