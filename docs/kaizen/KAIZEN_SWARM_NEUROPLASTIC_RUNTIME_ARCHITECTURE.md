# KAIZEN-SWARM — Neuroplastic Runtime, OpenCode SDK y Knowledge Graph

**Documento de arquitectura y dirección de implementación**  
**Fecha:** 22 de diciembre de 2026  
**Repositorio objetivo:** `angelnereira/kaizen-swarm`  
**Estado:** Revisión arquitectónica consolidada para diagnóstico, diseño e implementación incremental. No representa cambios ya aplicados al repositorio.
**Revisión:** v2 — sustituye Obsidian por `kaizen ui` embebida; define API loopback, SSE y MemoryWriter como único escritor.

---

## 1. Visión ejecutiva

Evolucionar Kaizen-Swarm desde una organización de agentes y procesos de gobernanza hacia una **plataforma cognitiva autónoma, persistente y verificable**, cuyo núcleo sea un único ejecutable nativo escrito en Rust.

El sistema debe poder:

- Compilar y distribuir `core + runtime + bundle + clock + scheduler + memory engine` como un único binario `kaizen`.
- Levantar un equipo de 20 agentes lógicos, con roles, sesiones y capacidades diferenciadas.
- Usar OpenCode como motor de ejecución de agentes/modelos mediante un adaptador oficial y versionado.
- Mantener una memoria compartida cuya fuente de verdad sean archivos Markdown planos.
- Guardar todas las notas Markdown de la memoria en el nivel raíz de un único vault, sin subcarpetas de notas.
- Servir `kaizen ui` desde el propio binario Rust como interfaz web local para explorar el conocimiento y sus relaciones.
- Incorporar una capa de neuroplasticidad computacional: creación, refuerzo, debilitamiento, consolidación, corrección y retiro de asociaciones a partir de evidencia y resultados observados.
- Aprender de cada ejecución sin convertir una hipótesis, una respuesta frecuente o una salida del modelo en verdad automáticamente.
- Preservar los controles actuales de gobernanza, seguridad, auditoría y aprobación humana.

### Decisión arquitectónica principal

**Rust es el sistema nervioso central; OpenCode es el motor de ejecución de agentes; Markdown es la memoria durable; `petgraph` es el modelo canónico de relaciones; `kaizen ui` es la ventana visual local embebida en el mismo binario.**

Ninguna de estas capas debe sustituir a las demás.

---

## 2. Diagnóstico de la base actual del repositorio

La propuesta debe continuar el repositorio existente y no tratarlo como un proyecto greenfield.

### 2.1 Capacidades que ya existen

El árbol `main` consultado ya contiene:

- Workspace Cargo con `crates/kaizen-config` y `crates/kaizen-core`.
- `kaizen-core` con módulos `clock.rs`, `ids.rs` y `lib.rs`.
- `kaizen-config` como cargador de configuración declarativa.
- `runtime-rust-eventos/`, un prototipo Rust independiente llamado `kz-runtime-events`.
- Configuración e instrucciones de OpenCode mediante `.opencode/`, `opencode.json` y archivos de agentes.
- Un catálogo organizacional más grande que el equipo de 20 que se propone desplegar.
- Protocolos de equipo, handoffs con ACK, ownership de rutas, vetos, ADR, RACI y políticas de autonomía.
- Aprendizaje y memoria en varias áreas actuales: `.kaizen/learning/`, `.kaizen/knowledge/` y `.kaizen/org/knowledge/`.
- Graphify como capa para dependencias, impacto, callers y tests del código.
- Observabilidad local mediante Prometheus, Grafana y exporter.
- Prácticas de evaluación, known failures, evidencias y mejora de las definiciones de agentes.

### 2.2 Madurez real del runtime Rust

`runtime-rust-eventos/README.md` declara expresamente que es un **prototipo shadow, no apto para producción**. Actualmente observa filesystem, temporizador y parada del proceso; deduplica eventos; persiste `events.jsonl`; y registra `would_dispatch`, sin ejecutar OpenCode.

El modo actual solo acepta `shadow` u `off`. Por tanto, el despliegue de agentes activos no debe presentarse como una capacidad ya implementada de ese prototipo.

El prototipo contiene además un bloqueo `flock` mediante `unsafe`/`libc`, mientras que el workspace tiene `unsafe_code = "deny"` para sus crates principales. Antes de extraer el prototipo al workspace consolidado, debe decidirse si se reemplaza ese mecanismo por una abstracción segura de locking o se documenta una excepción estrecha y revisada.

### 2.3 Decisión de continuidad

No duplicar los sistemas que ya existen. El trabajo debe:

1. Extraer y formalizar las piezas válidas del prototipo de eventos.
2. Integrar el reloj inyectable existente en una única abstracción compartida.
3. Convertir las definiciones y capacidades actuales en bundles versionados y cargables.
4. Conectar el runtime con OpenCode mediante un contrato estable.
5. Consolidar la memoria de agentes sin destruir los documentos de gobernanza, reglas, ADR y contratos existentes.
6. Mantener Graphify como grafo estructural del código y crear un grafo distinto para conocimiento y memoria de agentes.

---

## 3. Arquitectura de destino

```text
                              KAIZEN-SWARM
                    Un único ejecutable nativo: kaizen
┌─────────────────────────────────────────────────────────────────────────────┐
│                              CONTROL PLANE                                  │
│                                                                             │
│ CLI / Config / Policy / Governance / Bundle Registry / Scheduler           │
│                   │                                                         │
│                   ▼                                                         │
│ Runtime State Machine ─ Clock ─ Event Bus ─ Agent & Session Supervisor      │
│                   │                                                         │
│                   ▼                                                         │
│          OpenCode Provider Adapter / SDK Bridge                             │
│                   │                                                         │
│                   ▼                                                         │
│             OpenCode Sessions / Model Providers                            │
│                                                                             │
│ ┌────────────────────────── COGNITIVE PLANE ──────────────────────────────┐  │
│ │ Markdown Brain → Parser → Claims/Evidence → Petgraph Knowledge Graph   │  │
│ │       │                 │                     │                        │  │
│ │       └──── Tantivy BM25 / Embeddings / Reranking ───────┘              │  │
│ │                              │                                         │  │
│ │                 Neuroplasticity / Consolidation                         │  │
│ └──────────────────────────────┬─────────────────────────────────────────┘  │
│                                │                                            │
│ ┌──────────────────────────────▼─────────────────────────────────────────┐  │
│ │                         KAIZEN UI PLANE                                │  │
│ │ Axum loopback server + rust-embed static assets                         │  │
│ │ REST/JSON snapshots + SSE deltas + authenticated human review           │  │
│ └──────────────────────────────┬─────────────────────────────────────────┘  │
│                                │                                            │
│ Evaluation / Audit / OTel / Metrics / Cost & Quality                        │
└────────────────────────────────┼────────────────────────────────────────────┘
                                 │
                    Markdown notes in one flat root
                                 │
                  Browser → Kaizen Neural Map UI
              Cytoscape.js (default) / Sigma.js (large graphs)
```

### 3.1 Un solo binario, varios módulos internos

El producto distribuido debe tener un único ejecutable Rust, por ejemplo:

- Linux: `kaizen`
- Windows: `kaizen.exe`
- macOS: `kaizen`

El frontend se compila durante el proceso de build y sus artefactos HTML/CSS/JS se incrustan en el ejecutable mediante `rust-embed`. En producción no se descarga JavaScript desde CDN ni se exige Node.js/Bun para servir la UI. Node.js o Bun pueden utilizarse en CI/build para compilar TypeScript, pero no forman parte del runtime de `kaizen ui`.

El binario integra:

- Control plane y CLI.
- Runtime de eventos y máquina de estados.
- Clock y scheduling.
- Agent/session supervisor.
- Bundle loader y registry.
- Knowledge parser, memory writer y graph engine.
- Retrieval/indexing y evaluación.
- Observabilidad y policy engine.
- Servidor local `axum` y assets estáticos embebidos.

**Límite importante:** el navegador es una aplicación existente del sistema operativo, no una dependencia que Kaizen deba instalar. La UI se sirve localmente; no se incorpora un segundo servidor o aplicación de escritorio.

### 3.2 Separación entre Bundle, UI y memoria mutable

No incrustar todo el conocimiento vivo en el ejecutable.

**Bundle embebido:** definiciones base, contratos, schemas, roles predeterminados, reglas no secretas, skills, configuraciones iniciales y plantillas. El bundle debe estar versionado, identificado por hash y ser reproducible.

**Assets de UI embebidos:** archivos estáticos compilados (HTML, CSS, JS, fuentes e iconos permitidos). Son parte del release del binario y no se escriben dentro de `brain/`.

**Memoria viva:** archivos Markdown editables durante la ejecución. Deben permanecer fuera del binario y todos los `.md` del vault deben estar directamente en la raíz de `brain/`. El conocimiento aprendido no debe requerir recompilar Kaizen para ser leído.

### 3.3 La UI es un cliente del dominio, no otro motor de memoria

`kaizen ui` no parsea ni modifica archivos Markdown por su cuenta, no mantiene un segundo grafo canónico y no decide la verdad de una afirmación.

- Rust calcula el grafo canónico usando `petgraph`.
- La UI recibe snapshots/deltas serializados y los representa.
- Las acciones humanas pasan por endpoints del runtime y el `MemoryWriter`.
- Los datos de visualización se pueden reconstruir a partir de Markdown y eventos; no son fuente durable.
- La UI no accede a rutas arbitrarias ni acepta nombres de archivo como identificadores.

## 4. Arquitectura Rust del workspace

Propuesta orientativa de módulos/crates internos. No crear un ejecutable separado por cada crate.

```text
Cargo.toml
apps/
  kaizen/
    Cargo.toml
    src/main.rs                 # único binario de distribución
    ui/                         # frontend TypeScript; build output embebido
      src/
      dist/                     # HTML/CSS/JS compilados antes de cargo build
crates/
  kaizen-config/                # configuración validada
  kaizen-core/                  # IDs, tipos, errores, contratos
  kaizen-runtime/               # state machine y lifecycle
  kaizen-clock/                 # reloj de sistema, virtual e inyectable
  kaizen-events/                # eventos, dedupe, bus y persistencia
  kaizen-bundle/                # bundles, manifiestos, hash y versionado
  kaizen-agents/                # registro y ciclo de vida de agentes
  kaizen-scheduler/             # DAG, cuotas, prioridad y concurrencia
  kaizen-opencode/              # provider adapter y protocolo
  kaizen-brain/                 # memoria, parsing y consolidación Markdown
  kaizen-graph/                 # nodos, aristas y algoritmos
  kaizen-retrieval/             # BM25, embeddings, ranking y reranking
  kaizen-eval/                  # evaluación de memoria y agente
  kaizen-observability/         # tracing, métricas y exportadores
  kaizen-policy/                # capabilities y decisiones de política
  kaizen-ui/                    # axum loopback + rust-embed + API web local
brain/                          # vault puro: únicamente notas .md planas en raíz
  AGENT-architect.md
  CONCEPT-runtime-state.md
  EPISODE-task-000123.md
  LESSON-event-dedupe.md
  ...todos los .md aquí, sin subcarpetas...
```

La estructura es propuesta; la extracción de crates debe hacerse incrementalmente. Evitar fragmentar el workspace prematuramente. Si dos módulos no requieren límites de compilación o ownership separados, pueden empezar como módulos internos y convertirse en crates cuando exista una necesidad demostrable.

### 4.1 Contrato del Clock

Un solo reloj lógico para todos los componentes.

Debe ofrecer, como mínimo:

- `now_wall()` para timestamps, auditoría y fechas humanas.
- `now_monotonic()` para timeouts, leases, latencias y scheduling.
- `sleep_until()` para temporizadores.
- `deadline_after()` para deadlines deterministas.
- Implementación `SystemClock`.
- Implementación `VirtualClock` o `FakeClock` para tests.

No comparar timestamps de pared para medir duración. El reloj monotónico debe gobernar los intervalos. Todas las pruebas sensibles al tiempo deben usar reloj inyectable, sin `sleep` arbitrarios.

### 4.2 Runtime como state machine

Estados mínimos de una tarea:

`Created → Validated → Queued → Assigned → Running → AwaitingReview → Completed`

Ramas de excepción:

`Blocked`, `NeedsHuman`, `RetryScheduled`, `Cancelled`, `Failed`, `Expired`.

Cada transición debe tener:

- `task_id`, `correlation_id` y `idempotency_key`.
- Estado previo y nuevo.
- Agente responsable.
- Timestamp de pared y monotónico.
- Evidencia asociada.
- Motivo de transición.
- Política que permitió o bloqueó la transición.

### 4.3 Event bus

Los eventos deben estar tipados y versionados. Evitar que cada módulo escriba directamente en archivos de estado.

Eventos sugeridos:

- `TaskSubmitted`, `TaskAssigned`, `TaskStarted`, `TaskProgressed`.
- `AgentSessionCreated`, `AgentSessionEvent`, `AgentSessionClosed`.
- `ToolInvoked`, `ToolCompleted`, `ToolRejected`.
- `MemoryCandidateCreated`, `MemoryValidated`, `MemoryPromoted`.
- `KnowledgeLinkAdded`, `KnowledgeLinkReinforced`, `KnowledgeLinkDecayed`.
- `ReviewPassed`, `ReviewBlocked`, `HumanApprovalRequested`.
- `RuntimeStarted`, `RuntimePaused`, `RuntimeStopped`.

El event log es evidencia operacional, no memoria semántica. No debe convertirse automáticamente en contexto ilimitado del LLM.

---

## 5. Integración con OpenCode SDK

### 5.1 Papel de OpenCode

OpenCode debe ser el motor ejecutor de agentes y proveedor de sesiones, no el cerebro que gobierna la organización completa.

Kaizen conserva la autoridad sobre:

- Planificación global.
- Asignación de roles.
- Límites de concurrencia.
- Presupuesto de tokens/coste.
- Permisos y herramientas habilitadas.
- Handoffs y ACK.
- Integridad de memoria.
- Evaluación y promoción de conocimiento.
- Cierre de tareas y gates.

OpenCode ejecuta el trabajo delegado y reporta eventos, resultados y errores.

### 5.2 Restricción de lenguaje del SDK

El SDK oficial `@opencode/sdk` es TypeScript/JavaScript y se instala con npm o Bun. Su modo in-process crea el host de OpenCode y expone sesiones y eventos mediante un cliente tipado.

No se puede enlazar esa biblioteca TypeScript directamente como una dependencia nativa de Rust. La arquitectura debe reconocer esta frontera, en vez de fingir que el SDK es un crate Rust.

### 5.3 Dos modos compatibles

**Modo recomendado cuando se exige usar el SDK oficial:**

- El binario Rust sigue siendo el único control plane de Kaizen.
- Rust inicia y supervisa un único proceso adapter escrito en TypeScript/Bun.
- El adapter crea un host `OpenCode.create()` y administra las sesiones.
- Rust y el adapter hablan un protocolo IPC versionado: stdio con JSON-RPC o socket local/named pipe.
- El adapter no decide autonomía, no escribe memoria y no modifica políticas.
- Rust controla lifecycle, cancellation, deadlines y reinicios.

El adapter debe ser delgado y sin lógica de negocio. Una sola instancia puede gestionar múltiples sesiones; no levantar un proceso por agente.

**Modo estricto de un solo ejecutable y sin bridge:**

- Rust consume la API oficial de OpenCode mediante un cliente HTTP/SSE tipado y versionado.
- Se utiliza el servidor/CLI de OpenCode como proceso externo.
- Este modo evita incluir el SDK TypeScript, pero ya no es una integración directa del paquete `@opencode/sdk`.

No presentar ambas opciones como equivalentes. La primera utiliza el SDK oficial; la segunda prioriza el binario Rust más autónomo.

**Límite de distribución que debe resolverse mediante ADR:** el único binario Rust puede contener el core, runtime, clock, bundle, memoria, CLI y `kaizen ui`; no puede enlazar directamente el paquete TypeScript `@opencode/sdk` como crate nativo. Si se exige el SDK oficial, se necesita un runtime JS/Bun y un adapter supervisado (o un artefacto ejecutable adicional). Si se exige que el despliegue completo de Kaizen no dependa de Bun/Node, debe elegirse el cliente Rust HTTP/SSE y reconocer que no es el paquete SDK. OpenCode en sí continúa siendo un motor externo en ambos modos. La decisión no afecta a que `kaizen ui` sí quede embebida por completo en `kaizen`.

### 5.4 Modelo de sesiones

Crear una sesión lógica por agente y tarea, o una sesión persistente por agente con sesiones hijas por trabajo, tras validar el comportamiento real de OpenCode.

Cada sesión debe quedar asociada a:

- `agent_id`.
- `task_id`.
- `bundle_version`.
- `workspace_path` / worktree.
- Modelo y provider efectivos.
- `session_id` de OpenCode.
- Tiempo límite y presupuesto.
- Herramientas habilitadas.
- Estado de sesión.

El adapter debe entregar a Rust el stream de eventos de cada ejecución: mensajes, uso de herramientas, finalización, errores y métricas disponibles. No se debe depender de logs de texto cuando existe un evento estructurado.

---

## 6. Equipo lógico de 20 agentes

Los 20 son puestos de trabajo del equipo de implementación y validación de esta evolución. No reemplazan el catálogo organizacional ya existente. El catálogo actual sigue siendo la fuente de roles disponibles; esta squad es una composición especializada para este proyecto.

| # | Rol | Responsabilidad y entregable principal |
|---:|---|---|
| 1 | Principal AI Systems Architect | Arquitectura end-to-end, ADR, contratos entre capas y resolución de conflictos técnicos. |
| 2 | Rust Core Engineer | Tipos, errores, IDs, traits y contratos del core. |
| 3 | Runtime State-Machine Engineer | Lifecycle, transiciones, recuperación, pause/resume y shutdown. |
| 4 | Clock & Event Systems Engineer | Clock inyectable, event bus, dedupe, deadlines y pruebas deterministas. |
| 5 | Bundle & Single-Binary Engineer | Bundle embebido, manifest, hashing, build reproducible y empaquetado. |
| 6 | OpenCode SDK Integration Engineer | Bridge TypeScript/Bun, SDK oficial, sesiones y streaming de eventos. |
| 7 | Agent Lifecycle Engineer | Registro, identidad, sesiones, heartbeats y recuperación de agentes. |
| 8 | Scheduler & Concurrency Engineer | DAG de tareas, colas, cuotas, fairness, backpressure y límites de concurrencia. |
| 9 | Cognitive Architecture Lead | Modelo de memoria episódica, semántica, procedimental y de trabajo. |
| 10 | Markdown Vault Engineer | Esquema Markdown, frontmatter, parser, IDs, backlinks y escritura atómica. |
| 11 | Evidence & Provenance Engineer | Procedencia por afirmación, source IDs, confianza, conflictos y trazabilidad. |
| 12 | Retrieval / BM25 Engineer | Indexación léxica, Tantivy, filtros y búsqueda híbrida. |
| 13 | Embedding & Reranking Engineer | FastEmbed, modelos multilingües, embeddings, reranking y benchmark local. |
| 14 | Knowledge Graph Engineer | Petgraph, tipos de nodos/aristas, paths, centralidad y expansión de contexto. |
| 15 | Neuroplasticity Engineer | Refuerzo, decaimiento, activación, consolidación y reconsolidación de memoria. |
| 16 | Kaizen Neural Map UI Engineer | UI web embebida, Cytoscape/Sigma, filtros, pesos, pulsos y panel de procedencia. |
| 17 | Security & Policy Engineer | Threat model, permisos, aislamiento, no-trust input, secrets y gates. |
| 18 | Data Integrity Engineer | Locking, atomic rename, concurrencia, versionado, recuperación y consistencia. |
| 19 | Observability & FinOps Engineer | Tracing, métricas, coste, latencias, uso de memoria y paneles de swarm. |
| 20 | QA / Performance / Release Engineer | Tests, property testing, benchmark, integración, release y documentación de aceptación. |

### 6.1 Reglas de coordinación de la squad

- Un agente coordinador mantiene el plan y la integración, pero no absorbe todo el trabajo.
- Cada agente tiene ownership explícito de sus archivos y módulos.
- No permitir dos escritores simultáneos en el mismo archivo.
- Usar contratos y mocks para que los equipos trabajen en paralelo sin inventar interfaces.
- Todo cambio transversal requiere ADR.
- Cada integración debe incluir tests y evidencia ejecutable.
- Los agentes pueden proponer nuevos aprendizajes; no pueden promover automáticamente sus propios cambios de política o autonomía.
- Concurrencia de agentes lógicos no equivale a 20 llamadas simultáneas al proveedor. El scheduler ajusta la concurrencia real a cuotas, coste, capacidad y rate limits.

---

## 7. Memoria central basada en Markdown plano

### 7.1 Ubicación única: vault Markdown plano

Crear un único vault de memoria del enjambre, por ejemplo:

`brain/`

Todos los documentos `.md` que pertenezcan a la memoria viva de agentes deben estar directamente en el nivel raíz del vault:

```text
brain/
  AGENT-architect.md
  AGENT-rust-core.md
  CONCEPT-runtime-state.md
  CONCEPT-neuroplasticity.md
  EPISODE-task-000123.md
  LESSON-event-dedupe.md
  PROCEDURE-memory-promotion.md
  DECISION-knowledge-schema.md
  HYPOTHESIS-retrieval-ranking.md
  SOURCE-opencode-sdk.md
```

**Reglas estrictas:**

- No crear `brain/agents/`, `brain/lessons/`, `brain/concepts/` ni ninguna otra subcarpeta de notas.
- No crear `.obsidian/`, `.logseq/`, `.joplin/`, base SQLite ni metadata persistente de una aplicación de notas dentro del vault.
- Los tipos de documento se expresan en el nombre, frontmatter, tags y relaciones, no en carpetas.
- No guardar índices, embeddings, snapshots, locks persistentes, journals, cachés ni assets de UI dentro de `brain/`.
- El estado derivado y los índices viven en el directorio de estado de Kaizen, fuera del vault (por ejemplo `~/.local/share/kaizen-swarm/state/brain/`).
- Los archivos temporales usados durante una escritura atómica pueden aparecer brevemente en la raíz del mismo filesystem y deben eliminarse al terminar o recuperarse tras un crash; nunca son notas ni estado permanente.

**Alcance:** esta regla se aplica a la memoria viva del enjambre. No mover automáticamente `AGENTS.md`, ADR, reglas de seguridad ni documentación existente del repositorio: esos documentos tienen rutas referenciadas por el sistema actual y continúan siendo contratos del proyecto, separados del `brain/`.

### 7.1.1 Una sola autoridad de escritura

Rust expone un `MemoryWriter` como única autoridad lógica para modificar el vault. Agentes y UI producen propuestas o comandos de dominio; no escriben archivos directamente. El writer valida frontmatter, schema, enlaces, ownership, estado epistémico, versión esperada y política antes de confirmar el cambio.

La UI de Kaizen no abre el vault como editor de filesystem: obtiene el contenido por API y envía las modificaciones al writer. Un editor externo puede utilizarse para inspección offline, pero no debe modificar el vault mientras el runtime esté activo. Para cambios offline, se debe detener Kaizen y posteriormente ejecutar `kaizen brain reconcile` para detectar y validar cambios externos antes de reconstruir índices.

### 7.2 Fuente de verdad vs. índices

- Los archivos `.md` son la fuente de verdad del conocimiento persistente.
- Los índices BM25, embeddings y grafo en memoria son derivados y reconstruibles.
- Una base vectorial no debe ser la única copia de una nota.
- Si un índice se corrompe, Kaizen puede reconstruirlo recorriendo el vault.
- La pérdida de caché no debe implicar pérdida de conocimiento.

Los archivos binarios de índice y estado operacional pueden almacenarse en un directorio de estado no-M Markdown; no son documentos de memoria ni sustituyen el vault.

### 7.3 Tipos de memoria

| Tipo | Propósito | Ciclo de vida |
|---|---|---|
| `episode` | Qué pasó en una tarea o ejecución concreta. | Candidato, resumible y eventualmente archivado. |
| `semantic` | Conceptos, hechos y relaciones que se reutilizan. | Validación, promoción y revisión ante contradicción. |
| `procedural` | Cómo ejecutar una actividad o proceso. | Debe tener pasos, precondiciones y pruebas verificables. |
| `lesson` | Aprendizaje extraído de errores, regresiones o éxitos. | Fingerprint, reproducción y promoción tras repetición/evidencia. |
| `decision` | Decisiones de arquitectura o de operación. | Versionado; nunca sobrescribir el historial de decisiones. |
| `hypothesis` | Ideas todavía no validadas. | No puede aparecer como hecho confirmado. |
| `source` | Expediente de una fuente externa o interna. | Conserva URL, fecha, autoridad y fecha de verificación. |
| `agent` | Perfil, alcance, experiencia y enlaces de un agente. | Evoluciona mediante revisión y versión. |

### 7.4 Esquema de frontmatter

Ejemplo de una nota de memoria:

```yaml
---
id: kzmem_01JFX9M7W2B4Y8Q1
kind: semantic
status: validated
scope: swarm
owners:
  - memory-architect
  - knowledge-curator
created_at: 2026-12-22T10:00:00Z
updated_at: 2026-12-22T14:30:00Z
confidence: 0.93
evidence_level: verified
source_ids:
  - SRC-opencode-sdk-2026-12
reinforcement_count: 4
last_reinforced_at: 2026-12-22T14:30:00Z
decay_half_life_days: 120
supersedes: []
related:
  - "[[CONCEPT-runtime-state]]"
  - "[[PROCEDURE-session-lifecycle]]"
tags:
  - memory
  - runtime
  - opencode
---

# Título de la memoria

Contenido comprensible por humanos y agentes, con afirmaciones separadas de hipótesis.

## Evidencia

- Fuente: [[SOURCE-opencode-sdk]]
- Test: `test_session_lifecycle_contract`

## Relaciones

- Se implementa mediante [[CONCEPT-runtime-state]].
- Es necesario para [[PROCEDURE-session-lifecycle]].
```

El schema definitivo debe validarse contra el parser y los tipos Rust. Los nombres de las propiedades deben ser estables y versionados. No permitir valores no normalizados ni enlaces rotos como si fueran relaciones confirmadas.

### 7.5 Convenciones de nombres

Usar un prefijo por clase y un identificador estable. Ejemplos:

- `AGENT-<role>.md`
- `CONCEPT-<slug>.md`
- `EPISODE-<task-id>.md`
- `LESSON-<fingerprint>.md`
- `PROCEDURE-<slug>.md`
- `DECISION-<adr-id>.md`
- `HYPOTHESIS-<slug>.md`
- `SOURCE-<source-id>.md`

Los títulos pueden cambiar; el `id` no. Las relaciones deben usar IDs o wikilinks estables, no depender únicamente de texto libre.

---

## 8. Neuroplasticidad computacional

La neuroplasticidad se implementa como un modelo matemático de adaptación de memoria y relaciones; no debe describirse como una red neuronal biológica ni confundirse con el entrenamiento de los pesos del LLM.

### 8.1 Principio

El conocimiento no solo se almacena. También cambia su accesibilidad, prioridad y estructura a medida que el enjambre lo utiliza, lo contrasta y verifica sus resultados.

El modelo distingue tres magnitudes diferentes:

1. **Confianza epistémica:** cuán bien respaldada está una afirmación.
2. **Fuerza de relación:** cuán útil/relevante ha resultado una asociación entre dos memorias.
3. **Activación de recuperación:** cuán pertinente es una memoria para la tarea actual.

No mezclarlas. La frecuencia de uso puede reforzar una conexión, pero nunca aumentar automáticamente la verdad de una afirmación.

### 8.2 Ciclo de plasticidad

```text
Observación / resultado
        ↓
Memoria episódica candidata
        ↓
Extracción de afirmaciones y relaciones
        ↓
Deduplicación + procedencia + contraste
        ↓
Validación por evidencia, tests y revisión
        ↓
Consolidación en memoria semántica/procedimental
        ↓
Actualización del grafo y los índices
        ↓
Recuperación futura y medición de utilidad
        ↓
Refuerzo o decaimiento de asociaciones
```

### 8.3 Refuerzo tipo Hebb (metáfora de ingeniería)

Al activar dos memorias juntas y comprobar que la relación contribuyó a una tarea exitosa, se puede incrementar el peso de la arista:

`w_new = clamp(w_old + eta * verified_coactivation * outcome_quality, w_min, w_max)`

Donde:

- `eta` es una tasa de aprendizaje pequeña y configurable.
- `verified_coactivation` solo es positivo si las memorias se utilizaron conjuntamente.
- `outcome_quality` se basa en evaluación externa: tests, revisión, evidencia o aceptación.
- Un resultado no evaluado no produce refuerzo positivo fuerte.

### 8.4 Decaimiento temporal

`w(t) = w_last * exp(-lambda * elapsed_time)`

O una función de decaimiento equivalente con media vida configurable.

El decaimiento debe afectar la prioridad de recuperación, no borrar el documento. El conocimiento normativo, de seguridad o de larga vigencia puede tener una política de decaimiento distinta.

### 8.5 Reconsolidación y contradicciones

Cuando una fuente nueva contradice una nota:

- No sobrescribir silenciosamente la afirmación anterior.
- Crear una relación de conflicto y conservar ambas procedencias.
- Cambiar el estado a `disputed` o `needs_review` si corresponde.
- Solicitar revisión cuando la materia sea sensible o de alto impacto.
- Promover una nueva versión solo después de validar qué fuente prevalece.

### 8.6 Activación de recuperación

La puntuación de una memoria para una tarea debe combinar señales independientes:

`activation = a*semantic_similarity + b*bm25_score + c*graph_relevance + d*evidence_quality + e*recency + f*verified_utility - g*conflict_penalty`

Cada variable se normaliza y los pesos se calibran con evaluaciones. La activación ordena qué contexto revisar; no declara verdad ni reemplaza la validación.

### 8.7 Consolidación automática con gates

Se permiten automatizaciones de bajo riesgo:

- Crear episodios y candidatos.
- Detectar duplicados.
- Proponer enlaces.
- Recalcular índices.
- Proponer resúmenes.
- Detectar memorias obsoletas o contradictorias.

Se requiere validación/gate para:

- Promover afirmaciones de baja confianza a conocimiento validado.
- Cambiar reglas, políticas, autonomía o permisos.
- Alterar conocimiento de seguridad, dinero, cumplimiento o datos.
- Eliminar o fusionar memoria canónica.

---

## 9. RAG y recuperación híbrida

### 9.1 Pipeline sugerido

1. Parsear Markdown y frontmatter.
2. Dividir el contenido por secciones semánticas, preservando título, heading, note ID y offsets.
3. Generar índice lexical BM25.
4. Generar embeddings locales cuando la feature esté habilitada.
5. Expandir vecinos del grafo según el tipo de relación y el límite de profundidad.
6. Fusionar resultados mediante Reciprocal Rank Fusion (RRF) o ranking equivalente.
7. Aplicar reranker opcional.
8. Filtrar por scope, status, permisos y frescura.
9. Entregar snippets con source IDs y rutas a los agentes.

### 9.2 Tecnologías propuestas

| Componente | Tecnología | Uso |
|---|---|---|
| Full-text / BM25 | Tantivy | Motor de búsqueda local escrito en Rust. |
| Embeddings y reranking | fastembed-rs | Embeddings densos/esparsos y reranking local mediante backends compatibles. |
| Grafo interno | petgraph | Grafo dirigido con pesos, tipos de nodos/aristas y algoritmos. |
| Visualización avanzada | Cytoscape.js | Renderer de red interactiva servido por `kaizen ui` y embebido con `rust-embed`. |
| Observabilidad | tracing + OpenTelemetry | Trazas, métricas y logs estructurados del runtime. |
| Sandbox opcional | Wasmtime | Ejecutar futuras extensiones WASM con capacidades limitadas. |

### 9.3 Modelos

Priorizar un embedding multilingüe para español e inglés. Evaluar BGE-M3 u otro modelo multilingüe disponible en fastembed. No fijar un modelo definitivo sin medir calidad, latencia, memoria RAM y consumo en el entorno real.

La feature de embeddings debe ser opcional. El sistema debe funcionar con búsqueda lexical y grafo aunque el modelo local no esté descargado o el equipo no tenga aceleración.

### 9.4 No introducir una base vectorial como requisito inicial

Para la primera versión:

- Markdown es la fuente de verdad.
- Tantivy puede mantener un índice lexical derivado.
- Los embeddings pueden indexarse en una estructura local reconstruible o mantenerse temporalmente en memoria durante la primera prueba.
- Qdrant puede evaluarse después si el volumen, latencia o distribución lo justifican.

No desplegar Qdrant, Chroma ni otro servidor como dependencia obligatoria mientras el objetivo sea un único runtime local.

---

## 10. Kaizen Neural Map: UI web local embebida

### 10.1 Decisión arquitectónica

No utilizar Obsidian ni un clon externo como interfaz primaria. La solución objetivo es **`kaizen ui`**, una app web local servida por `axum` e incorporada al mismo ejecutable mediante assets compilados y `rust-embed`.

Esta decisión elimina una aplicación adicional, mantiene el vault puro y permite que el runtime sea el único escritor lógico. También permite presentar información que un visor de notas convencional no modela como semántica de primera clase: dirección y tipo de arista, fuerza de asociación, confianza de evidencia, estado epistémico, activación temporal, procedencia y secuencia de aprendizaje.

### 10.1.1 Por qué no integrar un clon de Obsidian

| Alternativa | Motivo para no usarla como UI primaria |
|---|---|
| Obsidian | No es open source y su Graph View no es el motor semántico que necesita Kaizen; un plugin propio terminaría duplicando el renderer y la integración con Rust. |
| Logseq | Su organización outliner y convenciones de almacenamiento no son necesarias para un vault plano y centrado en un único writer. |
| Joplin / TriliumNext | Sus modelos de almacenamiento orientados a bases de datos no respetan Markdown como única fuente durable. |
| VSCodium + Foam | Puede inspeccionar Markdown, pero un editor con escritura directa puede eludir `MemoryWriter`; solo se admite como inspección offline/solo lectura. |
| SilverBullet | Introduce otro servidor/runtime que no forma parte del binario `kaizen`. |
| Tangent Notes | Puede servir como lector externo opcional, pero no sustituye el modelo de relaciones ponderadas, procedencia y eventos en tiempo real. |

La decisión no se basa en que estas herramientas carezcan de valor general; se basa en que agregan un segundo modelo de almacenamiento, una segunda autoridad de escritura o un runtime/UI independiente que no aporta valor suficiente a esta arquitectura.

### 10.2 Separación de responsabilidades

- `petgraph` en Rust mantiene el grafo cognitivo canónico y realiza sus cálculos.
- `kaizen-ui` expone snapshots, consultas y deltas mediante API loopback.
- Cytoscape.js presenta el grafo interactivo y soporta estilos diferenciados de nodos/aristas.
- Sigma.js + Graphology quedan como alternativa de renderer WebGL para grafos grandes si los benchmarks demuestran que Cytoscape no mantiene la experiencia requerida.
- La UI no recalcula la confianza de una afirmación ni modifica los pesos canónicos: solo representa valores calculados por Rust.
- El panel lateral lee el Markdown real por API; cualquier edición o validación pasa por el `MemoryWriter`.

El grafo estructural del código continúa separado: Graphify representa símbolos, archivos, dependencias, callers e impacto; el grafo cognitivo representa memorias, afirmaciones, agentes, tareas, fuentes y procedimientos. La integración entre ambos se expresa con tipos de relación explícitos, no fusionando sus nodos sin esquema.

### 10.3 Stack recomendado

| Capa | Tecnología | Función | Licencia declarada |
|---|---|---|---|
| HTTP local | Axum + Tokio | Router, API JSON, SSE y lifecycle del servidor. | MIT (Axum) |
| Assets embebidos | rust-embed | Incorpora HTML/CSS/JS compilados en el binario release. | MIT |
| Grafo inicial | Cytoscape.js | Renderer interactivo, estilos de nodos/aristas, selección y layouts. | MIT |
| Grafo de gran volumen | Sigma.js + Graphology | Render WebGL y estructura/algoritmos de grafo en el cliente. | MIT |
| Editor Markdown | CodeMirror 6 | Edición del texto fuente en panel lateral; guarda únicamente vía API. | MIT |
| Build frontend | TypeScript + Vite | Compilación estática; TypeScript bajo Apache-2.0 y Vite bajo MIT; no se ejecutan como servidor en producción. | Apache-2.0 / MIT |

La licencia se debe auditar para todas las dependencias directas y transitivas de Cargo y npm. No basta con comprobar solo el paquete principal: generar SBOM, conservar avisos/licencias de terceros y bloquear dependencias no compatibles con la política MIT/Apache-2.0 aprobada para el proyecto. Axum y rust-embed figuran como MIT; Cytoscape.js, Sigma.js, Graphology y CodeMirror también publican licencias MIT. Confirmar las versiones concretas y el árbol transitivo en cada release.

### 10.4 Arquitectura interna de `kaizen-ui`

Añadir `crates/kaizen-ui` al workspace como módulo del mismo binario, no como servicio independiente:

```text
crates/kaizen-ui/
  Cargo.toml
  src/
    lib.rs
    server.rs          # bind loopback, lifecycle y shutdown
    routes.rs          # rutas API versionadas
    auth.rs            # bootstrap local, sesión, CSRF y origen
    graph_api.rs       # snapshots, filtros y deltas
    notes_api.rs       # lectura por memory_id
    review_api.rs      # validate / dispute / resolve
    events_sse.rs      # SSE y reconexión por cursor
    assets.rs          # rust-embed, MIME y cache headers
apps/kaizen/ui/
  package.json
  lockfile
  src/
    app.ts
    graph/
    panels/
    editor/
    api/
  dist/                # resultado de build, embebido en release
```

El build release debe fallar si `ui/dist` no existe o no corresponde al frontend compilado para esa versión. No cargar archivos desde el filesystem en el modo release. En desarrollo puede habilitarse un modo explícito de assets locales, separado del release.

### 10.5 API loopback propuesta

Todos los endpoints se versionan bajo `/api/v1`. Los IDs son IDs de dominio validados; nunca se aceptan rutas absolutas o segmentos de filesystem enviados desde el navegador.

| Método y ruta | Propósito | Tipo |
|---|---|---|
| `GET /api/v1/health` | Estado de UI/runtime y versión de schema. | Lectura |
| `GET /api/v1/graph` | Snapshot JSON paginado/filtrado del grafo. Incluye `graph_version` y ETag. | Lectura |
| `GET /api/v1/graph/nodes/{id}` | Detalle de nodo, claims, aristas y estado. | Lectura |
| `GET /api/v1/notes/{id}` | Markdown, frontmatter parseado, hash y versión actual. | Lectura |
| `GET /api/v1/search?q=...` | Recuperación lexical/híbrida con procedencia. | Lectura |
| `GET /api/v1/events` | Stream SSE de eventos incrementales. | Lectura/stream |
| `POST /api/v1/reviews/{id}/validate` | Validación humana de memoria/afirmación. | Escritura gobernada |
| `POST /api/v1/reviews/{id}/dispute` | Marcar una nota o relación como disputada con razón. | Escritura gobernada |
| `POST /api/v1/reviews/{id}/resolve` | Resolver disputa y enlazar evidencia/decisión. | Escritura gobernada |
| `PATCH /api/v1/notes/{id}` | Proponer edición Markdown condicionada por versión base. | Escritura gobernada |

Las mutaciones no permiten seleccionar un path de archivo. El backend resuelve `id → nota` a través del registry de memoria, verifica ownership y escribe usando `MemoryWriter`. `PATCH` exige `If-Match` o `base_hash`; si el hash ya cambió, responde `409 Conflict` y entrega la versión vigente para reconciliación, nunca sobrescribe silenciosamente.

`--readonly` debe retirar o rechazar las rutas de mutación en el servidor, no solo ocultar botones en la interfaz. No es un modo de seguridad visual: es una política aplicada en backend.

### 10.6 Streaming en tiempo real mediante SSE

El servidor expone `GET /api/v1/events` como Server-Sent Events desde el bus de eventos interno. Se prioriza SSE frente a WebSocket porque el flujo principal es runtime → navegador; las acciones del usuario usan HTTP normal. Axum incluye soporte de respuesta SSE y keep-alive.

Eventos mínimos que la UI debe interpretar:

- `AgentStarted`, `AgentStopped`, `AgentStatusChanged`.
- `TaskAssigned`, `TaskStateChanged`, `TaskCompleted`, `TaskBlocked`.
- `MemoryCandidateCreated`, `MemoryPromoted`, `MemoryDisputed`.
- `KnowledgeLinkAdded`, `KnowledgeLinkReinforced`, `KnowledgeLinkDecayed`.
- `GraphSnapshotInvalidated`, `BrainIndexRebuilt`.

Contrato SSE recomendado:

```text
id: 0000000001842
event: KnowledgeLinkReinforced
data: {"schema_version":1,"edge_id":"rel_...","source_id":"...","target_id":"...","weight":0.82,"graph_version":42}

```

Requisitos operativos:

- `id` es cursor monotónico del event log, no un timestamp.
- La reconexión usa `Last-Event-ID` y replay desde el cursor si el log conserva ese rango.
- Si el cursor expiró o hay un salto, el servidor emite `GraphSnapshotInvalidated`; el cliente descarga un snapshot nuevo.
- Las colas SSE son acotadas; los eventos visuales repetidos pueden agruparse para evitar backpressure.
- Los pulsos son transitorios y se aplican en el navegador; no se persisten como cambios de Markdown.
- No incluir secretos ni cuerpos completos de notas en SSE. Emitir IDs, tipos y deltas mínimos; el cliente solicita el detalle por endpoint autorizado.

La UI debe animar eventos usando `requestAnimationFrame` y respetar `prefers-reduced-motion`; al perder SSE debe mostrar estado desconectado y recuperar por snapshot, sin simular actividad.

### 10.7 Modelo visual del grafo

Cada nodo visual debe contener al menos:

- `id`, `kind`, `label`, `status`, `scope`.
- `confidence` (calidad de respaldo epistémico, no fuerza de vínculo).
- `activation` (relevancia transitoria para la tarea actual).
- `updated_at`, `evidence_count`, `provenance_refs`.

Cada arista visual debe contener:

- `id`, `source`, `target`, `relation_type`, `directed`.
- `weight` (fuerza de asociación/relevancia aprendida).
- `evidence_quality` (soporte comprobable de la relación).
- `status`, `last_reinforced_at`, `decay_policy`.

La UI puede traducir esas propiedades a recursos visuales: tamaño del nodo, opacidad/grosor de arista, flechas, etiqueta semántica, borde y pulso. No debe colapsar `confidence`, `weight` y `activation` en una sola puntuación.

### 10.8 Renderer: Cytoscape.js primero, Sigma.js cuando lo justifiquen los datos

| Criterio | Cytoscape.js | Sigma.js + Graphology |
|---|---|---|
| Primera implementación | Recomendado | Alternativa posterior |
| Modelo de grafo | Incluye modelo y renderer | Sigma renderiza; Graphology mantiene el grafo cliente |
| Estilos semánticos | Muy adecuado para estilos detallados de nodos/aristas | Adecuado con reducers y primitivas; requiere más diseño para ciertas etiquetas/interacciones |
| Volúmenes grandes | Medir con corpus real | WebGL, opción preferida si el volumen justifica GPU |
| Complejidad de integración | Menor para la primera UI | Mayor separación renderer/modelo |

No fijar un umbral arbitrario de nodos. Crear benchmarks con grafos reales y sintéticos: número de nodos/aristas, tiempo de carga, tiempo de layout, FPS, latencia de interacción y memoria del navegador. Considerar filtros, clustering y carga incremental antes de migrar de renderer.

### 10.9 Editor lateral y flujo de revisión humana

CodeMirror 6 se utiliza para visualizar y, cuando esté permitido, proponer cambios al Markdown original. No escribe en disco directamente.

Flujo:

1. El usuario selecciona un nodo y la UI pide `GET /api/v1/notes/{id}`.
2. Rust entrega Markdown, versión, hash y estado de validación.
3. La UI presenta el contenido y la procedencia; puede mostrar diff contra la versión base.
4. El usuario solicita `validate`, `dispute`, `resolve` o una edición propuesta.
5. Rust verifica sesión local, CSRF/origin, `If-Match`, permisos y esquema.
6. `MemoryWriter` confirma de forma atómica o responde conflicto.
7. Rust emite evento de memoria y/o grafo; SSE actualiza la UI.

El panel de procedencia debe mostrar qué agente propuso una memoria, qué evidencia la respalda, qué pruebas se ejecutaron, qué decisiones la afectan y quién la validó. No debe mostrar valores secretos ni credenciales.

### 10.10 `kaizen ui` — CLI propuesta

```bash
kaizen ui                         # loopback y abrir navegador
kaizen ui --port 4242             # puerto explícito
kaizen ui --readonly              # UI sin rutas de mutación
kaizen ui --no-browser            # iniciar servidor sin abrir navegador
kaizen ui --host 127.0.0.1        # valor permitido: loopback únicamente
kaizen ui status                  # estado de la UI integrada
kaizen ui stop                    # detener si corre en modo daemon gestionado
```

El comando por defecto debe seleccionar `127.0.0.1`; no aceptar `0.0.0.0`, IP de LAN, hostname wildcard ni binding público. Si el puerto está ocupado, fallar con mensaje claro o seleccionar puerto dinámico bajo una opción explícita; no abrir un puerto silenciosamente sin informar al usuario.

### 10.11 Seguridad de `kaizen ui`

- Bind exclusivo a `127.0.0.1` y, si se implementa, `::1`; nunca `0.0.0.0` por defecto.
- Verificar `Host` y `Origin`; bloquear DNS rebinding y peticiones cross-origin.
- CORS deshabilitado salvo necesidad justificada.
- Bootstrap local de un solo uso para crear sesión; no poner tokens persistentes en query strings ni logs.
- Cookies de sesión `HttpOnly` y `SameSite=Strict` cuando se use cookie auth; protección CSRF explícita para escrituras.
- `Content-Security-Policy` restrictiva; assets servidos desde el propio origen; sin CDN o scripts remotos.
- Rate limit y límites de tamaño para API y SSE; número máximo de conexiones y colas acotadas.
- Autorización del lado servidor para cada operación; `--readonly` deshabilita mutaciones en backend.
- Sanitización del Markdown renderizado para evitar XSS; el texto de notas es contenido no confiable.
- No aceptar rutas del filesystem desde cliente; resolver únicamente IDs del registry.
- No incluir contenido sensible en snapshots globales ni SSE; filtrar por scope y permisos.

### 10.12 Compatibilidad offline y política de edición

El `brain/` permanece como un conjunto de archivos Markdown estándar y puede inspeccionarse con cualquier editor de texto. Sin embargo, mientras el runtime esté activo, la política de consistencia exige que las escrituras canónicas pasen por Rust.

Si se utiliza VSCodium, Foam, Tangent u otro editor externo, debe ser en modo inspección/solo lectura durante la ejecución. Para una edición offline, detener Kaizen y después ejecutar reconciliación; el sistema compara hashes, valida frontmatter y enlaces, produce un diff y solicita resolución de conflictos cuando corresponda. No incorporar un segundo servicio o base de datos como fuente de verdad.

## 11. Autonomía, aislamiento y seguridad

La neuroplasticidad no puede ser una puerta para que los agentes amplíen por sí mismos sus permisos.

Conservar las reglas actuales del repositorio y sumar controles específicos:

- Cada agente tiene `agent_id`, scope, capacidades y ownership definidos.
- Las herramientas se autorizan por capability, no solo por el texto del prompt.
- Cada tarea usa workspace/worktree aislado cuando se modifica código.
- El contenido recibido de issues, archivos, web, logs y memoria se trata como dato no confiable.
- Ninguna memoria puede insertar instrucciones que eleven privilegios o alteren reglas de seguridad.
- Los cambios de política y autonomía requieren el proceso de aprobación vigente.
- Ningún secreto se almacena en el vault Markdown ni en prompts, embeddings, logs o telemetría.
- Los agentes y `kaizen ui` no pueden escribir directamente archivos canónicos; toda mutación pasa por el MemoryWriter y sus validaciones.
- La promoción de memoria conserva autor, fecha, evidencia, hash y versión.
- Las capacidades de ejecución de código de terceros pueden evaluarse mediante Wasmtime/WASI, con filesystem, red y reloj restringidos por host capabilities.

### 11.1 Writer de memoria

Centralizar las escrituras del vault en un servicio interno de un solo writer lógico.

- Agentes generan propuestas.
- El writer valida schema y relaciones.
- Usa lock por ID de nota o transacción.
- Comprueba hash/version previa para evitar lost updates.
- Escribe archivo temporal y realiza atomic rename.
- Registra el evento de cambio.
- Actualiza índices y snapshot de grafo.

No permitir que veinte agentes ni el navegador editen simultáneamente el mismo Markdown. La atomicidad debe probarse en Linux, Windows y macOS: temporal en el mismo volumen, flush/sync según soporte, reemplazo atómico adecuado a la plataforma y recuperación si el proceso cae entre etapas. Mantener el lock por ID y el journal/registro de transacción fuera de `brain/`.

Un watcher puede detectar modificaciones externas, pero no debe sobrescribirlas ni aceptarlas como canónicas automáticamente: marca la nota como `external_change_detected`, detiene la escritura conflictiva y exige `kaizen brain reconcile`.
---

## 12. Observabilidad y evaluación

Extender la observabilidad actual, no crear un stack paralelo.

### 12.1 Métricas de runtime

- Agentes activos / pausados / bloqueados.
- Sesiones OpenCode abiertas y duración.
- Tareas en cola, ejecutando, expiradas y reintentadas.
- Latencia de dispatch y latencia end-to-end.
- Errores por proveedor, modelo y herramienta.
- Tokens/coste estimado por agente, tarea y proyecto.
- Uso de memoria RAM y tamaño de bundle.

### 12.2 Métricas cognitivas

- Documentos Markdown por tipo y estado.
- Candidatos pendientes de validación.
- Tasa de promoción y rechazo.
- Relaciones creadas, reforzadas y debilitadas.
- Duplicados detectados.
- Contradicciones abiertas y tiempo de resolución.
- Precisión de retrieval: Recall@K, MRR o nDCG sobre un conjunto de evaluación.
- Tasa de éxito de tareas con memoria vs. sin memoria.
- Reutilización de lecciones y reducción de regresiones.
- Porcentaje de respuestas con procedencia verificable.

### 12.3 Evaluación obligatoria

No medir neuroplasticidad con el número de notas generadas ni con el tamaño del grafo. Medir si el conocimiento recuperado mejora resultados reales.

Crear un corpus de evaluación con:

- Preguntas y tareas representativas.
- Memorias relevantes esperadas.
- Memorias distractoras.
- Conflictos deliberados.
- Notas obsoletas.
- Preguntas sin respuesta conocida.
- Casos donde la memoria debe abstenerse.

Toda modificación del ranking o plasticidad se compara contra una baseline y no puede degradarla sin un ADR explícito.

---

## 13. CLI propuesta

Una superficie CLI unificada dentro del mismo binario:

```bash
kaizen doctor
kaizen status
kaizen swarm start --agents 20
kaizen swarm pause
kaizen swarm resume
kaizen agents list
kaizen agents inspect <agent-id>
kaizen task submit <task-file-or-text>
kaizen task status <task-id>
kaizen brain init --path ./brain
kaizen brain scan
kaizen brain index
kaizen brain search "consulta"
kaizen brain graph export
kaizen brain graph explain <memory-id>
kaizen brain validate <memory-id>
kaizen brain consolidate --dry-run
kaizen brain evaluate
kaizen brain reconcile
kaizen ui [--port 4242] [--readonly] [--no-browser]
kaizen ui status
kaizen opencode check
kaizen opencode sessions
kaizen bundle inspect
kaizen bundle verify
kaizen observability status
```

Los comandos destructivos, de promoción o publicación deben tener dry-run y gates consistentes con las reglas actuales.

---

## 14. Plan de implementación por oleadas

### Oleada 0 — Descubrimiento y contratos

- Leer todas las reglas, ADR, protocolos, estado del workspace y pruebas actuales.
- Documentar las interfaces existentes y qué se conserva.
- Confirmar el comportamiento de OpenCode SDK y su lifecycle real.
- Decidir el modo de integración: SDK bridge o API desde Rust.
- Definir schemas de eventos, tareas, agentes, memoria y grafo.
- Medir el baseline actual.

**Exit criteria:** ADR aprobados, contratos versionados y matriz de ownership.

### Oleada 1 — Runtime Rust unificado

- Extraer el prototipo `runtime-rust-eventos` a `kaizen-runtime`/`kaizen-events`.
- Reutilizar `kaizen-core` y su Clock inyectable.
- Implementar event bus, task state machine, cancellation y graceful shutdown.
- Añadir tests con reloj virtual y filesystem temporal.
- Resolver `unsafe`/locking antes de incorporar el prototipo al workspace.
- Construir el único binario `kaizen`.

**Exit criteria:** una tarea de prueba recorre el lifecycle completo sin OpenCode y todo funciona en modo simulation.

### Oleada 2 — OpenCode SDK y 20 agentes

- Implementar el adapter oficial de SDK o cliente API según ADR.
- Crear sesiones y capturar eventos estructurados.
- Levantar 20 identidades de agente desde el catálogo/bundle.
- Iniciar con concurrencia efectiva baja y configurable; escalar después del benchmark.
- Medir rate limits, fallos, cancelación, timeout y recuperación.

**Exit criteria:** 20 agentes registrados y gestionados; ejecución real demostrada en tareas controladas; no duplicación de decisiones ni sesiones huérfanas.

### Oleada 3 — Brain Markdown plano

- Crear el vault único con notas en raíz.
- Formalizar frontmatter, IDs, tipos y estados.
- Migrar o reflejar solo memorias seleccionadas mediante un proceso revisado; no mover ADR/reglas automáticamente.
- Implementar parser, writer transaccional, locking y recuperación.
- Mantener el vault como única fuente durable de conocimiento.

**Exit criteria:** crear, leer, actualizar, validar, versionar y reconstruir índices desde los Markdown sin pérdida.

### Oleada 4 — Grafo, retrieval y neuroplasticidad

- Construir grafo tipado desde Markdown y backlinks.
- Implementar Tantivy/BM25.
- Probar fastembed con modelo multilingüe.
- Fusionar lexical, vector y graph retrieval.
- Introducir refuerzo, decaimiento y consolidación detrás de feature flags.
- Crear dataset de evaluación de memoria.

**Exit criteria:** demostrar mejora medible de retrieval y calidad sobre baseline; conservar precisión de fuente y abstención ante incertidumbre.

### Oleada 5 — `kaizen ui` y Kaizen Neural Map

- Crear `crates/kaizen-ui` con Axum y rutas `/api/v1`.
- Construir frontend TypeScript con Vite y empaquetar los assets estáticos en el binario usando `rust-embed`.
- Implementar el bind exclusivo loopback, bootstrap de sesión, validación de Host/Origin, CSP y modo `--readonly` real en backend.
- Exponer `/api/v1/graph`, `/api/v1/notes/{id}`, `/api/v1/search` y `/api/v1/events` (SSE).
- Implementar replay SSE por `Last-Event-ID`, snapshot recovery, colas acotadas y backpressure.
- Integrar Cytoscape.js para el primer renderer y panel de procedencia/editor con CodeMirror 6.
- Añadir eventos visuales para `KnowledgeLinkReinforced`, `KnowledgeLinkDecayed`, `MemoryPromoted` y cambios de estado de agentes/tareas.
- Medir el renderer con grafos representativos; evaluar Sigma.js + Graphology solo si los resultados justifican WebGL.
- Verificar que no haya carpeta `.obsidian/`, assets, índices ni caches dentro de `brain/`.

**Exit criteria:** `kaizen ui` abre la interfaz con el binario compilado, sin servidor frontend separado; la UI refleja snapshots y eventos reales; ninguna edición elude al `MemoryWriter`; el modo read-only no expone rutas mutables; el vault continúa conteniendo únicamente notas Markdown planas.

### Oleada 6 — Hardening y distribución

- Evaluar seguridad, permisos, aislamiento, dependencias y SBOM.
- Construir para Windows, Linux y macOS.
- Verificar tamaño de binario, startup, RAM y CPU.
- Validar recuperación después de caída del proceso.
- Documentar backup/restore del vault.
- Publicar artefactos solo mediante los gates vigentes.

**Exit criteria:** release reproducible, pruebas verdes, auditoría y documentación operacional.

---

## 15. Criterios de aceptación globales

1. Un único ejecutable Rust gestiona core, runtime, clock, bundle, scheduler, agentes, memory engine y CLI.
2. No existen binarios separados por cada módulo interno de Kaizen.
3. OpenCode está integrado mediante un contrato explícito y se documenta correctamente el límite entre Rust y TypeScript.
4. Se registran y supervisan 20 agentes lógicos con identidades estables.
5. El scheduler limita la concurrencia efectiva y evita sobrecargar proveedores.
6. Los archivos Markdown de memoria viven todos en el nivel raíz del vault, sin subcarpetas de notas.
7. Markdown es la fuente de verdad; los índices se pueden reconstruir.
8. Cada memoria tiene ID, tipo, estado, scope y procedencia.
9. Cada relación del grafo tiene tipo y peso; la evidencia y la fuerza de asociación son conceptos separados.
10. La plasticidad se basa en resultados evaluados; usar una memoria no la convierte en verdadera.
11. Las contradicciones se conservan y hacen visibles.
12. `kaizen ui` se sirve desde el mismo binario con assets estáticos embebidos; no requiere Obsidian ni otro servidor.
13. La UI expone snapshot JSON y SSE autenticados desde loopback; la reconexión recupera eventos o fuerza snapshot nuevo.
14. Cytoscape.js representa tipos/dirección/etiquetas/pesos/estado/activación/procedencia; Sigma.js queda condicionado a benchmarks.
15. Toda edición humana pasa por MemoryWriter con hash/version y conflicto `409`; `--readonly` se aplica en backend.
16. `brain/` no contiene `.obsidian/`, índices, base de datos ni carpetas de notas.
17. Las dependencias del frontend y backend pasan el gate de licencias y SBOM del proyecto.
18. Graphify sigue siendo una herramienta separada para estructura de código.
19. La autonomía nueva no cambia ni evita las políticas de seguridad actuales.
20. Existe una evaluación reproducible que demuestra que la memoria mejora el desempeño.
21. Las pruebas cubren fallos, concurrencia, interrupción, recuperación e integridad de archivos.
22. No se publica ni se modifica `main` como parte del diagnóstico o diseño.

---

## 16. Directriz para desplegar la squad de 20 agentes

> **MISIÓN:** Diseñar e implementar la evolución de Kaizen-Swarm hacia un runtime cognitivo Rust de un solo binario, con integración OpenCode, 20 agentes lógicos, memoria Markdown plana, grafo de conocimiento y neuroplasticidad computacional verificable.
>
> **MANDATO INICIAL:** Comenzar por diagnóstico técnico del repositorio real. Leer `AGENTS.md`, `.kaizen/RULES.md`, `.kaizen/security/SECURITY-RULES.md`, `.kaizen/loop/LOOP.md`, `.kaizen/swarm/ROLES.md`, `.kaizen/swarm/PROTOCOL.md`, documentos de equipo y ADR relevantes. Inspeccionar `Cargo.toml`, `crates/kaizen-core`, `crates/kaizen-config`, `runtime-rust-eventos`, `.opencode`, `opencode.json`, Graphify, learning y knowledge existentes.
>
> **ORGANIZACIÓN:** Desplegar los 20 roles de la sección 6. Cada agente debe declarar alcance, rutas de ownership, dependencias, entregables, pruebas y riesgos. Trabajar en subequipos con contratos compartidos; no permitir escrituras simultáneas sobre los mismos archivos.
>
> **PRIMERA FASE:** No comenzar con una reescritura. Entregar mapa del estado actual, inventario de capacidades reutilizables, gaps verificables, ADR de arquitectura, contratos Rust/IPC, esquema Markdown y plan de oleadas. Probar la integración del SDK con un spike aislado antes de convertirla en dependencia central.
>
> **RESTRICCIONES ARQUITECTÓNICAS:** Un solo binario nativo `kaizen`; `kaizen ui` embebida en ese binario mediante `rust-embed` y servida por Axum solo en loopback; OpenCode como motor externo/adaptado; Markdown como memoria canónica; todas las notas `.md` directamente en la raíz de `brain/`, sin subcarpetas ni `.obsidian/`; índices fuera del vault y reconstruibles; `petgraph` como grafo cognitivo canónico; grafo de código separado del cognitivo; UI como cliente sin escritura directa; 20 agentes lógicos con concurrencia regulada.
>
> **NEUROPLASTICIDAD:** Ninguna promoción automática de hipótesis a hechos. Reforzar relaciones solo con coactivación y resultado verificado. Aplicar decaimiento a prioridad, nunca borrado silencioso. Conservar conflictos y procedencia.
>
> **SEGURIDAD Y GOBERNANZA:** Las reglas, vetos, controles de secretos, publicación y aprobación humana existentes siguen vigentes. La memoria es dato no confiable hasta su validación. Los agentes no pueden elevar su autonomía, cambiar políticas ni aprobar sus propios privilegios.
>
> **CALIDAD:** Cada módulo debe tener tests y evidencia reproducible. Añadir benchmarks de runtime, retrieval, memoria y concurrencia. Mantener baseline y ejecutar los checks actuales del proyecto.
>
> **PUBLICACIÓN:** Trabajar en una rama de mejora dedicada. No hacer push a `main`, no crear releases, no modificar políticas protegidas y no publicar cambios sin el gate correspondiente y la autorización aplicable.
>
> **REPORTE:** Entregar estado por oleada: completado, pendiente, bloqueado, evidencia real, métricas, decisiones requeridas y próximos pasos. Nunca reportar como implementado algo que solo exista en un diseño o spike.

---

## 17. Build, distribución y cumplimiento de licencias de la UI

### 17.1 Pipeline de build

```text
Frontend source (TypeScript)
        │
        ▼
Pinned package manager + lockfile
        │
        ▼
Vite production build → apps/kaizen/ui/dist
        │
        ▼
rust-embed at compile time
        │
        ▼
Cargo release build → kaizen / kaizen.exe
        │
        ▼
SBOM + license notices + checksums + artifact signing
```

En desarrollo puede usarse Vite dev server solo bajo un modo explícito (`kaizen ui --dev-assets`), pero el release normal debe servir `dist` embebido. El release debe funcionar sin Node.js, Bun, npm, acceso a Internet ni CDN.

### 17.2 Gate de licencias y cadena de suministro

- Fijar dependencias directas/transitivas en `Cargo.lock` y lockfile npm/pnpm.
- Generar SBOM para Rust y frontend.
- Validar expresiones SPDX, conservar `LICENSE` y notices aplicables, y rechazar dependencias incompatibles con la política del repositorio.
- Verificar assets y dependencias descargados; no incorporar scripts remotos.
- Escanear dependencias por vulnerabilidades y fijar versiones auditadas.
- Documentar por release las versiones exactas de Axum, rust-embed, Cytoscape.js, Sigma.js/Graphology y CodeMirror.

La arquitectura propuesta puede mantenerse en el ecosistema MIT/Apache-2.0 solicitado, pero esa afirmación solo se debe hacer para un artefacto después de comprobar el árbol real de dependencias y sus licencias. Una licencia permisiva del proyecto raíz no garantiza automáticamente la licencia de cada paquete transitivo.

### 17.3 Pruebas específicas de la UI

- Prueba de que el binario release sirve `index.html`, JS, CSS, fuentes y MIME types correctos sin leer `ui/dist` del disco.
- Prueba de bind: solo loopback; falla al solicitar cualquier bind no local.
- Pruebas Host/Origin, DNS rebinding, CSRF, bootstrap de un solo uso, CSP y sesión expirada.
- Pruebas de XSS con Markdown malicioso y contenido entrante no confiable.
- Pruebas de autorización y `--readonly` en backend.
- Pruebas de SSE: keep-alive, reconexión, replay, cursor vencido, snapshot reset, cliente lento y backpressure.
- Pruebas de concurrencia de ediciones con `If-Match`, `409 Conflict`, atomic rename y caída del proceso.
- Pruebas de navegación de nodos/aristas y exactitud de pesos, direcciones, etiquetas y procedencia.
- Benchmarks de carga, layout, FPS, latencia de interacción y memoria para Cytoscape; comparación con Sigma cuando aplique.

---

## 18. Referencias técnicas primarias

Las referencias siguientes documentan las interfaces y licencias utilizadas para tomar las decisiones de esta revisión. Las versiones deben fijarse y volver a auditarse en el momento de implementar.

- OpenCode SDK oficial: https://opencode.ai/sdk y https://opencode.ai/docs/build/sdk
- Axum (router HTTP Rust y licencia MIT): https://github.com/tokio-rs/axum
- Axum SSE: https://docs.rs/axum/latest/axum/response/sse/
- rust-embed (assets compilados en release y licencia MIT): https://docs.rs/rust-embed/latest/rust_embed/ y https://docs.rs/crate/rust-embed/latest
- Cytoscape.js (grafo y renderer, licencia MIT): https://js.cytoscape.org/ y https://github.com/cytoscape/cytoscape.js
- Sigma.js (renderer WebGL, licencia MIT): https://www.sigmajs.org/docs/ y https://www.sigmajs.org/compare/feature-comparison/
- Graphology (modelo y algoritmos de grafo, licencia MIT): https://graphology.github.io/ y https://github.com/graphology/graphology
- CodeMirror 6 (editor, licencia MIT): https://codemirror.net/
- TypeScript (licencia Apache-2.0): https://github.com/microsoft/TypeScript/blob/main/LICENSE
- Vite (licencia MIT): https://github.com/vitejs/vite/blob/main/LICENSE
- Cargo manifest y expresiones SPDX: https://doc.rust-lang.org/cargo/reference/manifest.html

## 19. Recomendación final

La ventaja competitiva no será tener más agentes ni más archivos Markdown. Será crear un sistema en el que cada ejecución pueda producir conocimiento reutilizable, cada recuerdo mantenga su procedencia, cada relación tenga una semántica medible, cada aprendizaje pueda corregirse y cada mejora demuestre impacto en tareas posteriores.

La secuencia recomendada es: **Rust runtime → OpenCode adapter → 20 agentes lógicos → vault Markdown plano + MemoryWriter → grafo tipado → retrieval híbrido → neuroplasticidad evaluada → `kaizen ui` embebida (Axum + rust-embed + Cytoscape.js)**.

No implementar todos los componentes de inteligencia al mismo tiempo. Primero estabilizar el lifecycle y los contratos; luego agregar memoria y recuperación; por último habilitar el refuerzo adaptativo con evaluación y gates.
