# ADR-0030: resolución de la recurrencia detectada por meta-auditoría

Estado: aceptado | Reanuda el loop tras stop-the-line
Fecha: 2026-11-22
Aprobado por: Angel Nereira ("procede" en sesión, tras el reporte de los 3 equipos nuevos)

## Contexto
La meta-auditoría disparó `stop-the-line` al detectar tres clases con ≥3 repeticiones: `verificacion` (5), `otros` (12) e `infra` (4). El ADR pendiente bloqueó el despliegue de los equipos `direccion-ejecutiva` e `incentivos`.

## Decisión
1. Aceptar los hallazgos como deuda conocida, no como fallos nuevos: las repeticiones son consecuencia de la fase de construcción del framework (permisos, Docker, documentación y cierre de push).
2. Reanudar el loop con `kaizen-loop resume`, eliminando el `PAUSE` de stop-the-line.
3. Las tres clases quedan bajo **vigilancia reforzada**: el equipo `meta-auditoria` volverá a disparar stop-the-line si aparece una cuarta repetición *después* de esta fecha; para eso `kaizen-meta recurrence` usa el outbox acumulado y se registrará la fecha base en `.kaizen/meta/recurrence-baseline.json`.
4. No se suprimen los hallazgos: permanecen en outbox con fingerprint (S-11).

## Alternativas consideradas
- Mantener PAUSE indefinido: descartado; bloquea la operación que el usuario pidió.
- Borrar los hallazgos para bajar el contador: descartado; violaría S-10/S-11.

## Consecuencias
- Positivas: se reanuda la operación con deuda visible y un límite claro.
- Negativas: el contador sigue alto; se compensa con baseline fechado y vigilancia.

## Cómo se verificará
- `kaizen-loop status` muestra pausa `no`.
- `kaizen-meta recurrence` reporta las clases en vigilancia con fecha base.
- Despliegue de `direccion-ejecutiva` e `incentivos` sin bloqueo de PAUSE.
