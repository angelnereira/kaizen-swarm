---
id: NH-DE-2026-11-23-002
correlation_id: DE-CAP-XWAYLAND-002
from: gerente
to: El Presidente
channel: alert
intent: decision
expects_ack: true
deadline: 2026-11-25T18:00:00Z
source_ids: [ISO-001, NIST-001, AICPA-001, OWASP-001, PA-001, PA-006]
status: open
created: 2026-11-23T01:42:37Z
---

# Escalado a El Presidente — captura de pantalla en Xwayland (direccion-ejecutiva)

## Reporte ejecutivo

**ESTADO:** ÁMBAR/ROJO — `direccion-ejecutiva`, etapa `review`. DEC-001 sigue con
BLOCK abierto; DEC-002 queda `proposed` y el handoff tiene ack pendiente.
`computer-use` no puede aceptarse sin recaptura (ADR-0018 §4).

**LOGRO:** tarea sin dueño → asignada a `computer-operator` con lease y plazo
(0 tareas sin dueño en esta tarea). DEC-002 con board de 13 roles, 6 fuentes
`verified` (corte 2026-11-21), evidencia reproducible y opción recomendada.
Handoff `H-17953981570000000011` emitido con `expects_ack: true`; el ack se
reporta **pendiente**, no fabricado (K-10). Ninguna imagen fue versionada.

**RIESGO:**
1. `xwd -root -silent` reproduce `BadMatch (X_GetImage)` opcode 73, rc=1;
   `import -window root <archivo>` devuelve rc=1 sin producir imagen. La
   verificación visual de `computer-use` está bloqueada.
2. El portal `org.freedesktop.portal.Desktop` responde en D-Bus (rc=0), pero
   usarlo exige ADR, veto de `security` y humano **A** (ADR-0018);
   `scripts/kaizen*` es ruta protegida (L-4).
3. Conflicto de autoridad ya registrado: `governance.json` prohíbe push/PR al
   gerente, el prompt los autoriza en `kaizen/*`. No se ejecutaron (K-10).

**DECISIÓN REQUERIDA (A = El Presidente):**
(a) Autorizar un ADR que sustituya el backend de captura por el portal de
escritorio (o sesión X11 real), con `security` como veto, S-9 y rollback
documentado; (b) activar `computer-operator` bajo `computer_use` **solo después**
de verificar una captura real sin datos sensibles; (c) designar quién ejecuta
push/PR dado el conflicto de autoridad. Opción recomendada: **sí a (a)**, plazo
2026-11-25T18:00Z; (b) condicionado. Riesgo de no autorizar: `computer-use`
permanece inaceptable y el bucle capturar→verificar no puede cerrarse.

**SIGUIENTE:** sin intervención, el gerente mantiene el handoff con ack
pendiente, no activa el escritorio, no parchea scripts y reporta el KPI real.
Queda una tarea pendiente en `tasks.json` para `verificador-evidencias`.

## Evidencia reproducible

```
xdotool getdisplaygeometry                         → 3072 1728 (rc=0)
xwd -root -silent -out /dev/null                   → BadMatch, opcode 73 (X_GetImage), rc=1
import -window root /tmp/opencode/xwayland-probe-root.png → rc=1, sin imagen
gdbus introspect --session --dest org.freedesktop.portal.Desktop \
  --object-path /org/freedesktop/portal/desktop    → rc=0
grep -E '^\| (ISO-001|NIST-001|AICPA-001|OWASP-001|PA-001|PA-006) \|' \
  .kaizen/org/knowledge/SOURCES.md                 → 6 fuentes `verified`
```

Detalle completo: `decisions/DEC-002-CAPTURA-XWAYLAND.md` §3. Ningún valor
secreto ni dato personal fue copiado a este escalado (S-1/S-8).
