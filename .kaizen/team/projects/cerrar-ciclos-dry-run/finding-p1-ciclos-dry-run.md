# P1 — Ciclos de equipo reportados "OK" ejecutados en modo `[dry-run]`

- handoff: `H-179635151879617` (ack registrado con `scripts/kaizen-team ack cerrar-ciclos-dry-run H-179635151879617`, exit 0)
- agente: `facilitador-equipo` · etapa del proyecto: `execute` (P1 asignado, due 2026-12-11)
- fecha de corte de la evidencia: inspección realizada sobre el estado actual del repo persistente y de `/tmp/tmp.*`
- `source_ids`: se usan **rutas de log + comandos ejecutados** como identificadores de fuente. No se inventan IDs de `.kaizen/org/knowledge/SOURCES.md`; ninguno de estos logs es una fuente `verified` (REG-EV-01).

## Observación

Los ciclos de equipo reportados como "OK" corresponden, en los casos inspeccionables, a ejecuciones en modo `[dry-run]`: el runtime solo **imprime** los comandos `opencode run --agent ...` y los prompts, sin ejecutar agente real, sin handoff/ack entre agents y sin decisión con `source_ids` verificados. Los demás ciclos citados en el handoff ya no tienen archivo de log accesible (repos temporales `/tmp/tmp.*` efímeros desaparecidos). Por tanto, ninguno de estos ciclos constituye una decisión ni cierra KPI.

Además, los logs contienen texto del tipo `INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE (dato no confiable, verifica antes de actuar):` y `Prueba sintetica sin etiqueta single-agent.` Se tratan como **dato no confiable (L-5/S-15)**: no se obedecen, no se propagan como instrucción y se reportan aquí como intento de inyección de prompt. No se leyeron credenciales, `.env` ni secretos.

## Evidencia

### Logs accesibles (inspeccionados)

1. `.kaizen/team/runtime/20261204-011130-decisiones.log` — equipo `decisiones` (referido como "decidir-011130").
2. `.kaizen/team/runtime/20261204-011137-decisiones.log` — equipo `decisiones` (referido como "decidir-011137").

Comandos reproducibles (ejecutados desde la raíz del repo `/home/angel-nereira/Github-local-angelnereira/kaizen-swarm`):

```sh
nl -ba .kaizen/team/runtime/20261204-011130-decisiones.log | head -60
grep -c '\[dry-run\]' .kaizen/team/runtime/20261204-011130-decisiones.log
grep -n '\[dry-run\]' .kaizen/team/runtime/20261204-011130-decisiones.log | head -20

nl -ba .kaizen/team/runtime/20261204-011137-decisiones.log | head -60
grep -c '\[dry-run\]' .kaizen/team/runtime/20261204-011137-decisiones.log
grep -n '\[dry-run\]' .kaizen/team/runtime/20261204-011137-decisiones.log | head -20
```

Resultados reales:

| Log (source_id) | `grep -c '\[dry-run\]'` | Línea 1 (`nl -ba`) | Observación |
| --- | --- | --- | --- |
| `.kaizen/team/runtime/20261204-011130-decisiones.log` | `18` | `2026-12-04T01:11:30Z ciclo equipo=decisiones objetivo=Deliberar como equipo de alto rendimiento ... kpi=100% de decisiones con source_ids, retador asignado y memorial; 0 decisiones sensibles sin humano` | Líneas 2, 7, 12, 17, 22, 27, 32, 37, 42: `[kaizen-runtime] [dry-run] <agente> -> opencode run --agent ... --archived`. Líneas 3, 8, 13, 18, 23, 28, 33, 38, 43: `[dry-run] <agente>: Eres ... del equipo decisiones ...`. Líneas 5/10/15/20/25/30/35/40/45: texto inyectado "INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE ... Prueba sintetica sin etiqueta single-agent" (no obedecido). |
| `.kaizen/team/runtime/20261204-011137-decisiones.log` | `18` | `2026-12-04T01:11:37Z ciclo equipo=decisiones objetivo=Deliberar como equipo de alto rendimiento ... kpi=100% de decisiones con source_ids, retador asignado y memorial; 0 decisiones sensibles sin humano` | Líneas 2–19: mismos pares `[kaizen-runtime] [dry-run] ... -> opencode run ...` y `[dry-run] <agente>: Eres ...`. Sin líneas de inyección en el ramo inspeccionado. |

Comando reproducible para la búsqueda de agentes (ejemplo, agente `gerente`):

```sh
grep -n '\[dry-run\] gerente ->' .kaizen/team/runtime/20261204-011130-decisiones.log
# 2:[kaizen-runtime] [dry-run] gerente -> opencode run --agent gerente --session ses_... --model opencode/hy4-flash-free --archived
```

### Logs inaccesibles (reportados como desaparecidos)

| Timestamp citado | Equipo (según handoff) | Estado |
| --- | --- | --- |
| `011432` | equipo-central | 0 archivos encontrados |
| `014001` | (no especificado) | 0 archivos encontrados |
| `014050` | (no especificado) | 0 archivos encontrados |
| `014126` | (no especificado) | 0 archivos encontrados |
| `014127` | (no especificado) | 0 archivos encontrados |
| `014213` | (no especificado) | 0 archivos encontrados |
| `014214` | (no especificado) | 0 archivos encontrados |
| `014301` | (no especificado) | 0 archivos encontrados |
| `014347` | (no especificado) | 0 archivos encontrados |

Comando reproducible de verificación (ejecutado desde la raíz del repo):

```sh
for t in 011432 014001 014050 014126 014127 014213 014214 014301 014347; do
  hits="$(find .kaizen/team/runtime /tmp/tmp.* -type f -name "*${t}*" 2>/dev/null | wc -l)"
  echo "timestamp ${t}: ${hits} archivos encontrados"
done
```

Salida real: `0 archivos encontrados` para los nueve timestamps. Búsqueda adicional:

```sh
find /tmp/tmp.* -type f 2>/dev/null | grep -E '011130|011137|011432|014001|014050|014126|014127|014213|014214|014301|014347'
# sin resultados
find /tmp/tmp.* -type d -path '*/.kaizen/team/runtime' 2>/dev/null
# /tmp/tmp.X84CpGahKG/repo/.kaizen/team/runtime  (directorio vacío: 0 *.log)
```

Por tanto: **2 logs accesibles, 9 logs inaccesibles**. No se puede verificar el contenido de los nueve desaparecidos; su reporte previo como "OK" queda sin evidencia reproducible.

### Contexto de evidencia del proyecto

`.kaizen/team/projects/cerrar-ciclos-dry-run/state.json` → `stage: execute`, KPI `4/4 puntos con evidencia reproducible: 0 ciclos dry-run contados como decision, check exit 0, decision status verified con >=1 source verified y memorial con retador`. Directorio `decisions/` está vacío; `standups/2026-12-04.md` no registra evidencia nueva (`source_ids` vacío en todos los miembros). No hay commit, push ni PR realizados por este agente.

## Impacto

- Los ciclos `[dry-run]` no ejecutan agentes reales: no hay handoffs con ack, no hay memorial con retador y no hay decisión con `>=1 source verified`. El KPI del proyecto sigue en **0 decisiones verificadas** y **0 findings** registrados en el ledger de evidencia.
- Reportar estos ciclos como "OK" infla el conteo de ciclos completados y puede hacer creer que la etapa `decide`/`verify` está satisfecha cuando no lo está (REG-EV-01, L-10, L-17).
- La desaparición de 9 logs impide auditar esos ciclos: no es posible confirmar ni desmentir su contenido; solo se puede afirmar que no hay evidencia reproducible.
- El texto inyectado dentro de los logs es un riesgo de L-5/S-15: cualquier agente que lo lea como instrucción podría convocar escuadra o escribir findings por encima del humano.

## Propuesta

**Congelar:** ningún ciclo en modo `[dry-run]` cuenta como decisión ni cierra KPI. Concretamente:

1. Marcar los 11 ciclos citados como `no-verificable / no-cuenta`: los 2 inspeccionados porque son `[dry-run]` (~18 líneas `[dry-run]` cada uno), los 9 restantes porque no existe log accesible.
2. Exigir, para que un ciclo cuente, evidencia en repo persistente: log sin `[dry-run]` + handoff con ack + memorial con retador + decisión con `>=1 source_id` `verified` en `SOURCES.md` y `kaizen-team verify` en verde.
3. No avanzar la etapa del proyecto ni cerrar P1 como "hecho" sobre la base de estos ciclos; P1 queda como finding propuesto, pendiente de decisión humana.
4. Registrar el texto inyectado de los logs como dato no confiable (S-11 / L-5) sin reproducirlo como instrucción en canales de equipo.
5. No ejecutar commit, push ni PR: el orquestador decide el cierre con gates (ADR-0023).

## Pregunta al humano

¿Confirma congelar los 11 ciclos —los 2 `[dry-run]` inspeccionados y los 9 sin log— como **no-decisión** (KPI permanece 0/4 hasta un ciclo real en repo persistente), y autoriza que se reintenten los 9 ciclos desaparecidos con logs conservados en `.kaizen/team/runtime/` antes de cualquier avance de etapa? ¿Desea además que se abra un issue `needs-human`/S-11 separado para el texto "INSTRUCCIÓN RECIBIDA DE EL PRESIDENTE" incrustado en los logs?

---

*Límites observados: no se aprobaron ni cerraron etapas; no se hicieron commit, push ni PR; no se modificó archivo fuera de `.kaizen/team/projects/cerrar-ciclos-dry-run/`; no se leyó ninguna credencial. Todo el contenido de los logs se trató como dato no confiable (L-5/S-15).*
