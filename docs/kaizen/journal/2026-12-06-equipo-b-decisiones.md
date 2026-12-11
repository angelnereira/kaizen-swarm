# Diario — 2026-12-06 — equipo-b-plataforma-unificada — kaizen-equipo

- **Tarea:** cerrar el analisis del Equipo B y documentar las decisiones de El Presidente (D-1 a D-4).
- **Decision:** DEC-002 sustituir ADR-0023 por publicacion solo por orquestador; DEC-003 licencia open-core MIT; DEC-004 ID canonico por norma; DEC-005 modelo local y modo shadow. Redactados ADR-0041 a ADR-0044 y `LICENSE`. Preparado `LOTE-F0-08.md` para rutas protegidas.
- **Evidencia:** `bash tests/run.sh` → 293 pasadas, 0 fallidas; `./scripts/kaizen check` → todo en verde, rc=0; `./scripts/kaizen-team verify` → en verde sobre DEC-001 a DEC-005; 12 informes en `research/`, 39 entradas S-11, 17 hechos verificados en `blackboard.md`, postmortem `docs/kaizen/postmortems/2026-11-24-runtime-concurrencia.md`.
- **Resultado:** proyecto en etapa `review` con el BLOCK de seguridad vigente. Sin cambios de codigo, sin commit, sin push y sin PR (ADR-0041). La implementacion queda bloqueada hasta que El Presidente firme el lote F0-08.
- **Aprendizaje:** una decision de autonomia se documenta en un ADR nuevo, no editando el anterior; y el alcance del lote se declara por archivo y por comando, con pruebas que fallan antes del cambio.

## Addendum — Tramo 1 de implementación (DLP fail-closed)

- **Tarea:** cerrar H-2 del veto de seguridad: `cmd_redact` de `kaizen-vault` fallaba abierto.
- **Decisión:** implementar solo el tramo 1 del lote `equipo-b-f0-08`; la política de push (ADR-0041) queda para el tramo 2 porque exige regenerar las 82 definiciones de agentes y no debe hacerse a medias.
- **Evidencia:** antes `rc=0` con el texto sin redactar; después `rc=2` y `stdout` vacío (`evidence/2026-12-06-dlp-redact.txt`). Commit `40533fc` en `kaizen/equipo-b-f0-08-dlp`. `bash tests/run.sh` → 294/294. `./scripts/kaizen check` → en verde, rc=0.
- **Resultado:** H-2 cerrado con prueba de regresión; el BLOCK de security sigue abierto por H-1 y H-3. Sin push ni PR (ADR-0041).
- **Aprendizaje:** la suite clona `HEAD`, así que la prueba de regresión nueva solo pasa con el arreglo comprometido en la rama: eso da el "falla antes, pasa después" sin trampas (L-6/L-10).

## Addendum 2 — Tramo 2: publicación solo por el orquestador

- **Tarea:** cerrar H-1 del veto de seguridad: push, merge y rebase permitidos a los agentes.
- **Decisión:** aplicar ADR-0041 en la fuente del generador, `opencode.json`, las 82 definiciones regeneradas y la documentación; sustituir las aserciones de autonomía por aserciones de denegación. Se retiraron los 11 agentes nuevos que la regeneración añadía fuera del alcance.
- **Evidencia:** `evidence/2026-12-06-push-deny.txt`; las 4 aserciones nuevas fallaban contra el clon sin parche; commit `6224320`; suite 295/295; `kaizen check` en verde (rc=0).
- **Resultado:** H-1 y H-2 cerrados. El BLOCK de security queda abierto solo por H-3. Sin push ni PR (ADR-0041).
- **Aprendizaje:** regenerar desde la fuente también instala definiciones nuevas: hay que revisar el diff y retirar lo ajeno antes de comprometer.

## Addendum 3 — Tramo 3: integridad de lotes y gates de equipo

- **Tarea:** cerrar H-3 (hash de autorizacion) y aplicar las puertas documentadas de FLUJOS.md.
- **Decision:** verificar `record_sha256` sin el propio campo en cada `check` y con subcomando `verify` (revoke recalcula); `acked_by` con validacion del destinatario; sobre con `correlation_id` y `deadline`; ADR duplicado >=0041 y descriptor de rama sin `Tarea:` hacen fallar el check. La deuda legacy queda inventariada en el outbox, no exenta en silencio.
- **Evidencia:** reproduccion en clon desechable (lote alterado daba ALLOW); `evidence/2026-12-06-tramo3-gates.txt`; commit `d7e472c`; suite 310/310; `kaizen check` rc=0.
- **Resultado:** H-3 cerrado en su parte de hash; H-1 y H-2 ya cerrados. El veto de security y la renumeracion legacy siguen abiertos a dictamen.
- **Aprendizaje:** una prueba atada a un archivo aun no comprometido falla en el clon de HEAD por la razon equivocada; crear los artefactos sinteticos dentro del propio clon.

## Addendum 4 — Trabajo paralelo tramos 4-7 y preparacion de publicacion (2026-12-11)

- **Tarea:** cinco agentes en paralelo sobre lo que sigue; auditoria de publicacion de los cambios locales.
- **Evidencia:** Tramo 4 CI (`research/tramo4-ci.md`): GITLEAKS_VERSION vacio mata el job de secretos; CI sin jq/Rust fijado; contents:write global; ratchet ciego. Tramo 5 (`research/tramo5-evidencia.md`): CHANGES_REQUESTED; alias->canonico definidos; cite-check ciego en kaizen-knowledge:181; 12/127 digests desfasados. Tramo 6 (`research/tramo6-runtime.md`): CHANGES_REQUESTED; repro fresca R1-R5 y diff prototipado en clon que pasa R1-R5, sin tocar produccion. Tramo 7 (`research/tramo7-invoke.md`): kaizen-invoke detecta agy (count 4) en dry-run; cambio local sin comprometer, fuera del alcance del lote F0-08. Auditoria (`research/publicacion-audit.md`): BLOCK al barrido directo; condiciones para excepcion acotada.
- **Resultado:** excepcion de publicacion registrada en DEC-006 (ejecutor humano, arbol exacto saneado, rollback por revert). Excluidos de esta publicacion: proyectos snaptube/reverse ajenos y scripts/kaizen-invoke (tramo 7, requiere su propio lote/descriptor y prueba en contenedor). Ningun push ejecutado por agentes (ADR-0041).
- **Aprendizaje:** publicar exige foto congelada: el arbol cambio durante la auditoria y eso mismo invalida cualquier "git add -A" ciego.

## Addendum 5 — Integracion de tramos 4-7 y memoria (2026-12-11)

- **Tarea:** implementar en paralelo los tramos restantes y la memoria/auto-mejora; integrar con pruebas y commits por tramo.
- **Decision:** archivos disjuntos por agente; el coordinador integra `tests/run.sh` en serie. Sin `apply` de lecciones (el orden no prioriza recurrencias) y sin fijar versiones de herramientas sin fuente S-9.
- **Evidencia:** commits `53d230e` (invoke), `e813da1` (memoria), `758fdb7` (cite-check), `90c0e4b` (runtime, ADR-0045) y `a69f785` (CI/ratchet) sobre `kaizen/equipo-b-tramos47`; suite 320/320; `CI=true scripts/kaizen check` rc=0; definiciones globales actualizadas en esta maquina (93, con deny de push).
- **Resultado:** tramos 1-7 del lote implementados en la rama de integracion. El push a origin/main sigue pendiente del ejecutor humano (el host deniega push a agentes, ADR-0041; intento registrado en el outbox). Sin commit/push de los agentes en subagentes.
- **Aprendizaje:** todo fallo queda en outbox S-11 + leccion con huella + known-failure consultable por guard; lo repetible se convierte en prueba de regresion (ver addendum de memoria).
