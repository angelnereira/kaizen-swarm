---
decision_id: DEC-002
topic: "Captura de pantalla no disponible en Xwayland (BadMatch en X_GetImage)"
correlation_id: DE-CAP-XWAYLAND-002
source_ids: [ISO-001, NIST-001, AICPA-001, OWASP-001, PA-001, PA-006]
retrieved: 2026-11-23
cutoff: 2026-11-21
status: verified
verified_scope: "solo fuentes — kaizen-team verify rc=0 el 2026-11-23T01:48:04Z; NO aprueba el fondo ni levanta el gate humano"
decision_scope: "proceso/recurso — NO implementa el backend de captura ni levanta el gate humano"
decision_owner: gerente
evidence_owner: verificador-evidencias
technical_owner: computer-operator
reviewers: [security, verificador-evidencias, facilitador-equipo]
human_owner: El Presidente (A en sensible — L-3/L-4, ADR-0018)
retadores: [security, verificador-evidencias, auditor-riesgos]
handoff: H-17953981570000000011
deadline: 2026-11-25T18:00:00Z
---

# DEC-002 — Ordenar el fallo de captura en Xwayland (direccion-ejecutiva)

## 1. Encuadre

La tarea `Captura de pantalla no disponible en Xwayland (BadMatch en X_GetImage)`
llegó a este equipo desde el outbox con `owner: "?"` y `status: pending`
(`.kaizen/loop/outbox/computer-use-captura-badmatch.md`, fingerprint
`computer-use-captura-badmatch`). El fallo bloquea el contrato
`computer-use`: sin recaptura no hay verificación visual de ninguna acción
(ADR-0018 §4).

Esta decisión ordena **proceso y asignación de recursos** (mi autoridad
`resource`, `execute: false`). No parchea `scripts/kaizen-desktop` (L-4), no
activa el proceso `computer_use`, no levanta el estado `paused` de
`computer-operator` y no elude el gate humano (ADR-0018 §2).

Métrica de éxito: 0 tareas sin dueño en esta tarea, 1 handoff con sobre
completo y `expects_ack: true`, 100 % de afirmaciones con `source_ids`
verificados y humano **A** registrado para el cambio de backend.

## 2. Board (KPI: 100 % de decisiones con board)

| Miembro del board | Rol en esta decisión | Criterio aplicado |
| --- | --- | --- |
| `gerente` | Dueño de la decisión (proceso/recurso); fija plazo y escala | Ejecutivo |
| `director-producto` | Alcance mínimo: recaptura como criterio de salida | Ejecutivo |
| `analista-negocios` | Analista: opciones, coste y reversibilidad | Ejecutivo |
| `cumplimiento-panama` | Criterio normativo: PA-001 y PA-006 sobre datos/credenciales en pantalla | Normativo |
| `legal-corporativo` | Criterio legal; dictamen borrador hasta firma humana (ADR-0029) | Legal |
| `auditor-riesgos` | Retador de riesgos transversales del cambio de backend | Riesgo |
| `finanzas-panamas` | Sin impacto monetario: no hay gasto, precio ni pago en este ordenamiento | Financiero (no aplica) |
| `fiscal-integration-specialist` | Sin impacto fiscal en esta decisión | Fiscal (no aplica) |
| `verificador-evidencias` | Dueño de la evidencia y `source_ids` | Evidencia |
| `facilitador-equipo` | Ordena turnos y acuses; registra el ack cuando llegue | Proceso |
| `computer-operator` | Dueño técnico del tool de escritorio (en `paused`) | Técnico |
| `security` | **Retador obligatorio**: veto en `computer_use` (ADR-0018) | Seguridad |
| **El Presidente** | **A** — autoriza backend, gate y activación del agente | Humano |

## 3. Evidencia reproducible (Observación → Evidencia → Impacto)

**Observación.** El outbox reporta que `kaizen-desktop key Escape` funcionó con
`KO_DESKTOP_ENABLED=1`, pero `capture` falló con `BadMatch (X_GetImage)` para
root y para la única ventana visible. No se fabricó captura (K-10).

**Evidencia reproducible** — ejecutada en esta sesión, sin secretos, sin leer
credenciales y sin versionar imágenes (temporales en `/tmp/opencode`, borrados):

```
git branch --show-current
  → kaizen/gerente-direccion-ejecutiva-captura-xwayland
for t in xdotool import xwd scrot wmctrl uvx; do command -v "$t"; done
  → xdotool, import, xwd: presentes | scrot, wmctrl, uvx: no disponibles
xdotool getdisplaygeometry
  → 3072 1728   (rc=0; Xwayland responde)
xwd -root -silent -out /dev/null
  → X Error of failed request:  BadMatch (invalid parameter attributes)
    Major opcode of failed request:  73 (X_GetImage)
    Serial number of failed request:  47
    rc=1
import -window root /tmp/opencode/xwayland-probe-root.png
  → import: missing an image filename `...' @ error/import.c/ImportImageCommand/1289
    rc=1   (falla antes de producir imagen)
import -window 1033 /tmp/opencode/xwayland-probe-win.png
  → import: missing an image filename `...' (rc=1)
import /tmp/opencode/pC.png
  → import: unable to grab mouse '': Resource temporarily unavailable
    import: unable to read X window image '': Success
    rc=1
gdbus introspect --session --dest org.freedesktop.portal.Desktop \
    --object-path /org/freedesktop/portal/desktop
  → node /org/freedesktop/portal/desktop { ... }   (rc=0)
```

ImageMagick 7.1.2-18; `scripts/kaizen-desktop` invoca
`import -window root "$out" 2>/dev/null` (línea 22), por lo que `capture`
hereda el rc=1 y registra «captura falló» sin artefacto. El error de `xwd`
confirma el `BadMatch` en `X_GetImage` (opcode 73) reportado en el outbox. El
portal `org.freedesktop.portal.Desktop` responde en el bus de sesión: existe
una alternativa compatible con Wayland, **no autorizada todavía**.

Fuentes verificadas (`.kaizen/org/knowledge/SOURCES.md`, corte 2026-11-21):

| source_id | Documento | Ancla | Estado |
| --- | --- | --- | --- |
| ISO-001 | ISO/IEC 27001:2022 | A.5 / A.8 — aislamiento y propiedad | verified |
| NIST-001 | NIST CSF 2.0 | GOVERN / PROTECT — gobernanza de procesos | verified |
| AICPA-001 | AICPA TSC 2017 / SOC 2 | CC — integridad y trazabilidad de cambios | verified |
| OWASP-001 | OWASP ASVS 4.0 | V1 — compuerta por capacidad | verified |
| PA-001 | Ley 81/2019 (Gaceta 28743-A) | Protección de datos personales | verified |
| PA-006 | Ley 478/2025 | Ciberdelincuencia / manejo de credenciales | verified |

Documentación interna de apoyo (no `source_id`): `ADR-0018`,
`COMPUTER-USE.md` y el propio outbox; se citan como evidencia documental, no
como fundamento normativo.

**Impacto.** Sin orden de proceso: la tarea permanece sin dueño, no hay ack y
`computer-use` sigue incumpliendo su bucle capturar→analizar→actuar→recapturar.
Con el orden propuesto: dueño asignado, evidencia trazable, veto de `security`
preservado y una decisión humana lista, sin tocar rutas protegidas.

## 4. Opciones

1. **Cambiar el backend a `org.freedesktop.portal.Screenshot` y parchear
   `scripts/kaizen-desktop` desde esta sesión** — RECHAZADA: `scripts/kaizen*`
   es ruta protegida (L-4), el proceso `computer_use` exige humano **A** y veto
   de `security` (ADR-0018), `computer-operator` está `paused`, y mi autoridad
   es `execute: false`. Además S-9 exige revisión de cualquier dependencia.
2. **Ordenar proceso + asignar dueño + verificar fuentes + handoff con
   `expects_ack` + escalar a El Presidente** — SELECCIONADA: reversible, dentro
   de `resource`, preserva el veto y deja el fondo técnico para su dueño con
   gobernanza explícita.

## 5. Decisión de proceso

- La tarea queda asignada a `computer-operator` con plazo
  **2026-11-25T18:00Z** y `security` como retador obligatorio.
- Se emite handoff `H-17953981570000000011` (gerente → `computer-operator`),
  canal `direct`, `intent: handoff`, `expects_ack: true`, `status: open`.
- **El ack NO se fabrica**: está pendiente y se registra como tal (K-10). El
  facilitador debe hacerlo llegar al destinatario; la etapa no avanza sin él
  (COMUNICACION.md §2, KSW_ACK_REQUIRED).
- Esta decisión queda `proposed` hasta `kaizen-team verify` en verde. `verify`
  en verde valida **fuentes**, no levanta el veto ni autoriza el cambio.
- La etapa del proyecto permanece en `review`: sigue abierto el BLOCK de
  DEC-001 y ahora también un acuse pendiente. No se ejecuta `advance`.

## 6. Criterio normativo, legal y financiero

- **Normativo/legal:** PA-001 y PA-006 sustentan la regla dura de no capturar
  credenciales ni datos personales (COMPUTER-USE.md §3, ADR-0018 §Límites).
  Cualquier backend nuevo debe preservar esa regla y el registro sin secretos
  en `desktop.log`. Los dictámenes de `cumplimiento-panama` y
  `legal-corporativo` siguen siendo borradores hasta firma humana (ADR-0029).
- **Financiero:** no hay decisión monetaria, gasto, precio ni pago en este
  ordenamiento → **no se dispara el veto de `finanzas-panamas`**; se cumple el
  KPI «0 decisiones financieras sin criterio de finanzas/cumplimiento» por
  no aplicabilidad, con `finanzas-panamas` y `cumplimiento-panama` en el board.
  El eventual coste de una dependencia de portal se revisará con S-9 antes de
  cualquier adopción.
- **Finanzas activas:** el ledger local sigue operativo; esta decisión no lo
  modifica ni lo bloquea.

## 7. Incertidumbre, vetos y escalado

- No se afirma que la captura funcione: `import` y `xwd` fallan con rc=1 en
  esta sesión. El portal responde en D-Bus, pero **no se probó** una captura
  real porque eso exigiría autorización humana del proceso `computer_use`.
- No se parchea `scripts/kaizen-desktop`: ruta protegida (L-4).
- No se activa `computer-operator` ni se fija `KO_DESKTOP_ENABLED`: humano **A**.
- Conflicto de autoridad ya registrado en DEC-001 §7 y NH-DE-001:
  `governance.json` prohíbe push/PR al gerente; el prompt de la tarea lo
  autoriza en `kaizen/*`. Aplico K-10: **commit local en rama `kaizen/*`, sin
  push ni PR**, y escalo la decisión a El Presidente.
- Handoff con ack pendiente: se reporta, no se simula.

## 8. Pregunta concreta a El Presidente

¿Autoriza (a) abrir un ADR para sustituir el backend de captura por
`org.freedesktop.portal.Screenshot` (o sesión X11 real), con `security` como
veto y rollback documentado, y (b) activar `computer-operator` bajo el proceso
`computer_use` una vez aprobado el ADR? Opción recomendada: **sí a (a)**,
plazo 2026-11-25T18:00Z; **(b) solo después** de verificar una captura real
sin datos sensibles. ¿Quién ejecuta el push/PR dado el conflicto entre
`governance.json` y el prompt de la tarea?
