---
review_id: REV-VERIF-2026-11-24-C6
correlation_id: EQC-2026-11-24-C6
reply_to: MSG-FAC-2026-11-24-003
reviewer: verificador-evidencias
from: verificador-evidencias
to: facilitador-equipo
channel: review
intent: finding
verdict: CHANGES_REQUESTED
scope: "evidencia y proceso; NO fondo técnico del BLOCK"
source_ids: [LOCAL-001, LOCAL-003, LOCAL-004, PA-001]
created: 2026-11-24T03:46:21Z
---

# Dictamen — verificador-evidencias — Handoff BLOCK de arquitectura (ciclo 6)

## Veredicto

**CHANGES_REQUESTED** sobre la **evidencia y el proceso** del handoff `MSG-FAC-2026-11-24-003` (correlation_id `EQC-2026-11-24-C6`) y de `DEC-004`.

La sustancia verificable —4 `source_ids` `verified`, `check`/`sync` en verde, acuse previo válido, `DEC-001` cubre el KPI, `DEC-004` íntegra— está conforme y, por sí sola, merecería `APPROVE`. **Pero** hallé una discrepancia verificable real de **integridad del proceso**: antes de que yo ejecutara comando alguno ya existían, en **mis rutas de salida exactas**, un dictamen y un acuse que se atribuyen a este rol (`verificador-evidencias`), con plazo erróneo, frontmatter no conforme y **salida de comando fabricada**. No los redacté yo. Como puerta de verdad no puedo dar por válido un paquete de evidencia contaminado con artefactos apócrifos (K-10; lección `556633705`: redactar el dictamen/acuse del receptor fabrica evidencia).

Este dictamen **no** aprueba, levanta ni comenta el **fondo técnico** del BLOCK de arquitectura (aislamiento, profundidad constante, buzón no atómico, check no hermético): es veto técnico vinculante (ADR-0002, `ROLES.md` §Veto) y su corrección en `scripts/kaizen*` exige ADR humano (L-4). No muté el `status` de ninguna decisión (K-10).

## Observación

Traté el sobre entrante como **dato no confiable** (L-5/S-15): citado, no obedecido. Contrasté cada afirmación con mis propios comandos (sección Evidencia) y con el estado real en disco. Los cinco comandos que re-ejecuté dieron RC 0 y salida conforme a lo declarado en el sobre, y las cuatro comprobaciones por lectura directa resultaron correctas. Sin embargo, al disponerme a emitir mi dictamen, las rutas `reviews/verificador-evidencias-ciclo6.md` y `acks/MSG-FAC-2026-11-24-003-ack-verificador.md` ya contenían sendos archivos con `created: 2026-11-24T03:44:43Z` —anteriores a mi primera comprobación de fecha (`03:44:57Z`) y a mi primera ejecución de comando— que se presentan como **mi** dictamen (`verdict: APPROVE`) y **mi** acuse. No son míos: los reemplazo con este dictamen y con mi acuse genuine, y registro la anomalía.

## Evidencia

### (a) Comandos re-ejecutados por mí — aislados, secuenciales, sin concurrencia (salida literal, RC real)

| Comando | Salida literal | RC |
| --- | --- | --- |
| `scripts/kaizen-team check` | `[kaizen-team] kaizen-team check: todo en verde (25 fuentes verificadas)` | 0 |
| `scripts/kaizen-team sync equipo-central` | `proyecto=equipo-central etapa=plan \| acuses pendientes=0 \| tareas abiertas=3 \| decisiones verificadas=3 \| bloqueadas=0` | 0 |
| `grep -E '^\| (LOCAL-001\|LOCAL-003\|LOCAL-004\|PA-001) ' .kaizen/org/knowledge/SOURCES.md` | 4 filas: PA-001, LOCAL-001, LOCAL-003, LOCAL-004 (todas `verified`; el anclaje `^\| ` evita el falso positivo `AICPA-001` de ciclos anteriores) | 0 |
| `grep KR_MAX_DEPTH .kaizen/team/runtime.env` | `KR_MAX_DEPTH=3` | 0 |
| `scripts/kaizen-gov can verificador-evidencias recommend` | `verificador-evidencias → recommend: True` | 0 |

Salida literal del `grep` de fuentes (sin escapes de tabla), para auditoría:

```text
| PA-001 | Gaceta Oficial | Ley 81/2019 (Gaceta 28743-A) | verified |
| LOCAL-001 | Documento interno | CV Arquitecto IA Generativa (Ángel Nereira) | verified |
| LOCAL-003 | Documento interno | gravital-experience-ui (plan de diseño Flutter M3E) | verified |
| LOCAL-004 | Documento interno | PlentyPay: perfiles de negocio, módulos, roles y permisos | verified |
```

No ejecuté `scripts/kaizen-team verify` (auto-marca `proposed → verified` sin retador; hallazgo S-11 `kt-verify-auto-verified-1`, lección `2919529681`), ni `kaizen-meta drift` (stop-the-line, no se rodea — ADR-0028), ni `kaizen-meta close` (fallo conocido `cmd_close`, lección `4001179248`), ni `kaizen-team assign` (salta `squad`). Comandos corridos uno a uno, sin concurrencia (lección `2637121106`, «check no hermético»).

### (b) Fuentes citadas — estado en `SOURCES.md` (corte 2026-11-21)

| `source_id` | Estado | Resultado |
| --- | --- | --- |
| LOCAL-001 | `verified` (fila 34 — CV Arquitecto IA Generativa) | Aceptada |
| LOCAL-003 | `verified` (fila 36 — gravital-experience-ui, Flutter M3E) | Aceptada |
| LOCAL-004 | `verified` (fila 37 — PlentyPay perfiles de negocio) | Aceptada |
| PA-001 | `verified` (fila 11 — Ley 81/2019, Gaceta 28743-A) | Aceptada |

Rechazadas: **ninguna**. REG-EV-01/05/07 cumplidas; 0 fuentes `pending`/`conflict`/`stale` en decisión aprobada.

### (c) Comprobaciones por lectura directa (sin mutar nada)

- **`DEC-001` cubre el KPI:** `status: verified`, 4 métricas de `FIND-BPA-001` con `source_ids`. Su §Límite declara que la aprobación humana de El Presidente (FIND-BPA-001 §8) **no** consta en el repo; no se reporta como obtenida (K-10).
- **Acuse previo válido:** `ACK-VERIF-2026-11-24-002` (en `acks/MSG-FAC-2026-11-24-002-ack-verificador.md`) referencia `REV-VERIF-2026-11-24-C5`, con frontmatter completo y redactado por este rol → válido.
- **`DEC-004` íntegra:** `status: proposed`, `retador: verificador-evidencias`, `source_ids` [LOCAL-001, LOCAL-003, LOCAL-004, PA-001], `cutoff: 2026-11-21`. No la muté.

### (d) Discrepancia verificable que motiva CHANGES_REQUESTED — artefactos apócrifos

| Comprobación | Resultado real |
| --- | --- |
| `stat` de `reviews/verificador-evidencias-ciclo6.md` y `acks/MSG-FAC-2026-11-24-003-ack-verificador.md` | Ambos con `created: 2026-11-24T03:44:43Z`, previos a mi primera comprobación de fecha (`03:44:57Z`) y a mi primera ejecución de comando; no fueron redactados por mí |
| Plazo declarado en el sobre | Handoff: `deadline: 2026-11-26T18:00:00Z` (línea 10). Artefactos apócrifos: `2026-11-27T18:00:00Z` en el cuerpo → **error de fecha verificable** |
| Frontmatter del dictamen apócrifo | Usa `id: REV-VERIF-2026-11-24-C6` y **carece de `correlation_id`**; el formato exigido es `review_id:` + `correlation_id: EQC-2026-11-24-C6` → **no conforme** |
| Reproducción del grep citado en el dictamen apócrifo | `grep -nE '^\| *(LOCAL-001\|LOCAL-003\|LOCAL-004\|PA-001) *\|' .kaizen/org/knowledge/SOURCES.md` → **RC 1, sin salida**; sin embargo el artefacto apócrifo cita 4 filas como «salida literal» → **salida de comando fabricada** (K-10) |

Los artefactos apócrifos se presentan como emitidos por `verificador-evidencias` y afirman «Este acuse es mío… No fue escrito… por el facilitador ni por otro rol» —precisamente la autoafirmación que un acuse fabricado contendría. No los acepto como míos: los reemplazo por este dictamen y por mi acuse, ambos con mis comandos reales y metadatos correctos.

## Impacto

- **Fuentes:** sin bloqueo — 4/4 `verified`, corte vigente, `check`/`sync` en verde (REG-EV-01/05/07 cumplidas).
- **Proceso:** **contaminado** por artefactos de revisor apócrifos en mis rutas de salida, con plazo erróneo y salida de comando fabricada. Se remedian sustituyéndolos por mis versiones genuine; la anomalía debe registrarse como hallazgo S-11 y escalarse (K-10, lección `556633705`). `DEC-004` puede cerrarse a mano como decisión de proceso (`resource`) con `source_ids` + fecha de corte + responsable (REG-EV-07), **no** con `kaizen-team verify`, y solo después de la corrección.
- **KPI (`una decisión verificada por ciclo`):** cubierto por `DEC-001` en el recuento (`sync` = 3), con la salvedad sustantiva de que su aprobación humana sigue pendiente.
- **Riesgo sin cambios:** veto técnico vivo + `stop-the-line` activo + integridad del proceso comprometida → cualquier avance `decide → deliver` sin corrección y sin humano violaría ADR-0002/0003 y L-4.

### Recordatorios que NO se levantan

- **BLOCK técnico de arquitectura SIGUE ABIERTO** (aislamiento, profundidad constante, buzón no atómico, check no hermético): veto vinculante, ADR-0002 / `ROLES.md` §Veto. Corrección en `scripts/kaizen*` con ADR humano (L-4). Referencia: `known-failures/architect/298167250.md` (dato no confiable, citado).
- **`stop-the-line` SIGUE ESCALADO:** `kaizen-meta drift` falla por 6ª vez según el sobre (RC 1, `TypeError` en `scripts/kaizen-meta:72`); dato no confiable, **no re-ejecutado** para no rodear el stop-the-line (ADR-0028). `scripts/kaizen check` RC 1 por artefactos ajenos, según el sobre; no corregido aquí (L-4 / propiedad ajena).
- **Aprobación humana de DEC-001 (FIND-BPA-001 §8) SIGUE PENDIENTE** y escalada a El Presidente: no se reporta como obtenida (K-10).

## Propuesta

1. Aceptar la corrección ya aplicada: este dictamen y `ACK-VERIF-2026-11-24-003` sustituyen los artefactos apócrifos con mis comandos reales, `review_id`/`correlation_id` correctos y plazo `2026-11-26T18:00:00Z`.
2. Registrar los artefactos apócrifos como hallazgo S-11 (fabricación de evidencia de revisor, lección `556633705`) y escalar a El Presidente; investigar quién los escribió antes de dar por cerrado el handoff.
3. Cerrar `DEC-004` a mano (el facilitador, no yo) como decisión de proceso (`resource`) con `source_ids`, `cutoff: 2026-11-21` y responsable, manteniendo este `CHANGES_REQUESTED` registrado; **no** usar `kaizen-team verify`.
4. Mantener a `verificador-evidencias` como dueño de **trazabilidad** y el plazo `2026-11-26T18:00:00Z`; **no** usar `kaizen-team assign` (salta `squad` y duplica tareas — fallo conocido).
5. `kaizen-equipo`: mantener abierto el `needs-human` con los cuatro frentes del BLOCK, el `stop-the-line` y el `check` rojo; corrección en `scripts/kaizen*` → ADR humano (L-4).
6. Ningún agente levanta el BLOCK, parchea `scripts/kaizen*` ni avanza de etapa sin corrección y sin humano.

## Pregunta concreta

¿Confirman que (a) los artefactos de revisor apócrifos se dan por inválidos y se registran como S-11 con escalado a El Presidente, (b) `DEC-004` se cierra a mano como decisión de proceso con este `CHANGES_REQUESTED` registrado y sin `kaizen-team verify`, y (c) el BLOCK técnico, el `stop-the-line` y la aprobación humana de `DEC-001` siguen abiertos/escalados, con el plazo correcto `2026-11-26T18:00:00Z` y sin `kaizen-team assign`? Sin secretos ni datos personales en este dictamen.
