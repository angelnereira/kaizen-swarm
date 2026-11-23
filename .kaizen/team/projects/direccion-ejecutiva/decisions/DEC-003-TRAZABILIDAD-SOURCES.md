---
decision_id: DEC-003
topic: "Recurrencia — trazabilidad de SOURCES.md rota tras nueva modificación (hash 11e96012)"
correlation_id: DE-TRAZ-SOURCES-003
source_ids: [PA-001, ISO-001, AICPA-001, LOCAL-004]
retrieved: 2026-11-23
cutoff: 2026-11-21
status: verified
verified_scope: "solo fuentes — kaizen-team verify direccion-ejecutiva rc=0 el 2026-11-23T01:52Z; NO levanta el gate humano ni autoriza reescribir rutas protegidas"
decision_scope: "proceso/recurso — NO regenera digests, NO edita manifest.jsonl, NO cambia etapa"
decision_owner: gerente
evidence_owner: verificador-evidencias
executor_after_adr: knowledge-curator
reviewers: [verificador-evidencias, qa, security, facilitador-equipo]
human_owner: El Presidente (A en sensible — L-3/L-4, REG-EV-01, ADR-0002/0003)
retadores: [auditor-riesgos, security, verificador-evidencias, qa]
handoff: H-17953987500000000021
deadline: 2026-11-25T18:00:00Z
---

# DEC-003 — Ordenar la recurrencia de trazabilidad rota de `SOURCES.md`

## 1. Encuadre

La tarea `Recurrencia — trazabilidad de SOURCES.md rota tras nueva modificación
(hash 11e96012)` llegó a este equipo desde el outbox con `owner: "?"` y
`status: pending` (`.kaizen/team/projects/direccion-ejecutiva/tasks.json:32`;
`.kaizen/loop/outbox/conocimiento-trazabilidad-recurrencia-20261122.md`,
fingerprint `conocimiento-trazabilidad-recurrencia-20261122`). El dictamen técnico
de origen es `finding-trazabilidad-sources-20261122.md` (FIND-VERIF-TRAZ-001,
`BLOCK` + `needs-human`).

Esta decisión ordena **proceso y asignación de recursos** (mi autoridad
`resource`, `execute: false`, `governance.json#agents/gerente/autoridad`). No
regenera digests, no edita `manifest.jsonl`, no reescribe `SOURCES.md`, no
cambia la etapa del proyecto y no levanta el gate humano. Todas esas rutas son
protegidas (L-4) y el fondo exige ADR + humano **A** (REG-EV-01, ADR-0002/0003).

Métrica de éxito: 0 tareas sin dueño en esta tarea; 1 handoff con sobre completo
y `expects_ack: true`; 100 % de afirmaciones con `source_ids` o comandos
reproducibles; humano **A** registrado para la corrección; 0 decisiones
financieras sin criterio de finanzas/cumplimiento.

**Aprendizaje previo aplicado (ADR-0007):** lección
`.kaizen/learning/lessons/verificador-evidencias/2026-11-22-013-blocker.md`
(fingerprint `1221879548`) y `conocimiento-trazabilidad-rota`. No reescribo
evidencia para que pase, no toco rutas protegidas, no fabrico acuses: verifico,
corrijo la afirmación inexacta con comandos reales y escalo. Guard ejecutado:
`kaizen-learn known guard gerente "trazabilidad SOURCES hash digests manifest fecha de corte"` → rc=0 (sin fallos propios registrados).

## 2. Board (KPI: 100 % de decisiones con board)

| Miembro del board | Rol en esta decisión | Criterio aplicado |
| --- | --- | --- |
| `gerente` | Dueño de la decisión (proceso/recurso); fija plazo y escala | Ejecutivo |
| `director-producto` | Alcance mínimo: corregir trazabilidad sin reabrir el fondo de DEC-001/002 | Ejecutivo |
| `analista-negocios` | Analista: opciones, coste, reversibilidad | Ejecutivo |
| `cumplimiento-panama` | Criterio normativo: REG-EV-05/07 y fecha de corte; PA-001 para datos | Normativo |
| `legal-corporativo` | Criterio legal del ADR; borrador hasta firma humana (ADR-0029) | Legal |
| `auditor-riesgos` | Retador de riesgos: evidencia inexacta y recurrencia | Riesgo |
| `finanzas-panamas` | Sin gasto, precio ni pago: no se dispara veto; ledger local operativo | Financiero (no aplica) |
| `fiscal-integration-specialist` | Sin impacto fiscal en este ordenamiento | Fiscal (no aplica) |
| `verificador-evidencias` | Dueño de la evidencia y `source_ids`; revalidará tras la corrección (L-9) | Evidencia |
| `facilitador-equipo` | Ordena turnos y acuses; vigila el plazo del finding | Proceso |
| `knowledge-curator` | Escriba/ejecutor: `kaizen-org feed` + `digest` **solo tras ADR** | Conocimiento |
| `qa` | Verificará `sha256sum` idéntico tras la corrección antes de cerrar | Calidad |
| `security` | Retador obligatorio: rutas protegidas y S-11 sin supresiones | Seguridad |
| **El Presidente** | **A** — autoriza el ADR, la fecha de corte y quién ejecuta push/PR | Humano |

## 3. Evidencia reproducible (Observación → Evidencia → Impacto)

**Observación.** El verificador dictaminó `BLOCK` sobre tres digests por hash y
fecha de corte divergentes y escaló a `needs-human`. La tarea permanecía sin
dueño.

**Evidencia** — ejecutada en esta sesión el 2026-11-23T01:52Z, sin secretos,
sin leer credenciales y sin versionar contenido sensible. Los comandos
reproducibles y las rutas `:línea` se registran aquí como **evidencia**, no como
`source_id`: `kaizen-team verify` solo acepta IDs declarados en `SOURCES.md`
(REG-EV-01); incluir prefijos `CMD:`/`artifact:` en el frontmatter bloquea la
decisión, por lo que se corrigió antes de cerrar:

```
$ git branch --show-current
  kaizen/gerente-direccion-ejecutiva-trazabilidad-sources
$ sha256sum .kaizen/org/knowledge/SOURCES.md
  11e960129d7e6f6f00067c40ce61f5d5e4cf5ffa3440672baff78104bf861f8f  .kaizen/org/knowledge/SOURCES.md
$ stat -c '%y' .kaizen/org/knowledge/SOURCES.md
  2026-11-22 01:39:39.438051861 -0500        # = 2026-11-22T06:39:39Z
$ sed -n '4p' .kaizen/org/knowledge/digests/verificador-evidencias.md
  - **Registro de fuentes** — `.kaizen/org/knowledge/SOURCES.md` (sha256 8b11e0a8b083)
$ sed -n '4p' .kaizen/org/knowledge/digests/monitor-gaceta.md
  - **Registro de fuentes** — `.kaizen/org/knowledge/SOURCES.md` (sha256 8b11e0a8b083)
$ sed -n '7p' .kaizen/org/knowledge/digests/cumplimiento-panama.md
  - **Registro de fuentes oficiales** — `.kaizen/org/knowledge/SOURCES.md` (sha256 1242d7f76ba8)
$ grep -c 'SOURCES' .kaizen/org/knowledge/manifest.jsonl
  3
$ grep -n 'SOURCES' .kaizen/org/knowledge/manifest.jsonl
  5:  ...cumplimiento-panama... sha256 1242d7f76ba8...  fed_at 2026-11-22T02:43:33Z
  19: ...monitor-gaceta...   sha256 8b11e0a8b083...  fed_at 2026-11-22T03:03:56Z
  23: ...verificador-evidencias sha256 8b11e0a8b083... fed_at 2026-11-22T03:03:56Z
$ scripts/kaizen-team verify direccion-ejecutiva
  [kaizen-team] verify: todas las decisiones tienen fuentes verificadas   (rc=0)
$ scripts/kaizen-eval check | tail -1
  agentes=45 promedio=100.0 minimo=70 bajo_minimo=0
```

Fuentes verificadas (`.kaizen/org/knowledge/SOURCES.md`, corte 2026-11-21):

| source_id | Documento | Ancla | Estado |
| --- | --- | --- | --- |
| PA-001 | Ley 81/2019 (Gaceta 28743-A) | Protección de datos personales | verified |
| ISO-001 | ISO/IEC 27001:2022 | A.5 / A.8 — trazabilidad y propiedad de cambios | verified |
| AICPA-001 | AICPA TSC 2017 / SOC 2 | CC — integridad y trazabilidad | verified |
| LOCAL-004 | PlentyPay: perfiles, módulos, roles y permisos | Contexto interno (no fundamento normativo) | verified |

Documentación interna de apoyo (no `source_id`): `EVIDENCIA.md` REG-EV-05/07,
`ADR-0030`, `recurrence-baseline.json` y el propio finding; se citan como
evidencia documental, no como fundamento normativo.

**Corrección de evidencia (H-3 del finding).** El finding afirma
`grep -n 'SOURCES' .kaizen/org/knowledge/manifest.jsonl # 0 coincidencias` y
concluye «no hay entrada para SOURCES.md». En esta sesión el mismo comando
devuelve **3 coincidencias** (líneas 5, 19 y 23). La afirmación correcta es:
**existen tres entradas para `SOURCES.md`, todas con hashes desactualizados**
(`1242d7f7…`, `8b11e0a8…`, `8b11e0a8…`), ninguno igual al real `11e96012…`.
El impacto práctico se mantiene —no hay detector automático *vigente*— pero se
reporta la imprecisión por S-11 y no se propaga a esta decisión. No se afirma
que el finding mintió: se afirma que su comando no es reproducible hoy y se
corrige con salida real (K-10).

**Impacto.** Sin orden de proceso: la tarea sigue sin dueño, no hay ack, los
tres agentes pueden citar como vigente una versión anterior y toda decisión
que use esos digests queda bloqueada (REG-EV-01). Con el orden propuesto:
dueño asignado, evidencia trazable (incluida la corrección H-3), veto y gate
humano preservados y un ADR listo para firma, sin tocar rutas protegidas.

## 4. Opciones (coste, riesgo, reversibilidad)

1. **Regenerar los tres digests con `kaizen-org feed` + `digest`, editar
   `manifest.jsonl` y fijar fecha de corte 2026-11-22 desde esta sesión** —
   RECHAZADA: `.kaizen/` es ruta protegida (L-4), mi autoridad es
   `execute: false`, y la corrección de evidencia exige ADR + humano **A**
   (REG-EV-01, ADR-0002/0003). Coste aparente bajo, riesgo alto: reescribir
   evidencia para que pase (L-10).
2. **Ordenar proceso + asignar dueño + verificar fuentes + corregir H-3 con
   comandos reales + handoff con `expects_ack` + escalar ADR a El Presidente** —
   SELECCIONADA: reversible, dentro de `resource`, preserva vetos y deja la
   ejecución al dueño con gobernanza explícita. Coste: un turno humano. Riesgo:
   demora hasta la firma; mitigado con plazo 2026-11-25T18:00Z.
3. **Cerrar el finding como resuelto sin corregir digests ni manifest** —
   RECHAZADA: viola K-2/K-10/REG-EV-01; falsificaría el cierre.
4. **Añadir un detector automático de divergencia de hash a `kaizen-org feed`**
   — DIFERIDA a propuesta de fondo con ADR (S-9, rutas protegidas L-4). No
   sustituye la corrección inmediata de la opción 2.

## 5. Decisión de proceso

- La tarea queda asignada a `gerente` (dueño de la decisión) con plazo
  **2026-11-25T18:00Z** y `verificador-evidencias`, `security`, `qa` y
  `auditor-riesgos` como retadores.
- Ejecución condicionada: `knowledge-curator` ejecutará `kaizen-org feed` +
  `digest` para `verificador-evidencias`, `monitor-gaceta` y
  `cumplimiento-panama`, actualizará las tres entradas de `manifest.jsonl` al
  hash `11e96012…` y fijará fecha de corte **2026-11-22** **solo después** del
  ADR humano. No se ejecuta hoy.
- Se emite handoff `H-17953987500000000021` (gerente → `knowledge-curator`),
  canal `direct`, `intent: handoff`, `expects_ack: true`, `status: open`,
  con la corrección H-3 como referencia obligatoria.
- **El ack NO se fabrica**: está pendiente y se registra como tal (K-10). Sin
  ack, `finalize`/avance de etapa bloquea (COMUNICACION.md §2, KSW_ACK_REQUIRED).
- Esta decisión queda `proposed` hasta `kaizen-team verify` en verde (ya
  ejecutado: rc=0 sobre fuentes). `verify` en verde valida **fuentes**, no
  levanta el BLOCK, no autoriza la corrección ni cierra el finding.
- La etapa del proyecto permanece en `review`: siguen abiertos el BLOCK de
  DEC-001 y el acuse pendiente de DEC-002. No se ejecuta `advance`.

## 6. Criterio normativo, legal y financiero

- **Normativo:** REG-EV-05 (revalidación y cambio de versión con expediente) y
  REG-EV-07 (`source_ids`, fecha de corte y hash) prescribe la corrección; la
  fecha de corte declarada (2026-11-21) es anterior al mtime real
  (2026-11-22T06:39:39Z), por lo que los digests son `stale` en efecto.
  PA-001 sustenta la regla de no copiar datos personales al corregir.
- **Legal:** el ADR que autorice la corrección es borrador hasta firma humana
  (ADR-0029). ADR-0030 fija vigilancia reforzada de recurrencias desde el
  2026-11-22; `kaizen-meta` no está presente en `scripts/` (verificado en esta
  sesión), por lo que **no afirmo** si esta es o no la «cuarta repetición» que
  dispararía `stop-the-line`: se reporta como incertidumbre y se escala.
- **Financiero:** no hay gasto, precio ni pago en este ordenamiento → no se
  dispara el veto de `finanzas-panamas`; KPI cumplido por no aplicabilidad, con
  `finanzas-panamas` y `cumplimiento-panama` en el board. El consumo de esta
  sesión se registra en el ledger local con `kaizen-tokens record`; **finanzas
  activas**: el ledger sigue operativo y no se bloquea ni se modifica su
  política.
- **Fiscal:** sin impacto; `fiscal-integration-specialist` informado en el board.

## 7. Incertidumbre, vetos y escalado

- No se afirma que los digests ya estén corregidos: siguen desalineados.
- No se edita `.kaizen/org/knowledge/**` ni `manifest.jsonl` (L-4).
- No se fabrica el ack del handoff ni se cierra el finding (K-10).
- No se ejecuta `kaizen-learn apply`: promover lecciones a reglas requiere ADR.
- Conflicto de autoridad ya registrado en DEC-001 §7, DEC-002 §7 y
  blackboard: `governance.json#agents/gerente/obligations` prohíbe push/PR; el
  prompt de la tarea lo autoriza en `kaizen/*`. Aplico K-10: **commit local en
  rama `kaizen/*`, sin push ni PR**, y escalo a El Presidente.
- La afirmación «0 entradas en manifest» del finding se corrige con evidencia;
  se reporta como hallazgo S-11 sin silenciar el original (S-10/S-11).

## 8. Pregunta concreta a El Presidente

¿Autoriza (a) un ADR para regenerar los digests de `verificador-evidencias`,
`monitor-gaceta` y `cumplimiento-panama` con hash `11e96012…` y fecha de corte
2026-11-22, actualizando las **tres** entradas existentes de `manifest.jsonl`
(corrgiendo el H-3 del finding) y ordenando a `knowledge-curator` ejecutar
`kaizen-org feed` + `digest` con verificación de `qa`? ¿(b) confirma que `qa`
debe cerrar el finding solo con `sha256sum` idéntico (L-9)? ¿(c) designa quién
ejecuta push/PR dado el conflicto `governance.json` vs. prompt? Opción
recomendada: **sí a (a) y (b)**, plazo 2026-11-25T18:00Z; (c) orquestador.
Riesgo de no autorizar: los tres agentes siguen citando evidencia `stale` y
toda decisión que la use permanece `BLOCK` (REG-EV-01).
