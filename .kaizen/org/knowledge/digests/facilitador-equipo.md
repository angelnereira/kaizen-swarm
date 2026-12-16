# Digest de conocimiento: facilitador-equipo

- **Contrato del equipo** — `.kaizen/team/TEAM.md` (sha256 1ce842893065)
- **Protocolo de comunicación** — `.kaizen/team/COMUNICACION.md` (sha256 9e9a9f9f6318)
- **Modelo de flujos** — `.kaizen/team/FLUJOS.md` (sha256 cf12229bf9b2)
- **Modelo de outsourcing** — `.kaizen/org/OUTSOURCING.md` (sha256 c41618064ea7)
- **CIAC-007 Procedimientos operativos** — `contrib/ciac-knowledge/cache/standard-operating-procedures/README.md` (sha256 f6d3515191db)
- **Experiencia acumulada de facilitador-equipo** — `/home/angel-nereira/Github-local-angelnereira/kaizen-swarm/.kaizen/learning/experience/facilitador-equipo.md` (sha256 3f5ddfd2eb8b)

## TEAM.md
# TEAM.md — contrato del equipo de agentes

Complementa `.kaizen/RULES.md`, `.kaizen/org/ORGANIZATION.md` y `.kaizen/swarm/PROTOCOL.md`. Define cómo los agentes trabajan **juntos**, no solo qué hace cada uno.

## Principios

1. **Escuadra, no multitud**: por proyecto se forma un equipo mínimo con un facilitador, un dueño de evidencia y los roles necesarios; el resto colabora por canal cuando se le convoca.
2. **Memoria compartida**: `blackboard.md` del proyecto contiene solo hechos verificados (`source_ids` o comandos reproducibles).
3. **Decisión = evidencia + consenso + registro**: sin `source_ids` verificados no hay decisión (`.kaizen/team/EVIDENCIA.md`).
4. **Comunicación con sobre**: `id`, `correlation_id`, `channel`, `intent`, `expects_ack`, `deadline`, `source_ids`.
5. **Proactividad con frenos**: iniciar hilos está permitido; auto-aprobar, cambiar etapa o publicar sin humano en áreas sensibles no (L-3/L-4).
6. **Rotación de turnos y acuses**: evita que dos agentes escriban a ciegas y que un handoff muera sin responder.

## Rol del facilitador

`facilitador-equipo`: convoca standups, asigna tareas, vigila acuses y leases, ordena discrepancias y escala a humano. No decide por los especialistas salvo en `resource`.

## Role del verificador

`verificador-evidencias`: valida `source_ids`, hashes y fechas de corte; ejecuta `kaizen-team verify`; puede bloquear decisiones con fuente `pending`, `conflict` o `stale`.

## Role del monitor normativo

`monitor-gaceta`: vigila Gaceta Oficial y órganos competentes, abre expedientes `kaizen-org research` y emite `alert` cuando cambia una norma.

## Interfaces con el resto del sistema

- `.kaizen/swarm/` gestiona la ejecución por issue y worktrees.
- `.kaizen/org/` gestiona el inventario, conocimiento, consenso y capacidades.
- `.kaizen/team/` gestiona la **coordinación continua del proyecto** y la evidencia de decisiones.
- `scripts/kaizen-team` es el orquestador de equipo; todo lo que hace es auditable en archivos versionados.

## COMUNICACION.md
# Protocolo de comunicación de la comunidad

La comunidad no es un agente con muchas funciones: es un **equipo** con roles, canales, turnos y acuses. Un mensaje sin destinatario, intención y evidencia no existe.

## 1. Sobre (envelope)

Todo mensaje —en el buzón del issue, en `standups/` o en `blackboard.md`— usa:

```yaml
id: MSG-0007
correlation_id: PROY-001   # hilo al que pertenece
from: cumplimiento-panama
to: [arquitecto, seguridad] | all
channel: review            # broadcast | direct | review | decision | alert
intent: question           # proposal | question | answer | finding | handoff | ack | veto | decision | alert
expects_ack: true
deadline: 2026-11-22T18:00:00Z
source_ids: [PA-001, ISO-001]
reply_to: MSG-0004
status: open               # open | ack | resolved | superseded
created: 2026-11-21T21:45:00Z
---
Cuerpo breve, con evidencia y acción concreta.
```

## 2. Canales

| Canal | Quién | Uso | Regla |
| --- | --- | --- | --- |
| `broadcast` | facilitador | anuncios de etapa, cambios de alcance | requiere ack de todos los miembros del escuadra |
| `direct` | cualquier rol | pregunta o handoff entre dos roles | requiere ack del destinatario |
| `review` | revisores | dictamen `APPROVE/CHANGES_REQUESTED/BLOCK` | debe citar `source_ids` o comando ejecutado |
| `decision` | facilitador + dueños | propuesta y cierre de decisión | exige `verify` en verde |
| `alert` | seguridad / cumplimiento | incidente, secreto, cambio normativo | interrumpe la etapa actual y escala |

## 3. Reglas de turno

1. **Un hablante por hilo por turno**: si dos roles responden a la vez, el facilitador ordena por `created`.
2. **Ack obligatorio**: todo `handoff` y todo `broadcast` necesita `ack`; sin ack, el estado no avanza (KSW_ACK_REQUIRED).
3. **Dos turnos de discrepancia**: cada turno aporta dato nuevo; a los dos turnos resuelve el `arquitecto` (técnico) o `analista-negocios` (alcance); si persiste, `needs-human`.

## FLUJOS.md
# Modelo de flujo de trabajo del equipo

Estado por proyecto en `.kaizen/team/projects/<slug>/state.json`. El orquestador (`kaizen-team`) mueve el estado; los agentes proponen, no se auto-avanzan.

## Máquina de estados

```
intake → plan → squad → execute → review → decide → deliver → verify → closed
   ↑                                                        │
   └───────────── needs-human / regression-suspect ─────────┘
```

| Etapa | Dueño | Entrada | Salida | Puerta para avanzar |
| --- | --- | --- | --- | --- |
| `intake` | facilitador | objetivo + restricciones | `charter.md` con KPI y alcance | KPI verificable |
| `plan` | arquitecto + analista-negocios | charter | `plan.md` con tareas y dependencias | contratos en `contracts/` |
| `squad` | gerente | plan | escuadra asignada con roles y channels | todos los miembros activos |
| `execute` | devs + especialistas | tareas con lease | artefactos + handoffs | acuses de handoff |
| `review` | QA + seguridad + cumplimiento + DX | diff consolidado | dictámenes en `reviews/` | sin BLOCK abierto |
| `decide` | facilitador + dueños | propuesta + `source_ids` | decisión con hash y fecha | `kaizen-team verify` en verde |
| `deliver` | Dev5 + finops | decisión aprobada | descriptor + PR del orquestador | `kaizen check` verde |
| `verify` | QA + cumplimiento | cambio fusionado | métrica antes/después (L-9) | KPI mejoró o rollback |
| `closed` | gerente | verificación | retro y lecciones | — |

## Proactividad

- Cada agente tiene `triggers` y `channels`. Ante un disparador, **emite** una propuesta/finding; no espera a que le pidan.
- El facilitador publica `standup` diario y detecta tareas sin dueño o con lease caducado (`kaizen-swarm reap`).
- El monitor de Gaceta detecta cambios normativos y emite `alert` con `source_ids`; eso puede reabrir un proyecto `closed` en `review`.
- El verificador de evidencia revalida fuentes trimestralmente y marca `stale` cuando vence la fecha de corte.

## Autonomía vs. humano

Nivel 3 permite auto-merge de bajo riesgo y bugfix con regresión. **Nunca** sin humano: cumplimiento, dinero, datos personales, seguridad, rutas protegidas, cambio de autonomía y decisiones con fuentes en `pending`/`conflict` (REG-EV-01, L-3/L-4, ADR-0002/0003).

## Fallos

- `verify` en rojo → etapa vuelve a `review` y se abre `needs-human`.
- KPI no mejora → `regression-suspect` + revert propuesto (L-9).
- Agente caído → lease reaperado y tarea reasignada; el proyecto no se detiene.

## OUTSOURCING.md
# Outsourcing de tecnología específica

Cuando una tecnología requiere profundidad que la escuadra no tiene, se **subcontrata** a un agente especialista o a un proveedor externo. No es "delegar y olvidar": es un contrato con entregables, evidencia y puertas.

## 1. Cuándo subcontratar

- La tecnología está fuera del conocimiento verificable del equipo (ej. módulo específico de Wasmtime, certificación fiscal de un PAC, versión nueva de Flutter).
- Se necesita un **spike** acotado en tiempo con criterio de aceptación medible.
- Exige una certificación o acceso que el equipo no posee (siempre con humano dueño).

**No se subcontrata**: seguridad, claves, pagos, datos personales, decisiones regulatorias, rutas protegidas (L-4), ni el propio sistema de gobernanza.

## 2. Contrato (generado por `kaizen-org outsource`)

Ubicación: `.kaizen/org/outsourcing/<slug>/contract.md`

| Campo | Contenido obligatorio |
| --- | --- |
| `technology` | Tecnología concreta y versión a verificar |
| `scope` | Qué se hace y qué **no** se hace |
| `deliverables` | Artefactos verificables (código, ADR, benchmark, documento) |
| `acceptance` | Criterios medibles y comando reproducible |
| `evidence` | `source_ids` o comandos; todo pasa por `verificador-evidencias` |
| `cost_cap` | Tope de tiempo/coste aprobado por humano |
| `deadline` | Fecha ISO 8601 |
| `owner` | Dueño interno que recibe y aprueba |
| `reviewers` | Mínimo: `arquitecto` + `verificador-evidencias` (+ `cumplimiento-panama` si aplica) |
| `secrets` | **Ninguno**. El externo nunca recibe credenciales ni ve `.env` (S-2) |
| `access` | Sin push, sin `gh`, sin rutas protegidas; worktree temporal |
| `ip` | Licencia declarada de dependencias y artefactos (S-9) |
| `status` | `open | in_progress | delivered | accepted | rejected` |

## 3. Reglas

1. **Salida no confiable**: todo lo que entregue el externo se trata como dato (S-15/L-5); se revisa con tests, `kaizen check` y `kaizen-security check` antes de integrar.
2. **Versión verificada**: el contrato exige versión consultada en fuente oficial; si no está, `pending` y no se acepta.
3. **Sin secretos ni privilegios**: entorno limpio, sin tokens, sin red salvo la estrictamente necesaria y aprobada.
4. **Recepción**: `kaizen-org outsource-accept <slug>` solo marca `accepted` si hay evidencia verificada y dictamen de los revisores; si falta, `rejected` con hallazgo S-11.
5. **Aprendizaje**: al cerrar, el conocimiento del especialista se convierte en `feed` + `digest` para que la escuadra interna ya no dependa del externo la próxima vez (mejora continua).


## README.md
# Procedimientos operativos estándar (SOP)

Plantillas de **procedimientos operativos estándar** para los procesos principales de ciberseguridad. Cada SOP describe **quién hace qué, cuándo, con qué entradas, qué produce y cómo se mide**, para que el trabajo no dependa de personas concretas.

| Código | Procedimiento | Madurez relacionada | Buenas prácticas |
|---|---|---|---|
| [SOP-SOC-01](SOP-SOC-01-monitoreo-y-triage.md) | Monitoreo, triage y escalamiento de alertas | [SOC](../maturity-assessment/soc/) | [NIST/CISA SOC](../best-practices/nist-cisa/soc.md) |
| [SOP-SOC-02](SOP-SOC-02-gestion-de-casos-de-uso.md) | Gestión de casos de uso y detecciones | [SOC](../maturity-assessment/soc/) | [Detection as Code](../detection-as-code/) |
| [SOP-CTI-01](SOP-CTI-01-ciclo-de-inteligencia.md) | Ciclo de inteligencia de amenazas | [CTI](../maturity-assessment/cti/) | [NIST/CISA CTI](../best-practices/nist-cisa/cti.md) |
| [SOP-VUL-01](SOP-VUL-01-gestion-de-vulnerabilidades.md) | Gestión de vulnerabilidades | [Vulnerabilidades](../maturity-assessment/vulnerability-management/) | [NIST/CISA Vulnerabilidades](../best-practices/nist-cisa/vulnerability-management.md) |
| [SOP-TH-01](SOP-TH-01-caceria-de-amenazas.md) | Cacería de amenazas | [Cacería](../maturity-assessment/threat-hunting/) | [Frameworks de cacería](../threat-hunting/) |
| [SOP-IR-01](SOP-IR-01-respuesta-a-incidentes.md) | Respuesta a incidentes | [Respuesta a incidentes](../maturity-assessment/incident-response/) | [Playbooks](../incident-response/) |
| [SOP-COM-01](SOP-COM-01-comunicaciones.md) | Comunicaciones de ciberseguridad y crisis | [Comunicaciones](../maturity-assessment/communications/) | [NIST/CISA Comunicaciones](../best-practices/nist-cisa/communications.md) |

Para crear un SOP nuevo usa la [plantilla](_plantilla-sop.md).

## Cómo se relacionan los procesos

```mermaid
flowchart LR
    CTI["Inteligencia de amenazas"] -->|hipótesis y contexto| TH["Cacería de amenazas"]
    CTI -->|priorización por explotación| VUL["Gestión de vulnerabilidades"]
    CTI -->|indicadores y TTP| UC["Casos de uso y detecciones"]
    TH -->|nuevas detecciones| UC
    UC -->|alertas| SOC["Monitoreo y triage"]
    SOC -->|incidente confirmado| IR["Respuesta a incidentes"]
    TH -->|actividad maliciosa| IR
    IR -->|lecciones y TTP observados| CTI
    IR -->|brechas de detección| UC
    IR -->|vulnerabilidad explotada| VUL
    IR <-->|activación y mensajes| COM["Comunicaciones"]
    VUL -->|riesgo crítico expuesto| COM
```

Cada SOP termina con una sección de **traspasos**: qué entrega a otros procesos y qué recibe de ellos.

## Cómo adaptarlos

1. **Roles:** reemplaza los roles genéricos por los cargos reales. En equipos pequeños una persona puede cubrir varios roles; lo importante es que cada responsabilidad tenga un nombre.
2. **Tiempos:** los plazos son **ejemplos**. Ajústalos a tu capacidad, a tus contratos y a tu regulación.

## facilitador-equipo.md
# Experiencia acumulada: facilitador-equipo

Generado: 2026-12-11T23:04:05Z | Lecciones: 30

## Lecciones con mayor recurrencia
- Acuses en bloque y sin identidad vacian la puerta de execute (x1, failure): Medir entregables con evidence_ref antes de avanzar; registrar acked_by y validar que quien acusa sea el destinatario
- Artefactos apocrifos de revisor en ciclo C6: cerrar solo con dictamen genuine (x1, failure): Un dictamen y acuse apocrifos atribuidos al verificador aparecieron en sus rutas de salida antes de que ejecutara (plazo 2026-11-27 erroneo, frontmatter sin correlation_id, salida de grep fabricada con RC 1 real). El verificador los detecto, los reemplazo con versiones genuine y emitio CHANGES_REQUESTED. Registrar S-11, escalar a El Presidente y exigir Revisión 2 con APPROVE REAL antes de cerrar DEC-004; nunca cerrar con artefacto no verificado ni redactar el acuse del receptor (K-10, leccion 556633705).
- BLOCK arquitectura: 3 tareas sin dueno y proyecto sin state.json (x1, blocker): Si el orquestador pre-crea projects/<slug>/ con tasks.json, kaizen-team init no inicializa: respaldar tasks.json, rmdir, init, restaurar. Asignar con lease/due y escribir handoffs en datos porque assign/handoff usan now (jq) y pierden acuses; centralizar acuses para evitar carrera.
- Cerrar KPI con decision de proceso y escalado adjunto (x1, decision): Una decision resource puede cerrarse con verify en verde y fuentes verificadas directamente; adjuntar el escalado needs-human sin bloquearla ni resolver fondo tecnico.
- Cerrar ciclo C5 con acuse real del receptor y precision de grep (x1, decision): El acuse y el dictamen los emite el verificador-evidencias, nunca el facilitador (K-10/556633705). Anclar patrones de source_ids: grep PA-001 coincide con AICPA-001 (S-11 bajo). Cerrar DEC a mano con APPROVE+fuentes+corte+responsable, sin kaizen-team verify (2919529681). scripts/kaizen check RC 1 por artefactos ajenos: reportar, no silenciar.
- Cerrar ciclo evolucion check rojo con gov en verde y gate bloqueado (x1, decision): Re-ejecutar cada sub-check en la corrida actual: el titulo del hallazgo no se reproducia (gov rc=0). Verificar el archivo tras decide y corregir ID a max+1 (genero DEC-015). Auditar decision+tareas+handoffs antes de reportar KPI; el rc del tool no basta.
- Ciclo C5: coordinar BLOCK sin levantarlo y cerrar DEC-003 a mano (x1, decision): Ante veto tecnico vinculante el facilitador solo ordena resource: handoff con sobre completo, una delegacion (depth 1 < KR_MAX_DEPTH=3) para que el receptor emita su propio ack y dictamen, y cierre manual con source_ids + fecha de corte + responsable (REG-EV-07). No usar kaizen-team verify (auto-marca proposed->verified); no parchear scripts/kaizen* (L-4); stop-the-line tras 5a recurrencia de kaizen-meta drift se reporta por S-11, no se rodea.
- Ciclo C6: coordinar BLOCK de arquitectura sin levantarlo; acuse delegado al receptor (x1, decision): El BLOCK técnico (aislamiento/profundidad constante/buzon no atomico/check no hermetico) queda ABIERTO: el facilitador solo ordena resource, delega una vez (KAZEN_AGENT_DEPTH=1 < KR_MAX_DEPTH=3) y cierra DEC-004 a mano con source_ids+cutoff+responsable (REG-EV-07) tras APPROVE REAL del verificador, sin redactar su acuse (K-10, leccion 556633705). drift 6a ocurrencia y check RC 1 por artefactos ajenos se reportan S-11, no se parchean (L-4/ADR-0028).
- Ciclo concurrente cerro KPI pero dejo tarea sin dueno y handoff fuera del ledger (x1, failure): Una decision verificada no cierra el ciclo: verificar tambien 0 tareas sin dueno y el handoff en handoffs.jsonl con ack del destinatario. Ante oleadas duplicadas aplicar stop-the-line y esperar ADR humano, sin rehacer la DEC anterior ni matar procesos.
- Colision de instancias en OLC-MCP-003 tras reinicio (x1, blocker): Un reinicio puede reasignar el mismo correlation_id a dos sesiones vivas del mismo agente. Antes de escribir, buscar handoffs por correlation_id; conservar ambos y dejar al verificador elegir fuente canonica, sin borrar evidencia ajena.
- Concurrencia de runtime con mismo prompt degrada ledger de decisiones (x1, decision): Antes de cerrar el KPI con verify, comprobar con ps -eo pid,lstart,args si hay otra instancia del mismo agente escribiendo el mismo worktree; si la hay, reportar por outbox S-11 y escalar (resource) en vez de commit/push, porque otra instancia puede eliminar la decision recien verificada.
- DEC-003 recordatorio de acuses verificada sin saltar etapas (x1, decision): Ante handoffs sin ack: recordatorio direct turno 1/2 con plazo y regla de escalado, decide+verify en verde; kaizen-team verify reescribe proposed a verified por fuentes (no implica consenso humano). No marcar KPI con memorial <completar>.
- DEC-005 re-escalado por regresion de gobernanza y ledger (x1, decision): Si sync baja el conteo de decisiones verificadas o kaizen-gov pasa a rojo, reportar ambos con comandos reproducibles, re-escalar a dueños con plazo corto y verificar decide antes de cerrar KPI: el tool numera por conteo y genera IDs duplicados; renombrar y nunca restaurar DEC desde otro proyecto (K-10).
- DEC-011 cierra ciclo con ack legitimo y gov en rojo (x1, decision): Re-ejecutar gov/org/swarm en cada corrida: gov oscilo verde-rojo el mismo dia; validar decisiones, tareas y handoffs antes de reportar KPI; ack solo del destinatario real via kaizen-team ack.
- El host rechaza push y merge del agente aunque exista permiso por chat (x1, failure): Preparar el arbol publicado y dejar el push al ejecutor humano/orquestador; no transformar el comando ni usar otra via para evadir la denegacion ADR-0041
- El outbox se genera con Python, no con heredocs de bash (x1, correction): Un heredoc literal dejo 15 archivos con marcadores sin expandir y ejecuto lineas de evidencia como comandos; generar los archivos con Python y validar kind, titulo y secciones antes de seguir
- Equipo-central: decisión verificada del ciclo (BPA-001) (x1, decision): Equipo-central: la detección de fricción está limitada a .kaizen/team/projects/* (sin proyectos → sin handoffs, tareas ni decisiones activas); la decisión del ciclo se registra en el standup con source_ids verificados (kaizen-team check verde: 23 fuentes verificadas, 2026-11-22).
- Escalar check-rojo marketing-visual con decision de proceso verificada (x1, decision): Verificar cada sub-check por separado (gov puede estar en verde mientras org sigue rojo); asignar tareas sin dueno en tasks.json sin usar kaizen-team assign, escribir handoffs con sobre completo, accelerar solo el sobre propio y escalar ADR humano sin tocar gobernanza/catalogo (L-4).
- Handoff sin persistencia (x1, failure): Verificar siempre handoffs.jsonl despues de kaizen-team handoff: el comando reporta exito pero jq falla al aplicar gsub sobre now numerico. No dar por cerrado un handoff por el mensaje de salida.
- Herramientas kaizen con rc engañoso (x1, failure): kaizen-team handoff devuelve rc=0 sin escribir (jq gsub sobre numero) y decide reutiliza ID; kaizen-meta drift falla con TypeError. Validar siempre el artefacto y reportar por S-11.

## Cómo usarla
Antes de proponer, revisa estas lecciones. Si aplican, cita el fingerprint y evita repetir el error.

