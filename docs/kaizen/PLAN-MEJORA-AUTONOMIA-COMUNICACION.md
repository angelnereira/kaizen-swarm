# KAIZEN SWARM — Plan integral de mejora de autonomía, comunicación y continuidad operativa

**Tipo:** Plan de evolución arquitectónica  
**Proyecto:** `angelnereira/kaizen-swarm`  
**Fecha:** 2026-12-22  
**Estado:** Propuesta para evaluación e implementación incremental  
**Objetivo:** Mejorar la autonomía efectiva de los agentes, reducir bloqueos y fricción comunicacional, elevar el paralelismo y asegurar continuidad verificable sin convertir al humano en operador permanente.

---

## 1. Resumen ejecutivo

Kaizen Swarm ya dispone de una base considerable: organización de agentes y equipos, gobernanza RACI, inbox/outbox, mensajes estructurados, ACK, handoffs, worktrees, leases, runtime, aprendizaje, evaluación, Graphify, selección dinámica de modelos, observabilidad y canales humanos.

La oportunidad principal no consiste en añadir más agentes ni más ceremonias. Consiste en hacer que las capacidades existentes operen como un sistema coordinado y persistente.

La evolución propuesta se concentra en:

1. **Communication Fabric:** comunicación asíncrona, tipada, eficiente y orientada a eventos.
2. **Autonomous Work Orchestration:** planificación dinámica, ejecución continua y asignación descentralizada.
3. **Unblock & Recovery Engine:** detección, diagnóstico y resolución automática de bloqueos.
4. **Context & Memory Fabric:** contexto incremental, memoria compartida y recuperación por relevancia.
5. **Human Interaction Gateway:** interacción natural, consolidada y de baja fricción con las personas.
6. **Execution Supervisor:** supervisión activa del ciclo de vida, leases, heartbeats y recuperación.
7. **Integration & Verification Loop:** integración frecuente, contratos explícitos y verificación reproducible.
8. **Operational Intelligence:** métricas de autonomía, eficiencia, comunicación y calidad.

**Principio rector:** la autonomía se mide por la capacidad de completar objetivos verificables y recuperarse de fallos, no por el número de mensajes, agentes o tareas iniciadas.

## 2. Alcance y evidencia consultada

Se consultaron:

- README del repositorio: `https://github.com/angelnereira/kaizen-swarm`.
- `.kaizen/team/COMUNICACION.md`.
- `.kaizen/team/FLUJOS.md`.
- `.kaizen/org/CONSENSUS.md`.
- `docs/kaizen/adr/0039-chat-como-proyecto-de-ruta-dedicada.md`.
- `docs/kaizen/adr/0040-sincronizacion-continua-de-la-instalacion.md`.
- Historial reciente de commits, incluyendo los cambios asociados a PR #21, #22 y #23.

Cambios recientes visibles en el historial:
- PR #21: autonomía integral mode-aware.
- PR #22: integración de Graphify como capa estructural.
- PR #23: selección dinámica de modelos con fallback gratuito.
- Cambios para evitar bloqueos terminales en consenso y flujo de equipo.
- Flujo inicial de autoevolución con verificación.

**Límite del diagnóstico:** esta revisión es documental y de historial visible; no equivale a una auditoría completa de todos los módulos, scripts, pruebas ni del comportamiento en ejecución. Las capacidades descritas en README deben verificarse contra el código y pruebas actuales antes de considerarlas plenamente operativas.

## 3. Diagnóstico: fortalezas y fricciones

### 3.1 Fortalezas que deben preservarse

- Roles especializados, catálogo de agentes y equipos.
- Gobernanza RACI y decisiones registradas.
- Inbox/outbox y mensajes con correlación, intención y evidencia.
- Handoffs y acuses para transferencias reales de responsabilidad.
- Worktrees, ownership de rutas y leases.
- Runtime de trabajo continuo y asignación de tareas.
- Investigación, aprendizaje, evaluación y ratchet.
- Graphify como representación estructural del conocimiento y dependencias.
- Selector de modelos y fallback.
- Grafana, Prometheus y exporter local.
- Chat dedicado, inbox y canales humanos.
- Vault y separación de secretos respecto del chat.

### 3.2 Fricciones detectadas

1. **ACK excesivo:** el protocolo actual exige ACK para broadcast y handoffs. La confirmación es importante en transferencias críticas, pero no debe imponerse a notificaciones, progreso ni eventos informativos.
2. **Coordinación centralizada:** si cada decisión operativa o mensaje requiere al facilitador/orquestador, este se convierte en cuello de botella.
3. **Conversaciones demasiado ceremoniales:** standups, rondas y consensos deben reservarse para decisiones que los necesitan; las operaciones rutinarias pueden resolverse por contratos y reglas deterministas.
4. **Estado y comunicación acoplados:** un mensaje enviado no debe ser la única evidencia de que una tarea cambió de estado. El estado de tarea debe persistir transaccionalmente y emitir un evento derivado.
5. **Bloqueos que se propagan:** una tarea bloqueada debe aislarse; las tareas independientes deben continuar.
6. **Contexto repetido:** volver a inyectar conversaciones extensas aumenta latencia y tokens, y puede introducir ruido o contradicciones.
7. **Supervisión reactiva:** detectar inactividad no basta; el supervisor debe diagnosticar, recuperar y verificar.
8. **Deriva documental:** README, ADR, políticas, scripts y capacidades reales pueden no evolucionar al mismo ritmo.
9. **Integración tardía:** worktrees y ownership ayudan al paralelismo, pero se necesitan contratos y pruebas de integración tempranos para reducir conflictos al final.
10. **Ambigüedad de autonomía:** los modos deben traducirse a capacidades operativas explícitas, no a interpretaciones distintas por agente.

## 4. Principios de diseño

- Asincronía por defecto; sincronía solo cuando existe dependencia real.
- Comunicación tipada y dirigida a una finalidad.
- ACK solo cuando existe una obligación de recepción o transferencia.
- Estado persistente como fuente de verdad; mensajes como eventos y notificaciones.
- Descentralizar decisiones locales dentro de contratos y competencias explícitas.
- Aislar fallos y continuar trabajo independiente.
- No repetir contexto que ya está versionado o referenciado.
- Preferir artefactos pequeños, verificables y enlazados.
- Idempotencia, deduplicación, expiración y recuperación ante reintentos.
- Cada tarea debe tener criterio de aceptación y evidencia de cierre.
- Supervisión activa sin convertir al supervisor en aprobador de cada acción.
- Mantener los límites de gobernanza, seguridad, privacidad y decisiones reservadas. La autonomía operativa no significa eliminar controles ni permitir que un agente se autoasigne autoridad.
- No introducir una nueva infraestructura compleja cuando un componente local y persistente existente resuelve el problema.

## 5. Arquitectura objetivo

```text
                    HUMAN INTERACTION GATEWAY
                 Chat / WhatsApp / CLI / Inbox
                              |
                    Intent & Context Adapter
                              |
                    COMMUNICATION FABRIC
          +-------------------+-------------------+
          |                   |                   |
     Direct Messaging    Event Router       Shared Context
          |                   |                   |
          +-------------------+-------------------+
                              |
                  AUTONOMOUS ORCHESTRATION
          +-------------------+-------------------+
          |                   |                   |
      Planner             Scheduler          Supervisor
          |                   |                   |
          +-------------------+-------------------+
                              |
                   Durable Task State / DAG
                              |
          +-------------------+-------------------+
          |                   |                   |
       Teams              Agents             Specialists
          |                   |                   |
          +-------------------+-------------------+
                              |
                 UNBLOCK & RECOVERY ENGINE
                              |
                  EXECUTION / WORKTREES
                              |
                VERIFY / INTEGRATE / DELIVER
                              |
               METRICS / LEARNING / GRAPHIFY
```

### 5.1 Separación de responsabilidades

- **Communication Fabric:** entrega y enruta información; no decide por sí misma el estado de negocio.
- **Task State Store:** fuente de verdad de tareas, dependencias, leases y transiciones.
- **Planner:** descompone objetivos en resultados y dependencias.
- **Scheduler:** asigna trabajo según capacidades, carga, disponibilidad y prioridad.
- **Supervisor:** vigila heartbeats, timeouts, progreso y recuperación.
- **Unblocker:** propone y ejecuta estrategias de recuperación dentro de su autoridad.
- **Integrator:** valida contratos, integra cambios y resuelve conflictos técnicos.
- **Human Gateway:** traduce lenguaje natural a objetivos, presenta resultados y solicita intervención excepcional.
- **Graphify:** representa relaciones estructurales y facilita navegación; no sustituye el estado transaccional.
- **Learning/Evaluation:** captura resultados y convierte fallos repetidos en mejoras verificables.

## 6. Iniciativa A — Communication Fabric

### 6.1 Objetivo

Sustituir la comunicación excesivamente ceremonial por un sistema asíncrono, tipado, selectivo y eficiente, manteniendo trazabilidad.

### 6.2 Capacidades requeridas

1. Mensajería directa agente-agente sin intermediario obligatorio.
2. Publicación/suscripción por equipo, capacidad, proyecto y tipo de evento.
3. Enrutamiento por intención y destinatario.
4. Prioridad y deadline.
5. Correlación de conversaciones y tareas.
6. Deduplicación por `message_id` e `idempotency_key`.
7. Reintentos con backoff y límite.
8. Expiración de mensajes y dead-letter queue.
9. Referencias a artefactos en vez de repetir contenido.
10. Resumen incremental de hilos largos.
11. Trazabilidad de origen, respuesta y resultado.
12. Agregación de notificaciones repetitivas.

### 6.3 Sobre de mensaje recomendado

```yaml
schema_version: "1"
message_id: "msg-uuid"
correlation_id: "task-or-project-id"
causation_id: "previous-message-id"
from:
  agent_id: "agent-id"
  team_id: "team-id"
to:
  type: "agent|team|capability|broadcast"
  id: "recipient-id"
kind: "request|response|event|handoff|alert|decision"
intent: "question|progress|finding|proposal|result|assignment"
priority: "low|normal|high|critical"
ack_policy: "none|receipt|completion"
deadline: null
expires_at: null
idempotency_key: "stable-operation-key"
artifact_refs: []
context_refs: []
evidence_refs: []
reply_to: null
created_at: "RFC3339"
```

El cuerpo debe ser breve y contener una acción o información concreta. Los artefactos grandes deben vivir en almacenamiento persistente y ser referenciados.

### 6.4 Política de ACK

| Tipo | Política |
|---|---|
| Notificación informativa | `none` |
| Progreso | `none` |
| Broadcast de conocimiento | `none` o confirmación agregada opcional |
| Consulta que requiere respuesta | `completion` |
| Handoff de responsabilidad | `receipt` y aceptación explícita si cambia el propietario |
| Orden de ejecución | `receipt` |
| Transición crítica de estado | confirmación transaccional del Task State Store |
| Alerta crítica | `receipt` + escalamiento si no se confirma |
| Decisión formal | evidencia y registro; no sustituir por ACK |

**Importante:** no eliminar los ACK existentes indiscriminadamente. Migrar por clases de mensaje y conservar compatibilidad durante la transición.

### 6.5 Compresión de comunicación

- Un evento por cambio significativo, no un mensaje por cada paso interno.
- Actualizaciones de progreso agregadas por ventana o cambio de fase.
- Consultas a memoria antes de preguntar a otro agente.
- Respuestas con `answer`, `evidence_refs`, `confidence` y `next_action`.
- Resúmenes de hilo con decisiones vigentes, pendientes y referencias.
- No retransmitir prompts completos entre agentes si basta con un `task_id` y un paquete de contexto.

## 7. Iniciativa B — Autonomous Work Orchestration

### 7.1 Objetivo

Hacer que el sistema mantenga un flujo de trabajo continuo sin requerir que el usuario o el orquestador reasignen manualmente cada tarea.

### 7.2 Capacidades

- DAG de tareas y dependencias.
- Cola durable y recuperable.
- Asignación por capacidades declaradas y carga actual.
- Límites configurables de concurrencia.
- Priorización por valor, urgencia, dependencia y coste.
- Descomposición automática de tareas grandes.
- Reasignación por expiración de lease.
- Continuación automática al completar una tarea.
- Detección de tareas duplicadas.
- Detección de tareas sin dueño.
- Replanificación ante cambios de alcance o dependencias.
- Ejecución paralela de tareas independientes.
- Integración temprana por contratos.

### 7.3 Contrato de tarea

Cada tarea debe declarar:

- `task_id`, `parent_task_id`, `correlation_id`.
- Objetivo y resultado esperado.
- `owner_agent_id` y equipo.
- Capacidades requeridas.
- Prioridad y deadline.
- Dependencias.
- Rutas/artefactos permitidos.
- Contrato de entrada y salida.
- Criterios de aceptación.
- Verificaciones obligatorias.
- Estado, lease y heartbeat.
- Evidencias y referencias de ejecución.

### 7.4 Estados recomendados

```text
proposed
  -> ready
  -> claimed
  -> running
  -> implemented
  -> verified
  -> integrated
  -> accepted

Estados laterales:
blocked
isolated
retrying
reassigned
cancelled
failed
needs_external_input
```

No confundir `implemented`, `verified`, `integrated` y `accepted`. Son hitos distintos.

### 7.5 Descentralización

El orquestador define objetivo, límites y dependencias. Los agentes pueden reclamar tareas `ready` compatibles con sus capacidades mediante operaciones atómicas. Los equipos pueden coordinar subtareas localmente. El supervisor interviene por anomalías, no por cada mensaje.

## 8. Iniciativa C — Unblock & Recovery Engine

### 8.1 Objetivo

Evitar que un bloqueo local se convierta en bloqueo global.

### 8.2 Clasificación

- `AGENT_UNAVAILABLE`
- `DEPENDENCY_UNAVAILABLE`
- `CONTEXT_MISSING`
- `MODEL_FAILURE`
- `TOOL_FAILURE`
- `RESOURCE_EXHAUSTED`
- `TASK_DEADLOCK`
- `MESSAGE_TIMEOUT`
- `DECISION_CONFLICT`
- `INTEGRATION_CONFLICT`
- `EXTERNAL_INPUT_REQUIRED`

### 8.3 Estrategia de recuperación

1. Detectar anomalía por timeout, heartbeat, error o ausencia de progreso.
2. Capturar evidencia y contexto mínimo.
3. Clasificar causa y severidad.
4. Consultar memoria de fallos y lecciones.
5. Evaluar alternativas.
6. Elegir una acción permitida: reintentar, cambiar modelo, cambiar herramienta, dividir tarea, reasignar, aislar dependencia o pedir entrada externa.
7. Aplicar límite de intentos y presupuesto.
8. Verificar resultado.
9. Registrar causa raíz, solución y resultado.
10. Reanudar DAG y tareas independientes.

### 8.4 Reglas anti-bloqueo

- Ninguna tarea bloqueada debe retener recursos indefinidamente.
- Los leases deben expirar y ser renovables con heartbeat.
- El reaper debe detectar leases huérfanos y reasignar de forma idempotente.
- Un bloqueo no debe congelar el proyecto completo.
- Los ciclos en el DAG deben detectarse antes de ejecutar.
- Los conflictos de decisión deben tener resolución por dominio y límite de turnos.
- Si falta una dependencia externa real, marcar `needs_external_input`, informar de forma consolidada y continuar tareas no dependientes.
- No repetir indefinidamente una estrategia que ya falló.
- Toda recuperación debe producir evidencia verificable.

### 8.5 Agente y servicio

`kaizen-unblocker` puede comenzar como capacidad lógica invocable por runtime. No crear un daemon independiente hasta demostrar que el runtime actual no puede alojar el ciclo de recuperación.

## 9. Iniciativa D — Context & Memory Fabric

### 9.1 Cuatro capas de memoria

1. **Agent Memory:** experiencia, especialidad, herramientas y lecciones particulares.
2. **Team Memory:** acuerdos, asignaciones, decisiones y dependencias del equipo.
3. **Project Memory:** requisitos, arquitectura, decisiones, artefactos y estado del proyecto.
4. **Operational Memory:** ejecuciones, fallos, métricas, recuperaciones y rendimiento.

### 9.2 Context Pack incremental

Cada invocación debe recibir únicamente:

- Objetivo vigente.
- Tarea y criterio de aceptación.
- Estado y dependencias.
- Contratos aplicables.
- Decisiones vigentes.
- Cambios desde la última ejecución.
- Artefactos relevantes.
- Evidencias y lecciones aplicables.
- Acciones siguientes.

### 9.3 Reglas

- No reconstruir el historial completo en cada ejecución.
- Versionar decisiones y distinguir vigentes de supersedidas.
- Usar referencias estables a artefactos.
- Aplicar caducidad y frescura a información temporal.
- Evitar duplicar memoria entre Graphify, documentos y estado de tareas.
- Graphify indexa relaciones; el estado operativo permanece en su fuente transaccional.
- Separar hechos verificados, hipótesis y propuestas.
- No promover automáticamente una inferencia a decisión normativa.

## 10. Iniciativa E — Human Interaction Gateway

### 10.1 Objetivo

Convertir la interacción humana en dirección por objetivos y supervisión por excepción.

### 10.2 Niveles de comunicación

- **Informativo:** progreso consolidado y resultados.
- **Consultivo:** alternativas con impacto y recomendación cuando una decisión requiere criterio humano.
- **Excepcional:** dependencia externa, autorización reservada o evento que no puede resolverse autónomamente.

### 10.3 Entrada en lenguaje natural

El gateway debe convertir instrucciones en un `Objective/Command Envelope` persistente:

- Intención.
- Proyecto/workspace.
- Resultado esperado.
- Prioridad.
- Restricciones y criterios de aceptación.
- Contexto relacionado.
- Fecha o deadline, si existe.
- Política de notificación.

Si el objetivo es suficientemente claro, el sistema debe empezar. Solo preguntar cuando una ambigüedad cambie materialmente el resultado o cuando falte una dependencia externa indispensable.

### 10.4 Notificaciones consolidadas

Enviar mensajes por cambios relevantes:

1. Objetivo aceptado.
2. Plan generado.
3. Hito completado.
4. Bloqueo excepcional que requiere entrada humana.
5. Resultado verificado y entregable disponible.

No enviar un mensaje por cada acción interna. Mantener un estado consultable bajo demanda.

### 10.5 Canales

Preservar chat dedicado, inbox, CLI y WhatsApp oficial/BSP/n8n existentes. Todos deben usar el mismo gateway y contrato de objetivos, evitando lógicas divergentes por canal.

## 11. Iniciativa F — Execution Supervisor

### 11.1 Responsabilidades

- Supervisar agentes, tareas, procesos y leases.
- Heartbeats y detección de inactividad.
- Detectar tareas sin progreso.
- Identificar loops y reintentos repetitivos.
- Reconciliar estado persistente con procesos activos.
- Recuperar ejecuciones interrumpidas.
- Vigilar capacidad, concurrencia y presupuesto.
- Activar `kaizen-unblocker`.
- Publicar métricas y eventos.
- Producir resumen operativo.

### 11.2 Métricas mínimas

- Tiempo desde `ready` hasta `claimed`.
- Tiempo de ejecución por tipo de tarea.
- Tiempo bloqueado.
- Porcentaje de tareas recuperadas automáticamente.
- Tareas huérfanas y leases expirados.
- Reintentos por causa.
- Mensajes por tarea completada.
- ACK por clase de mensaje.
- Tokens/coste por resultado aceptado.
- Tasa de éxito de integración.
- Regresiones por cambio.
- Intervenciones humanas por causa.

El supervisor no debe convertirse en un aprobador universal. Su función es mantener el sistema sano y el trabajo en movimiento.

## 12. Iniciativa G — Integración continua y contratos

### 12.1 Problema

El paralelismo por worktrees puede producir resultados localmente correctos que fallen al integrarse.

### 12.2 Mejoras

- Contratos de interfaz antes de paralelizar.
- Ownership explícito de rutas.
- Integración incremental, no solo al final.
- Pruebas de contrato y compatibilidad.
- Detección temprana de cambios incompatibles.
- Integrator con cola de integración.
- Rebase/merge aislado y verificable.
- Rollback reproducible.
- Evidencia de pruebas asociada al commit.
- Estados separados `implemented`, `verified`, `integrated`, `accepted`.

### 12.3 Definición de terminado

Una tarea no se cierra solo porque el agente terminó de escribir código. Debe existir:

- Artefacto.
- Prueba o verificación aplicable.
- Resultado reproducible.
- Contrato satisfecho.
- Revisión requerida completada.
- Integración confirmada cuando aplique.
- Evidencia y aprendizaje registrados.

## 13. Iniciativa H — Eficiencia de modelos y herramientas

Aprovechar el selector dinámico y el fallback reciente, añadiendo:

- Enrutamiento por complejidad y especialidad.
- Modelos económicos para clasificación, extracción y tareas deterministas.
- Modelos más capaces para diseño, análisis y resolución difícil.
- Reutilización de resultados y caché semántica donde sea segura.
- Presupuesto por tarea y equipo.
- Límite de contexto por rol.
- Fallback ante timeout, cuota, indisponibilidad o degradación.
- Registro de calidad por modelo y tipo de tarea.
- No confundir modelo gratuito disponible con modelo apto para la tarea.
- Verificación de resultados independientemente del modelo que los produjo.

## 14. Iniciativa I — Observabilidad y mejora medible

Extender la instrumentación existente de Prometheus/Grafana.

### Dashboards

1. **Autonomía:** tareas completadas sin intervención humana, recuperación automática, objetivos abandonados.
2. **Comunicación:** mensajes por tarea, latencia, ACK innecesarios, duplicados y tamaño de contexto.
3. **Orquestación:** cola, tareas listas, concurrencia, leases, carga y fairness.
4. **Bloqueos:** causas, duración, reintentos, tasa de recuperación y bloqueos recurrentes.
5. **Integración:** conflictos, tiempo de integración, regresiones y tasa de aceptación.
6. **Economía:** tokens, coste, fallback, coste por resultado aceptado.

### KPIs iniciales propuestos

Los valores siguientes son objetivos de piloto, no métricas actuales del repositorio:

| Indicador | Objetivo inicial |
|---|---:|
| Mensajes administrativos por tarea | Reducir 40% |
| Tareas bloqueadas sin progreso | Reducir 60% |
| Tareas recuperadas automáticamente | >70% de bloqueos recuperables |
| Tareas con dueño y estado persistente | 100% |
| Handoffs críticos con evidencia | 100% |
| Integraciones con verificación reproducible | 100% |
| Contexto repetido por invocación | Reducir 40% |
| Tareas independientes detenidas por un bloqueo local | 0 |
| Decisiones con trazabilidad | 100% |

Medir línea base antes de afirmar mejoras.

## 15. Plan de implementación por fases

### Fase 0 — Auditoría y línea base

- Inventariar scripts, módulos, contratos, estados y pruebas existentes.
- Mapear inbox/outbox, runtime, scheduler, supervisor, leases, worktrees y observabilidad.
- Identificar implementaciones duplicadas o parcialmente funcionales.
- Medir mensajes, ACK, tiempos de espera, reintentos y tareas bloqueadas.
- Contrastar README, ADR, código y pruebas.
- Registrar hallazgos con ruta, evidencia y severidad.

**Salida:** mapa real de capacidades y backlog sin duplicaciones.

### Fase 1 — Contratos de comunicación y estado

- Definir envelope versionado.
- Definir política de ACK por clase.
- Separar estado transaccional y eventos.
- Añadir idempotencia y deduplicación.
- Formalizar estados de tarea y transiciones válidas.
- Añadir pruebas de compatibilidad.

**Salida:** comunicación eficiente sin perder trazabilidad.

### Fase 2 — Supervisor y recuperación

- Heartbeats.
- Leases renovables y expirables.
- Reaper de tareas huérfanas.
- Detector de falta de progreso.
- Clasificador de bloqueos.
- Reintentos con backoff y límites.
- Reasignación y aislamiento.
- Continuidad de tareas independientes.

**Salida:** el sistema se recupera de fallos comunes sin detener todo el proyecto.

### Fase 3 — Orquestación autónoma

- DAG durable.
- Scheduler basado en capacidades.
- Claim atómico.
- Asignación por carga y especialidad.
- Replanificación.
- Ejecución continua.
- Integración temprana.

**Salida:** trabajo continuo y paralelismo efectivo.

### Fase 4 — Memoria y contexto incremental

- Context Pack.
- Referencias a artefactos.
- Memoria por capas.
- Decisiones vigentes/supersedidas.
- Recuperación contextual con Graphify.
- Evaluación de calidad y reducción de tokens.

**Salida:** menos reconstrucción y menos contexto irrelevante.

### Fase 5 — Interacción humana unificada

- Gateway de entrada.
- Objetivos persistentes.
- Resúmenes consolidados.
- Notificación por excepción.
- Unificación de chat, inbox, CLI y WhatsApp.

**Salida:** dirección por objetivos sin operación manual permanente.

### Fase 6 — Optimización y auto-mejora

- Dashboards y KPIs.
- Enrutamiento de modelos.
- Evaluación de estrategias de recuperación.
- Lecciones por fingerprint.
- Ratchet de calidad.
- Experimentos controlados y comparación antes/después.

**Salida:** mejora continua basada en evidencia.

## 16. Backlog priorizado

| ID | Trabajo | Prioridad | Dependencia |
|---|---|---|---|
| KZ-COM-01 | ACK selectivo por tipo de mensaje | P0 | Fase 0 |
| KZ-COM-02 | Envelope versionado e idempotencia | P0 | Fase 0 |
| KZ-STATE-01 | Máquina de estados durable de tareas | P0 | Fase 0 |
| KZ-SUP-01 | Heartbeats y leases robustos | P0 | KZ-STATE-01 |
| KZ-SUP-02 | Reaper y reasignación idempotente | P0 | KZ-SUP-01 |
| KZ-UNB-01 | Clasificación de bloqueos | P0 | KZ-SUP-01 |
| KZ-UNB-02 | Recuperación automática y aislamiento | P0 | KZ-UNB-01 |
| KZ-ORCH-01 | DAG durable de dependencias | P1 | KZ-STATE-01 |
| KZ-ORCH-02 | Scheduler por capacidades y carga | P1 | KZ-ORCH-01 |
| KZ-CTX-01 | Context Pack incremental | P1 | KZ-STATE-01 |
| KZ-INT-01 | Contratos e integración temprana | P1 | KZ-ORCH-01 |
| KZ-HUM-01 | Gateway unificado de objetivos | P1 | KZ-COM-02 |
| KZ-OBS-01 | Métricas de autonomía y comunicación | P1 | Fase 0 |
| KZ-MODEL-01 | Enrutamiento por complejidad y calidad | P2 | KZ-OBS-01 |
| KZ-LEARN-01 | Aprendizaje de fallos y recuperaciones | P2 | KZ-UNB-02 |

P0 significa imprescindible para reducir bloqueos; P1 habilita autonomía y eficiencia; P2 optimiza y consolida.

## 17. Pruebas de aceptación

1. Un agente deja de responder: el lease expira, se recupera la tarea y el trabajo independiente continúa.
2. Un mensaje se entrega dos veces: el consumidor no ejecuta dos veces la misma operación.
3. Un broadcast informativo no genera una tormenta de ACK.
4. Un handoff no se considera completo antes de aceptar la transferencia.
5. Una tarea con dependencia circular se detecta antes de ejecutarse.
6. Un modelo falla: se aplica fallback y se conserva el contexto.
7. Una herramienta no está disponible: se prueba alternativa o se aísla la tarea.
8. Una tarea requiere entrada externa: se marca explícitamente y las tareas independientes continúan.
9. Dos agentes modifican áreas incompatibles: el integrador detecta el conflicto y evita aceptar una integración defectuosa.
10. El runtime se reinicia: las tareas y estados se recuperan desde almacenamiento persistente.
11. Un hilo de comunicación crece: el siguiente agente recibe resumen y referencias, no toda la conversación.
12. Una tarea se marca terminada: debe existir evidencia de aceptación.
13. Una instrucción humana ambigua solo genera consulta cuando la ambigüedad cambia materialmente la ejecución.
14. Los cambios de autonomía y las decisiones reservadas siguen respetando la gobernanza vigente.

## 18. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Duplicar infraestructura existente | Auditoría y reutilización antes de crear módulos nuevos |
| Eventual inconsistencia | Estado transaccional, outbox/inbox idempotentes y reconciliación |
| Tormenta de eventos | Agregación, deduplicación, límites y backpressure |
| Decisiones descentralizadas contradictorias | Ownership por dominio, contratos y registro de decisiones |
| Reintentos infinitos | Backoff, máximo de intentos y circuit breaker |
| Contexto incorrecto u obsoleto | Versionado, frescura, referencias y evidencia |
| Supervisor como cuello de botella | Decisiones locales y supervisión basada en anomalías |
| Más agentes sin más resultados | KPIs por resultado aceptado, no por cantidad de agentes |
| Fallback de baja calidad | Evaluación independiente y gates de aceptación |
| Deriva documental | Checks de coherencia entre ADR, README, contratos y pruebas |

## 19. Decisiones técnicas que deben resolverse durante la auditoría

No seleccionar una tecnología nueva sin verificar primero el runtime actual.

- Determinar si la cola durable existente puede cubrir eventos y tareas.
- Evaluar SQLite/WAL o almacenamiento local transaccional si la persistencia actual no garantiza atomicidad; no introducir un broker distribuido por defecto.
- Definir si el supervisor vive dentro de `kaizen-runtime` o requiere proceso persistente separado.
- Determinar qué parte de Graphify es consulta estructural y cuál puede alimentar Context Pack.
- Formalizar los contratos entre OpenCode, Claude Code y Codex.
- Definir compatibilidad de mensajes y migración de esquemas.
- Medir coste/latencia antes de incorporar más capas.

## 20. Criterio de éxito

Kaizen Swarm habrá mejorado cuando:

- Reciba un objetivo y lo convierta en trabajo persistente.
- Distribuya tareas entre agentes por capacidad y disponibilidad.
- Permita comunicación directa y asíncrona.
- No exija confirmaciones para cada notificación.
- Detecte y resuelva automáticamente bloqueos recuperables.
- Mantenga tareas independientes en ejecución.
- Recupere el estado tras reinicios.
- Entregue resultados integrados y verificados.
- Informe a las personas de forma consolidada.
- Aprenda de fallos reales sin degradar la calidad.
- Demuestre mejoras con métricas comparables.

**Resultado esperado:** una organización de agentes que no necesita que una persona administre su conversación interna, reasigne continuamente trabajo o desbloquee cada inconveniente operativo. Las personas establecen objetivos, prioridades y decisiones que les corresponden; Kaizen coordina, ejecuta, recupera, verifica y comunica resultados.

---

## 21. Directiva de implementación

1. No iniciar una reescritura general.
2. No duplicar scheduler, inbox, runtime, supervisor o memoria sin demostrar una brecha concreta.
3. Auditar primero la implementación real y las pruebas.
4. Producir un mapa de capacidades existentes, parciales, ausentes y redundantes.
5. Implementar por fases pequeñas, con contratos y pruebas.
6. Mantener compatibilidad durante la migración.
7. Cada unidad de trabajo debe incluir evidencia, criterio de aceptación, rutas afectadas y rollback.
8. Actualizar documentación y ADR solo después de comprobar el comportamiento.
9. No declarar una capacidad implementada basándose únicamente en documentación.
10. Medir antes y después.

**Orden recomendado:** Fase 0 → contratos de estado y comunicación → supervisor/recuperación → orquestación → contexto → gateway humano → optimización.

## Referencias del repositorio

- README: https://github.com/angelnereira/kaizen-swarm
- Comunicación: https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/team/COMUNICACION.md
- Flujos: https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/team/FLUJOS.md
- Consenso: https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/org/CONSENSUS.md
- ADR-0039, chat como proyecto: https://github.com/angelnereira/kaizen-swarm/blob/main/docs/kaizen/adr/0039-chat-como-proyecto-de-ruta-dedicada.md
- ADR-0040, sincronización: https://github.com/angelnereira/kaizen-swarm/blob/main/docs/kaizen/adr/0040-sincronizacion-continua-de-la-instalacion.md
- PR #21: https://github.com/angelnereira/kaizen-swarm/pull/21
- PR #22: https://github.com/angelnereira/kaizen-swarm/pull/22
- PR #23: https://github.com/angelnereira/kaizen-swarm/pull/23
