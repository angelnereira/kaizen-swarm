---
decision_id: DEC-001
topic: "BLOCK de arquitectura: aislamiento, profundidad constante, buzón no atómico y check no hermético"
correlation_id: DE-BLOCK-ARCH-001
source_ids: [ISO-001, NIST-001, AICPA-001, OWASP-001, TOOL-001]
retrieved: 2026-11-22
cutoff: 2026-11-21
status: verified
decision_scope: "proceso/recurso — NO aprueba ni rechaza el fondo técnico del BLOCK"
decision_owner: gerente
evidence_owner: verificador-evidencias
technical_owner: architect
human_owner: El Presidente (A en sensible — L-3/L-4)
retadores: [architect, security, auditor-riesgos]
---

# DEC-001 — Ordenar el BLOCK de arquitectura (direccion-ejecutiva)

## 1. Encuadre

El dictamen de `architect` sobre la adopción de kaizen-opencode es **BLOCK**:
aislamiento, profundidad constante, buzón no atómico y `check` no hermético
(outbox `arquitectura-block-adopcion.md`, H-1..H-11). La tarea llegó al equipo
`direccion-ejecutiva` con `owner: "?"`.

Esta decisión ordena el **proceso y la asignación de recursos** (mi autoridad
`resource`). No absuelve el veto, no aprueba los ADR y no fusiona nada: el fondo
técnico toca rutas protegidas (L-4), exige ADR-0011..0015 y requiere a El
Presidente como **A** (ADR-0002/0003, ADR-0029).

Métrica de éxito: 0 tareas sin dueño, 1 handoff con ack, 100 % de afirmaciones
con `source_ids` verificados y el BLOCK preservado hasta autorización humana.

## 2. Board (KPI: 100 % de decisiones con board)

| Miembro del board | Rol en esta decisión | Criterio aplicado |
| --- | --- | --- |
| `gerente` | Dueño de la decisión (proceso/recurso); fija plazo y escala | Ejecutivo |
| `director-producto` | Criterios de salida y alcance mínimo | Ejecutivo |
| `analista-negocios` | Analista: opciones, coste y reversibilidad | Ejecutivo |
| `cumplimiento-panama` | Criterio normativo; sin impacto regulatorio nuevo | Normativo |
| `legal-corporativo` | Criterio legal; dictamen borrador hasta firma humana (ADR-0029) | Legal |
| `auditor-riesgos` | Retador de riesgos transversales | Riesgo |
| `finanzas-panamas` | Criterio financiero; sin impacto monetario en esta decisión | Financiero |
| `fiscal-integration-specialist` | Sin impacto fiscal en esta decisión | Fiscal |
| `verificador-evidencias` | Dueño de la evidencia y `source_ids` | Evidencia |
| `facilitador-equipo` | Ordena turnos y acuses | Proceso |
| `architect` + `security` | **Retadores obligatorios** — BLOCK vigente | Técnico / seguridad |
| **El Presidente** | **A** — autoriza ADR y parche de rutas protegidas | Humano |

## 3. Evidencia (Observación → Evidencia → Impacto)

**Observación.** Existe un veto `architecture` abierto sobre cuatro frentes, con
un quinto ADR pendiente (compuerta REA). El architect confirmó por escrito que
los ADR-0011..0015 **no existen en disco** (la numeración salta de 0010 a 0017)
y que `kaizen check` sigue «no verificado» (`acks/architect.md`, correlación
`OT-BLOCK-ARCH-001`).

**Evidencia reproducible** (sin secretos, fecha de corte 2026-11-21):

```
git branch --show-current
  → kaizen/gerente-direccion-ejecutiva-block-arquitectura
for n in 0011 0012 0013 0014 0015; do ls docs/kaizen/adr/${n}-*.md; done
  → 0011..0015: NO EXISTEN
python3 scripts/kaizen-meta drift
  → TypeError: 'int' object is not subscriptable (rc=1)  [S-11 separado]
grep -nE '^\| (ISO-001|NIST-001|AICPA-001|OWASP-001|TOOL-001) \|' .kaizen/org/knowledge/SOURCES.md
  → 5 fuentes, todas `verified`
```

Fuentes verificadas (`.kaizen/org/knowledge/SOURCES.md`, corte 2026-11-21):

| source_id | Documento | Ancla | Estado |
| --- | --- | --- | --- |
| ISO-001 | ISO/IEC 27001:2022 | A.5 / A.8 — aislamiento y segregación | verified |
| NIST-001 | NIST CSF 2.0 | GOVERN / PROTECT — propiedad y profundidad | verified |
| AICPA-001 | AICPA TSC 2017 / SOC 2 | CC — integridad y cambios | verified |
| OWASP-001 | OWASP ASVS 4.0 | V1 — compuerta por capacidad | verified |
| TOOL-001 | morluto/rea (MIT) | repositorio oficial — inventario 263 herramientas | verified |

**Impacto.** Sin orden de proceso: la tarea permanece sin dueño, no hay ack
registrado y el BLOCK sigue cerrando `deliver`/`verify`. Con el orden propuesto:
dueño asignado, evidencia trazable y un escalado con opción recomendada para
El Presidente, sin tocar rutas protegidas.

## 4. Opciones

1. **Resolver el fondo técnico desde esta sesión** — RECHAZADA: excede mi
   autoridad (`resource`, `execute: false`), toca L-4 y requiere ADR + humano.
2. **Ordenar proceso + asignar dueño + verificar fuentes + handoff con ack +
   escalar a El Presidente** — SELECCIONADA: reversible, dentro de `resource`,
   preserva el veto intacto para que `architect` lo resuelva en su dominio.

## 5. Decisión de proceso

- La tarea queda asignada a `architect` con plazo **2026-11-24T18:00Z**.
- El BLOCK permanece **ABIERTO**; no se fuerza avance de etapa.
- Se emite handoff `H-1795397100123456789` con sobre completo y `expects_ack: true`.
- Esta decisión queda `proposed` hasta `kaizen-team verify` en verde.

## 6. Criterio normativo, legal y financiero

- **Normativo/legal:** no se crea obligación regulatoria nueva; ISO-001/NIST-001
  sustentan el requisito de aislamiento y propiedad. Los dictámenes de
  `cumplimiento-panama` y `legal-corporativo` son borradores hasta firma humana.
- **Financiero:** no hay decisión monetaria, gasto, precio ni pagamento en este
  ordenamiento → **no se dispara veto de `finanzas-panamas`** (KPI: 0 decisiones
  financieras sin criterio de finanzas/cumplimiento, cumplido por no aplicabilidad).
  El coste de la demora es de oportunidad, no un desembolso.
- **Finanzas activas:** el ledger local sigue operativo; esta decisión no lo modify.

## 7. Incertidumbre, vetos y escalado

- H-9 no se afirma verde ni rojo: `kaizen check` sin resultado hermético queda
  como «no verificado» (K-10). No se fabrica resultado.
- El fix de `scripts/kaizen-team` (`now` vs `$now`, `cmd_init` idempotente) y de
  `scripts/kaizen-meta` (drift) es ruta protegida (L-4): **no se parchea aquí**.
- Conflicto normativo detectado: `governance.json` obliga a `gerente` a «no hacer
  git push ni abrir PR», mientras el prompt de la tarea autoriza push/PR en
  `kaizen/*`. Aplico K-10: **no hago push ni PR** y escalo la decisión.
- Los ADR-0011..0015 requieren aprobación humana (L-4, ADR-0029).

## 8. Pregunta concreta a El Presidente

¿Autoriza (a) abrir ADR-0011..0015 en rama `kaizen/*` con dueño `architect` y
revisión de `security`, y (b) el parche de `scripts/kaizen-team` y
`scripts/kaizen-meta` con rollback documentado? Opción recomendada: **sí**,
plazo 2026-11-24T18:00Z. ¿Y confirma quién ejecuta el push/PR, dado el conflicto
entre `governance.json` y el prompt de la tarea?
