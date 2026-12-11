# Plan de implementación del lote F0-08 — Equipo B

**Lote:** `equipo-b-f0-08` (registro `docs/kaizen/authorizations/records/equipo-b-f0-08.json`, caduca 2026-12-13T01:57:38Z, revocable).
**Decisiones:** ADR-0041 (publicación solo por orquestador), ADR-0042 (open-core MIT), ADR-0043 (ID canónico), ADR-0044 (modelo local + shadow).
**Regla de trabajo:** un tramo por rama `kaizen/equipo-b-f0-08-<tema>`, descriptor en `docs/kaizen/pr-drafts/`, prueba que falla antes del cambio y pasa después (L-6), `bash tests/run.sh` y `./scripts/kaizen check` en verde. **Sin push ni PR por agentes: publica el orquestador (ADR-0041).** Ningún tramo levanta el veto de security o qa: ellos revisan y dictaminan.

## Tramo 1 — DLP fail-closed (HECHO)

- **Cambio:** `scripts/kaizen-vault` `cmd_redact` termina con rc=2 y no emite texto si no puede cargar los secretos.
- **Commit:** `40533fc` en `kaizen/equipo-b-f0-08-dlp` (3 archivos: vault, `tests/run.sh`, descriptor).
- **Evidencia:** `evidence/2026-12-06-dlp-redact.txt`. Antes: rc=0 con texto sin redactar. Después: rc=2, `stdout` vacío. Suite **294/294**, `kaizen check` en verde (rc=0).
- **Estado del veto:** H-2 cerrado con evidencia. El BLOCK de security **sigue abierto** por H-1 (permisos de push) y H-3 (hash de autorización sin verificar en lectura).

## Tramo 2 — Política de publicación (ADR-0041) · HECHO

- **Commit:** `6224320` en `kaizen/equipo-b-f0-08-push` (92 archivos: política, fuente del generador, 82 definiciones, documentación, pruebas y descriptor).
- **Evidencia:** `evidence/2026-12-06-push-deny.txt`. `opencode.json` con push/merge/rebase en `deny`; 82/82 definiciones con push en `deny` y 0 con `allow`; 0 archivos con la frase antigua. Las 4 aserciones nuevas fallaban antes del cambio. Suite **295/295**, `kaizen check` en verde (rc=0).
- **Alcance:** se retiraron los 11 agentes nuevos que la regeneración añadía (azules, rojos y `data-protection-specialist`); su instalación no era parte de este tramo.
- **Estado del veto:** H-1 y H-2 cerrados con evidencia. El BLOCK de security **sigue abierto solo por H-3** (hash de autorización sin verificar en lectura).

### Pasos ejecutados (referencia para repetir el procedimiento)

Por qué no se hizo junto al tramo 1: las definiciones generadas de agentes (`.opencode/agents/*.md`, 82 archivos) contienen `resource: "git push*"` con `effect: "allow"` y el texto «Puedes hacer commit y push». Cambiar solo `opencode.json` crearía una cuarta postura en lugar de cerrar la divergencia. Hay que regenerar las definiciones desde su fuente.

Pasos:
1. Actualizar la fuente de las definiciones en `.kaizen/org/prompts/` y la plantilla del generador: retirar «Puedes hacer commit y push» y convertir los bloques de `git push*`/`git merge*`/`git rebase*` en denegación.
2. Regenerar `.opencode/agents/` con el instalador (`scripts/kaizen-installer opencode --global`, vía `scripts/kaizen-start install`). **Efecto colateral:** escribe también en la configuración global de OpenCode; hay que revisar los conteos 82/91/92 y el alcance de la escritura global antes de ejecutarlo.
3. `opencode.json`: retirar los `allow` de `git push*`, `git merge*`, `git rebase*` y añadir denegación explícita.
4. Alinear `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `README.md`, `.kaizen/RULES.md` (K-12) y `.kaizen/loop/LOOP.md` (L-3). `PROTOCOL.md` ya niega el push al agente.
5. Marcar `docs/kaizen/adr/0023-*.md` como sustituido por ADR-0041.
6. `tests/run.sh`: sustituir las aserciones `push autonomo gobernado`, `agente generado sin bloqueo push` y `push permitido` por aserciones de denegación. No se borran pruebas para hacer pasar CI (L-10); se cambia lo que afirman porque la política cambió por ADR.
7. Prueba de tabla de verdad: `git push`, `git merge` y `git rebase` desde agente son denegados; falla antes del cambio y pasa después.

**Salida:** security retira H-1 con evidencia; `kaizen check` y suite en verde. Revisión de `security` y `architect` en el mismo turno, porque sus propuestas diferían sobre este punto.

## Tramo 3 — Integridad de autorizaciones y gates de equipo · HECHO

- **Commit:** `d7e472c` en `kaizen/equipo-b-f0-08-gates` (autorizador, `kaizen-team`, `kaizen`, plantilla de descriptor, descriptor, pruebas). Suite **310/310**, `kaizen check` en verde (rc=0).
- **Evidencia:** `evidence/2026-12-06-tramo3-gates.txt` (alteracion de lote reproducida: antes ALLOW, despues DENY; 9 aserciones nuevas fallaban antes del parche).
- **Cerrado:** H-3 en su parte de hash (verificacion en lectura + denylist push/merge/rebase); acuses con identidad; puertas de `execute`, `review` y `deliver`; ADR nuevo duplicado >=0041 rechazado; `Tarea:` obligatorio en descriptor de rama.
- **Abierto (no silenciado):** renumeracion de ADR legacy 0031-0036 y descriptores historicos sin `Tarea:`; puertas de `plan`, `squad` y `verify` (KPI); `verify` con 0 decisiones.


- Verificar `record_sha256` en cada `check` del lote contra una copia inmutable (H-3, F2-04).
- Numeración única de ADR validada en `kaizen check --only policy` (F0-03); descriptores con campo `Tarea:` (F0-06).
- `kaizen-team`: `acked_by` con validación del destinatario, handoffs con `correlation_id`, `deadline` y `source_ids`; puerta de `execute` que exija entregables con `evidence_ref`; puertas de `review` (BLOCK abierto) y `deliver` (`kaizen check`) aplicadas.

## Tramo 4 — CI hermético y ratchet

- Fijar `GITLEAKS_VERSION`, instalar `jq` y toolchain de Rust, reducir `contents: write`, corregir las supresiones `|| :` sin referencia de issue (S-10).
- Ampliar `KZ_SRC_GLOBS` a `crates workers schemas deploy` y definir comandos de cobertura/advertencias (hoy vacíos).
- Criterio: `bash tests/run.sh` y `kaizen check` en verde en máquina limpia; un marcador de deuda en `crates/` hace fallar el ratchet.

## Tramo 5 — Evidencia normativa (ADR-0043)

- Expediente `kaizen-org research` y reconciliación `sources.json` ↔ `SOURCES.md` con ID canónico (`PA-001` para Ley 81), alias deprecado, `sha256` y `retrieved`; nivel V solo con `verified_by` humano.
- `cite-check` que acepte los IDs canónicos: prueba `citas válidas: 1` con `PA-001`.

## Tramo 6 — Runtime: anti-duplicados y cierre con evidencia

- Bloqueo por `(agente, hash de prompt)` en `cmd_work` y `runtime up`; reintentos con tope y backoff.
- `done` solo con `evidence_ref` verificada por otro rol (postmortem A-1..A-3, F0-10/F0-11).
- Regresiones R1–R5 de `research/qa.md` con datos sintéticos.

## Tramo 7 — Cuarto cliente en `kaizen-invoke` (bajo riesgo)

- Detectar `agy` en lugar de `antigravity`: `./scripts/kaizen-invoke check` pasa de `count: 3` a `count: 4`, sin instalar nada. Ejecución real solo tras la prueba en contenedor desechable que exige `GEMINI.md`, firmada por humano.

## Dependencias y orden recomendado

1 → (2 y 3 en paralelo solo si security lo permite) → 4 → 5 → 6 → 7.
Los tramos 2 y 6 tocan la autonomía y el runtime: requieren ADR firmado y no pueden publicarse sin el dictamen de security y qa. El lote caduca el 2026-12-13: lo que no esté implementado y verificado antes de esa fecha necesita renovación explícita.


## Avance paralelo 2026-12-11 (analisis, sin implementar en produccion)

Los cinco agentes entregaron; los tramos 4-7 quedan disenados y pendientes de su propio lote/descriptor:

- **Tramo 4 (CI):** `research/tramo4-ci.md`. Fijar version verificada de gitleaks (hoy vacia, job muerto), instalar jq/herramientas y Rust con toolchain fijada, acotar `contents: write`, corregir supresiones `|| :`, ampliar `KZ_SRC_GLOBS` incluyendo el crate real `runtime-rust-eventos`, y comandos de advertencias/cobertura (advertencias viable hoy con stdlib; cobertura requiere dependencia nueva: decision S-9).
- **Tramo 5 (evidencia):** `research/tramo5-evidencia.md`, dictamen CHANGES_REQUESTED. Alias canonicos: PA-LEG-000->PA-001, PA-FIS-000->PA-008, PA-AML-000->PA-003, INT-STD-000->ISO-001. Revalidar SOURCES.md antes de 2027-02-21. Pendiente: expediente research, sha256/retrieved por fuente, arreglo de cite-check (kaizen-knowledge:181) y regeneracion de 12 digests desfasados.
- **Tramo 6 (runtime):** `research/tramo6-runtime.md`, CHANGES_REQUESTED con BLOCK si se cierra F0-10/F0-11 sin parche+tests. Diff prototipado en clon que pasa R1-R5: lock por (agente,hash), done en dos fases con evidencia de otro rol, reintentos con tope=3/backoff, dry-run sin escritura, lock de daemon. Requiere ADR de `awaiting_verification` y lote vigente.
- **Tramo 7 (invoke):** `research/tramo7-invoke.md`. `agy` detectado (count 4) en dry-run, adaptador no verificado. Pendiente: descriptor propio, autorizar scripts/kaizen-invoke en el lote, y prueba de sintaxis en contenedor desechable antes de ejecutar fuera de dry-run.
- **Publicacion:** `research/publicacion-audit.md` (BLOCK al barrido) y DEC-006 (excepcion unica firmada por El Presidente, ejecutor humano). El lote F0-08 caduca 2026-12-13: los tramos 4-7 de codigo requieren renovacion o lote nuevo.


## Estado tras la integracion paralela (2026-12-11)

| Tramo | Commit en `kaizen/equipo-b-tramos47` | Suite |
| --- | --- | --- |
| 7 invoke/agy | `53d230e` | incluida abajo |
| Memoria/auto-mejora | `e813da1` | digests + known-failures; eval 99.1 sin regresiones; sin `apply` |
| 5 cite-check/alias | `758fdb7` | 314/314 tras el commit |
| 6 runtime/ADR-0045 | `90c0e4b` | 317/317 tras el commit |
| 4 CI/ratchet | `a69f785` | 320/320; `kaizen check` rc=0 con advertencias 3<=3 |

Pendiente humano (no bloquea lo integrado): fijar por fuentes oficiales las versiones de gitleaks y jq (S-9; el job de secretos falla cerrado hasta entonces), prueba de `agy -p` en contenedor desechable firmada para ejecutar el cuarto cliente fuera de dry-run, promocion a nivel V de las 4 fuentes tras verificacion humana, y renovacion del lote F0-08 (caducaba 2026-12-13) para trabajo posterior en rutas protegidas.
