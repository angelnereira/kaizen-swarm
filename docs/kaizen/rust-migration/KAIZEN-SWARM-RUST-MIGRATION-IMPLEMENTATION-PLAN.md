# KAIZEN-SWARM — Plan de implementación y acción
## Migración nativa a Rust y creación de una capacidad especializada para migrar proyectos hacia Rust

**Tipo:** Documento de implementación para equipos de agentes  
**Estado:** Propuesta técnica lista para revisión y aprobación humana  
**Proyecto:** [angelnereira/kaizen-swarm](https://github.com/angelnereira/kaizen-swarm)  
**Rama de referencia:** `main`  
**Versión declarada en `VERSION`:** `1.3.2`  
**Fecha de inspección del repositorio:** 11 de diciembre de 2026  
**Árbol de archivos inspeccionado:** `58256d2999a155f3a5eece0723acc5624f8796f1`  
**Herramienta de migración evaluada:** [Rust Anything](https://github.com/erkamyaman/rust-anything)

---

## 1. Mandato y resultado esperado

Kaizen-Swarm debe evolucionar hacia una implementación **100 % Rust en toda la lógica ejecutable propia del proyecto** y, al mismo tiempo, adquirir una capacidad permanente de ingeniería para analizar, planificar, migrar y verificar aplicaciones, servicios, módulos y componentes de otros lenguajes hacia Rust.

El resultado tiene dos líneas de trabajo que deben avanzar coordinadas, pero sin confundirse:

1. **Migración interna de Kaizen-Swarm:** reemplazar por implementaciones Rust las herramientas, scripts, procesos, servicios y runtimes que pertenecen al proyecto, preservando el comportamiento, las políticas, los contratos, los datos y las integraciones existentes.
2. **Capacidad reutilizable de migración:** incorporar agentes, skills, plantillas, evaluadores y flujos de trabajo capaces de ejecutar migraciones Rust en proyectos externos o componentes aislados, independientemente del lenguaje de origen, siempre que exista una estrategia verificable para ese lenguaje.

La migración no se considera terminada porque el código compile. Se considera terminada cuando los comportamientos requeridos están documentados, cubiertos por evidencia reproducible, verificados en Rust, desplegados con reversibilidad y cuando ya no queda lógica ejecutable propia pendiente en los lenguajes anteriores.

### 1.1 Objetivos obligatorios

- Consolidar un workspace Rust como base única de compilación, pruebas, lint, empaquetado y publicación.
- Migrar la lógica de los comandos `scripts/kaizen-*`, herramientas auxiliares, servicios locales, runtime, instaladores, diagnósticos, validadores, exportadores y herramientas de seguridad.
- Preservar la interfaz de operación actual de Kaizen-Swarm: comandos, argumentos, códigos de salida, formatos de datos, rutas, eventos, mensajes y efectos secundarios, salvo cambios aprobados mediante ADR.
- Mantener OpenCode, GitHub, los clientes MCP, Grafana, Prometheus, n8n y los proveedores oficiales externos como sistemas integrados, no como código que Kaizen-Swarm deba reescribir.
- Integrar Rust Anything en el flujo de trabajo de los agentes como herramienta de análisis, captura de comportamiento, comparación y gates de migración, con versión fijada y permisos controlados.
- Añadir agentes especializados para cubrir las etapas de una migración de cualquier proyecto hacia Rust.
- Mantener las políticas actuales de seguridad, veto, evidencia, worktrees, ownership, handoffs, ACK, calidad y aprobación humana.
- Retirar el código antiguo solo cuando exista evidencia de equivalencia, un procedimiento de rollback y aprobación de los responsables.

### 1.2 Definición verificable de «100 % Rust»

Para este proyecto, **100 % Rust** significa que toda lógica ejecutable y mantenida por Kaizen-Swarm se implementa en Rust. Incluye:

- CLI y comandos del framework.
- Runtime, scheduler, workers y procesos de coordinación.
- Servicios HTTP locales, inbox, webhook y exportadores.
- Gobernanza ejecutable, autorización, validación y enforcement de políticas.
- Gestión de agentes, generación/sincronización de configuraciones y herramientas.
- Gestión de equipos, issues locales, buzones, leases, ACK y ownership.
- Conocimiento, aprendizaje, evaluación, métricas y feedback cuando exista lógica ejecutable propia.
- Bóveda, redacción de secretos, auditoría y herramientas de seguridad.
- Instalación, diagnóstico, actualización, release, empaquetado y mantenimiento.
- Herramientas de pruebas y automatización desarrolladas específicamente para el proyecto.

**No se exige convertir a Rust los formatos declarativos ni las plataformas externas.** Permanecen en su formato nativo:

- Markdown: instrucciones, prompts, agentes, ADR, runbooks, documentación y contratos humanos.
- JSON/JSONL/YAML/TOML/ENV: catálogos, schemas, políticas, estados, datos, configuración y workflows.
- GitHub Actions: workflows YAML; sus pasos deben delegar la lógica del framework a binarios Rust.
- Dockerfile y Docker Compose: manifiestos de construcción/orquestación.
- Dashboards y configuración declarativa de Grafana/Prometheus.
- OpenCode y clientes MCP: aplicaciones externas que Kaizen-Swarm integra mediante sus interfaces.
- GitHub, proveedores de modelos, n8n y WhatsApp BSP oficial: servicios externos accesibles mediante adaptadores Rust.

No se aceptará que Bash, Python o PowerShell sigan conteniendo lógica de negocio, reglas, seguridad, orquestación o procesamiento de datos. Durante una transición podrán existir wrappers temporales, pero cada uno debe tener un issue de eliminación, fecha/condición de retiro y ninguna lógica sustantiva. La definición final exige eliminar también esos wrappers propios cuando ya no sean necesarios para bootstrap.

### 1.3 Fuera de alcance

- Reescribir OpenCode, GitHub, MCP, Grafana, Prometheus, Docker, n8n o las plataformas de mensajería.
- Migrar automáticamente todos los repositorios de usuario sin diagnóstico, contrato de comportamiento y autorización del propietario.
- Reemplazar tecnologías externas solo por preferencia de lenguaje, sin demostrar una mejora o una necesidad técnica.
- Cambiar las políticas de autonomía, los vetos, el dueño del proyecto o las obligaciones de aprobación humana como efecto colateral de la migración.

---

## 2. Estado actual comprobado del repositorio

La inspección se realizó sobre el árbol de `main` y los archivos públicos del repositorio indicados al final de este documento. Es un inventario estático del repositorio, no una ejecución local de sus pruebas; por tanto, no certifica el estado actual de CI ni la ejecución real de cada comando.

### 2.1 Hallazgos relevantes

| Área | Estado observado | Consecuencia para el plan |
|---|---|---|
| Lenguaje principal | GitHub clasifica el repositorio como `Shell`. | La migración debe tratar los scripts como código principal que se reemplazará, no como utilidades periféricas. |
| Inventario | El árbol inspeccionado contiene 1.167 archivos versionados, predominan Markdown y artefactos declarativos; se observan 12 archivos `.py`, 10 `.sh` y un `.rs` por extensión. Hay, además, múltiples comandos sin extensión bajo `scripts/`. | Se requiere un inventario por comportamiento y punto de entrada; contar extensiones no basta. |
| Comandos | `scripts/` contiene numerosos comandos `kaizen-*`, bibliotecas auxiliares y herramientas de instalación, runtime, vault, observabilidad, inbox, notificaciones y organización. | Se migrarán por bounded context y contrato, no mediante traducción masiva de archivos. |
| Python | Se observan implementaciones Python para doctor, vault, inbox, exporter, insights y utilidades de generación/organización. | Cada herramienta debe tener una ficha de compatibilidad y pruebas de equivalencia. |
| PowerShell | Existen `install.ps1` y `scripts/kaizen-platform.ps1`. | La instalación Windows debe contar con un ejecutable Rust nativo y un flujo de distribución probado; no se puede dejar la lógica principal en PowerShell. |
| Runtime Rust | Existe `runtime-rust-eventos/`, con `Cargo.toml`, lockfile, README y `src/main.rs`. | Es un prototipo independiente, no el workspace oficial ni el runtime final. Debe integrarse solo después de revisar sus contratos. |
| Runtime de eventos | El README de `runtime-rust-eventos` declara `NO apto para producción`; el modo permitido es `shadow` u `off`, sin ejecución de OpenCode. | Se conserva el modo shadow hasta pasar los gates de seguridad, QA y arquitectura. No habilitar `active` por conveniencia. |
| Pruebas | `tests/run.sh` es el selftest principal visible y prueba reglas, sintaxis, sala, ACK, veto, leases y redacción. | El primer contrato de regresión debe cubrir exactamente estos comportamientos antes de retirar el runner Bash. |
| CI | `.github/workflows/kaizen-gates.yml` ejecuta `bash tests/run.sh`, `scripts/kaizen-swarm check`, validación de descriptores, políticas y ratchet. | Se incorporan gates Cargo sin eliminar de golpe los gates heredados. |
| Bóveda | `scripts/kaizen-vault` es Python; usa AES-256-GCM, Argon2id y una auditoría con hash-chain/HMAC. El README declara estado PILOT y pendiente de validación Windows G5 y firma humana antes de secretos reales. | La migración criptográfica es una tarea de alto riesgo, separada y bloqueada por pruebas de compatibilidad y aprobación humana. |
| Agentes Rust | Ya existe `.kaizen/org/prompts/rust-systems-specialist.md`. Su propósito está orientado a Rust de sistemas, WASM/WASI, `no_std`, FFI y bajo nivel; no constituye por sí solo un equipo de migración integral. | Se reutiliza como especialista de Rust, y se amplía la capacidad con agentes específicos de migración. |
| Gobernanza | `AGENTS.md`, `.kaizen/RULES.md`, `.kaizen/security/SECURITY-RULES.md`, `.kaizen/swarm/ROLES.md` y `PROTOCOL.md` definen controles que deben mantenerse. | La migración no puede reducir la autoridad de `architect`, `security`, `qa` ni la aprobación humana. |

### 2.2 Divergencia de permisos GitHub que debe resolverse

Se detecta una inconsistencia entre documentos del propio repositorio:

- `AGENTS.md` y `.kaizen/swarm/ROLES.md` permiten a los agentes trabajar en ramas `kaizen/*` y abrir PR bajo sus controles.
- `governance.json`, en `shared_obligations`, contiene la obligación «No hacer git push ni abrir PR: lo hace el orquestador».
- `.github/workflows/kaizen-gates.yml` declara `permissions: contents: write` y tiene un job de métricas que configura identidad de bot, crea un commit y ejecuta `git push` después de un push a `main`.

**Acción obligatoria:** el agente `architect`, el agente de seguridad y el responsable humano deben resolver esta divergencia mediante ADR antes de habilitar herramientas GitHub con permisos de escritura para los agentes de migración. Hasta entonces, el acceso GitHub de esos agentes será de solo lectura y los cambios se prepararán como propuestas locales/PR drafts según el protocolo aprobado.

### 2.3 Limitaciones que no deben ocultarse

- El prototipo Rust existente usa `unsafe` alrededor de `libc::flock`; esa frontera debe aislarse, documentarse y revisarse o sustituirse por una abstracción segura aprobada.
- Los resultados de benchmark publicados en el README del prototipo miden la decisión interna del modo shadow; no prueban latencia end-to-end de una ejecución real de agentes.
- El inventario estático no demuestra que todas las rutas de ejecución estén cubiertas. Se debe hacer búsqueda de referencias, llamadas entre scripts y análisis de procesos antes de estimar el esfuerzo.
- La prueba de un comportamiento con casos registrados no demuestra equivalencia para todos los estados y entradas posibles. Se necesitan también casos held-out, fuzz/property tests, invariantes y pruebas de integración.

---

## 3. Arquitectura objetivo

### 3.1 Principio de diseño

Adoptar un **Cargo workspace modular**, con un único punto de entrada operacional (`kaizen`) y crates separados por límites de dominio reales. No crear un crate por script ni introducir microservicios solo para cumplir el objetivo de lenguaje.

La estructura siguiente es una propuesta inicial. El `architect` debe ajustarla tras el inventario de dependencias y registrar las decisiones en ADR.

```text
kaizen-swarm/
├── Cargo.toml                  # workspace raíz
├── Cargo.lock
├── rust-toolchain.toml         # toolchain fijado y reproducible
├── crates/
│   ├── kaizen-core/            # IDs, tipos de dominio, errores, tiempo, contratos comunes
│   ├── kaizen-config/          # carga/validación de config, rutas, perfiles y schemas
│   ├── kaizen-cli/             # binario kaizen y subcomandos compatibles
│   ├── kaizen-governance/      # políticas, permisos, RACI, decisiones y gates
│   ├── kaizen-swarm/           # issues, ownership, leases, mailbox, handoffs, ACK y finalize
│   ├── kaizen-agents/          # catálogo, registro, instalación y sincronización de agentes
│   ├── kaizen-knowledge/       # fuentes, digest, evidencia y aprendizaje
│   ├── kaizen-security/       # redacción, auditoría, vault y controles de seguridad
│   ├── kaizen-integrations/    # OpenCode, GitHub, MCP, webhooks, n8n y BSP oficial
│   ├── kaizen-runtime/         # scheduler, eventos, workers y ejecución gobernada
│   ├── kaizen-observability/   # métricas, exporter, eventos y health checks
│   ├── kaizen-platform/        # instalación, actualización, rutas y adaptadores por SO
│   └── kaizen-testkit/         # fixtures, capturas, replay, pruebas contractuales
├── tests/                      # pruebas de integración y fixtures saneados
├── docs/                       # ADR, arquitectura, runbooks y contratos
├── .kaizen/                    # gobernanza y datos declarativos
└── .opencode/                  # definiciones de agentes/configuración generadas
```

Los límites finales pueden combinar crates si se demuestra que el acoplamiento es alto o dividirse si un dominio requiere independencia. La estructura no debe aprobarse sin revisar dependencias cíclicas, ownership, APIs y costos de compilación.

### 3.2 Reglas de arquitectura

1. **Core sin dependencias de infraestructura:** tipos y reglas de dominio no deben depender de OpenCode, GitHub, HTTP ni del sistema operativo.
2. **Adaptadores en los bordes:** procesos externos y protocolos se encapsulan detrás de interfaces tipadas; nunca se dispersan invocaciones de procesos por el dominio.
3. **Composición desde el CLI/runtime:** el binario de aplicación compone los crates; no se crean servicios separados salvo ADR que demuestre necesidad.
4. **Datos existentes compatibles:** Markdown, JSON, JSONL y configuración de `.kaizen/` no se convierten masivamente. Se mantienen los formatos salvo necesidad justificada.
5. **Errores explícitos:** resultados tipados, errores con contexto y códigos de salida estables. Prohibido ocultar fallos o convertirlos en éxito.
6. **Idempotencia:** acciones sobre issues, leases, inbox, notificaciones y archivos deben declarar sus garantías de repetición.
7. **Ejecución segura de procesos:** argumentos separados (`argv`), `env_clear()` por defecto, `current_dir` explícito, allowlist de ejecutables y rutas; no construir comandos concatenando texto externo.
8. **Persistencia reversible:** escrituras atómicas, versiones de schema, backups y recuperación; nunca truncar estado sin una migración verificada.
9. **Concurrencia controlada:** locks, leases, timeouts, cancelación, límites de profundidad y de concurrencia con pruebas deterministas.
10. **Observabilidad útil y no invasiva:** conservar métricas locales y trazas saneadas; no registrar secretos ni datos personales.

### 3.3 Interfaz operacional de compatibilidad

El CLI Rust debe mantener los comandos actuales como subcomandos o aliases compatibles mientras se completa la transición. La matriz de compatibilidad debe cubrir:

- nombre y sintaxis del comando;
- parámetros obligatorios/opcionales y valores por defecto;
- variables de configuración admitidas y prioridad de precedencia;
- directorio de trabajo y rutas leídas/escritas;
- stdout, stderr y formato de salida;
- código de salida y condiciones de error;
- side effects y orden de operaciones;
- permisos requeridos y comportamiento en `dry-run`;
- comportamiento Windows/Linux/macOS según soporte declarado.

La decisión de eliminar un alias o cambiar una sintaxis requiere ADR y periodo de compatibilidad documentado. El objetivo es un ejecutable Rust unificado, no mantener indefinidamente decenas de wrappers por nombre.

---

## 4. Integración de Rust Anything

### 4.1 Función dentro de Kaizen-Swarm

[Rust Anything](https://github.com/erkamyaman/rust-anything) debe ser la herramienta de soporte para el proceso diferencial de migración, no el arquitecto autónomo ni la fuente única de verdad.

Según su documentación pública, el flujo registra el comportamiento del programa original, lo reproduce contra la implementación Rust y ejecuta un gate; el agente de programación es quien escribe el código Rust. Incluye análisis, perfilado, bridges, record/replay, diff, fuzzing, benchmarks, gates y un flujo para aplicaciones CLI/servidores completos.

**Regla:** Rust Anything aporta evidencia de comportamiento para las entradas registradas; Kaizen-Swarm mantiene la decisión, la gobernanza, la revisión de código, la seguridad, los criterios de negocio y la aprobación de integración.

### 4.2 Uso previsto por etapas

| Etapa | Uso de Rust Anything | Evidencia que debe producir el equipo |
|---|---|---|
| Descubrimiento | `analyze`, y `profile` cuando exista workload representativo soportado. | Mapa de unidades, dependencias, riesgos y hotspots; no se da por válido un perfil sin carga representativa. |
| Captura | `record`, `app record` y captura de efectos cuando corresponda. | Casos de referencia saneados para retornos, errores, stdout/stderr, exit code, archivos, HTTP y side effects. |
| Port | `bridge` o `app front-door`/`wire` según corresponda. | Unidad Rust pequeña, API explícita y posibilidad de rollback. |
| Comparación | `diff`, `app replay`, `fuzz` y `drift` según el tipo de proyecto. | Resultado de paridad, diferencias conocidas justificadas y casos nuevos. |
| Gate | `gate`, `obligations --check`, `selftest`. | Informe verificable; 100 % de casos requeridos aprobados y obligaciones sin cerrar. |
| Rendimiento | `bench` con hardware, versión, dataset y carga documentados. | Comparación apples-to-apples de latencia, throughput, CPU y memoria, incluyendo costo de bridge si existe. |
| Cierre | `report`, `map`, `log` y `app lift` cuando aplique. | Informe final, mapa de unidades, registro de decisiones y evidencia de que no queda fallback injustificado. |

No se debe ejecutar `go` indiscriminadamente contra todo el repositorio. La documentación actual indica que `go` requiere `profile` y automatiza solo determinados lenguajes/workloads; en otros casos el flujo es manual. La detección de lenguajes y la cobertura declarada deben revisarse por unidad antes de elegir el comando.

### 4.3 Cobertura de lenguajes y limitación relevante

En la tabla de lenguajes publicada por Rust Anything:

- **Verificados en proyectos reales:** TypeScript/JavaScript, Python, Go, Ruby, Java, C, C# y PHP.
- **Probados mediante fixtures, con limitaciones indicadas por el proyecto:** Kotlin, PowerShell y Swift.
- **Bash/Shell no aparece como lenguaje soportado en esa tabla.** Por eso la migración de los numerosos scripts Shell de Kaizen-Swarm no debe atribuirse a `rust-anything go` como si existiera soporte directo para todas sus construcciones.

Para Shell/Bash se utilizará un contrato CLI de aplicación, pruebas de integración y fixtures propios; `app record` puede evaluarse para capturar el comportamiento observable del comando completo, pero el equipo debe demostrar que captura los side effects relevantes. Si no basta, se implementa un harness de compatibilidad en Rust y se compara el comportamiento con el script original en un entorno aislado.

### 4.4 Instalación e integración en los agentes

La integración se ejecutará como una tarea independiente, con aprobación humana previa por tratarse de una herramienta de terceros (S-15):

1. `researcher` y `verificador-evidencias` consultan la documentación y releases oficiales, registran `source_ids`, versión, licencia, hash del artefacto y requisitos.
2. `security` verifica origen, integridad, permisos y alcance de la herramienta; `architect` valida el diseño de integración.
3. El humano aprueba la instalación y el alcance de escritura de `rust-anything setup` en la configuración real de OpenCode.
4. Preferir distribución binaria/Cargo oficial y **fijar una versión concreta**; no ejecutar `latest` ni instalar dependencias sin pasar S-9.
5. Ejecutar `rust-anything doctor`, `rust-anything selftest` y revisar la configuración generada por `setup` antes de darla por válida.
6. Configurar el servidor/skill MCP de Rust Anything para OpenCode y para los clientes adicionales que Kaizen-Swarm soporte; verificar cada cliente por separado.
7. Incorporar una skill canónica de Kaizen-Swarm que explique el workflow aprobado, el manejo de casos, el uso seguro y los gates locales.
8. Los agentes consumen las herramientas MCP/CLI con los permisos del cliente; no se copian credenciales a prompts, `.env`, grabaciones ni resultados.

En la consulta pública realizada el 11 de diciembre de 2026, la página de releases mostraba v5.1.1 con fecha de publicación 2 de diciembre de 2026. Este dato es una referencia de investigación, **no una orden de fijar esa versión**: el equipo debe volver a comprobar releases y artefactos al ejecutar la instalación y registrar la versión seleccionada en `SOURCES.md` y en el ADR correspondiente.

### 4.5 Restricciones de uso

- Ejecutar captura sobre un clon de trabajo, con datasets sintéticos o saneados y base de datos de pruebas.
- Nunca usar secretos reales, `.env`, datos personales, llaves privadas ni servicios productivos para grabar casos.
- No aceptar un `gate` verde como sustituto de `scripts/kaizen check`, tests de dominio, análisis de seguridad, evaluación de riesgo o aprobación humana.
- No usar recordings manipulados ni aceptar una excepción de comportamiento sin documentarla como diferencia intencional, con razón, aprobador y test asociado.
- Revisar el alcance real del sandbox de Rust Anything en cada sistema operativo. Su README advierte limitaciones del sandbox Linux en el estado documentado; no confiar en aislamiento que no se haya verificado localmente.

---

## 5. Equipo de agentes especializado en migraciones Rust

Kaizen-Swarm ya dispone de `rust-systems-specialist` y de los roles generales `architect`, `security`, `qa`, `systems`, `lowlevel`, `data-expert`, `infra`, `dx`, `dev5-glue`, `facilitador-equipo` y `verificador-evidencias`. La propuesta es **añadir especialistas de migración reutilizables**, sin duplicar la autoridad de los roles canónicos ni alterar el roster global de 17 roles sin ADR.

### 5.1 Nuevos perfiles propuestos

Los siguientes IDs son nombres propuestos; deben pasar por el flujo canónico de `kaizen-org`, evaluación y gobernanza antes de activarse.

| ID propuesto | Propósito | Responsabilidades y artefactos obligatorios |
|---|---|---|
| `rust-migration-architect` | Dirigir técnicamente la migración. | Define estrategia incremental, bounded contexts, ADR, compatibilidad, arquitectura objetivo, orden de port y criterios de salida. Produce `architecture.md`, mapa de componentes y contratos de interfaces. Consulta a `architect` y no reemplaza su veto. |
| `rust-source-analyst` | Entender el sistema original. | Detecta lenguajes, frameworks, entrypoints, dependencias, procesos, datos, concurrencia, side effects, APIs y riesgos. Produce inventario de unidades y matriz origen→destino. No modifica el código durante discovery. |
| `rust-contract-engineer` | Capturar y formalizar comportamiento. | Diseña fixtures, casos golden, pruebas de contrato, captura/replay, invariantes, inputs held-out y diferencias intencionales. Produce contrato de comportamiento por unidad y coverage map. |
| `rust-porting-engineer` | Implementar las unidades en Rust. | Escribe Rust idiomático, APIs tipadas, errores, manejo de ownership/lifetimes, concurrencia y persistencia. Migra unidad por unidad y deja tests; no cambia contratos sin aprobación. |
| `rust-interop-engineer` | Resolver fronteras con sistemas existentes. | Diseña FFI, IPC, CLI, HTTP, gRPC, WASM o adaptadores cuando corresponda. Documenta ABI, protocolos, versionado, límites de proceso y rollback. |
| `rust-migration-security` | Revisar seguridad específica de migraciones Rust. | Threat model, `unsafe`, memory safety, dependencias, supply chain, ejecución de procesos, permisos, serialización, secretos y compatibilidad criptográfica. Produce dictamen con evidencia; trabaja con `security`, que conserva el veto. |
| `rust-performance-engineer` | Medir resultados de la migración. | Define workload, perfilado, benchmarks reproducibles, latencia, throughput, CPU, RSS, consumo por operación y regresiones. No atribuye mejoras sin medir en condiciones comparables. |
| `rust-migration-qa` | Verificar equivalencia y readiness. | Ejecuta pruebas unitarias, integración, contract/differential, fuzz, casos extremos, plataformas soportadas, aceptación y rollback. Produce matriz de gates; `qa` conserva el veto de calidad. |

### 5.2 Especialistas existentes que deben participar

| Rol existente | Participación en migración |
|---|---|
| `gerente` / `facilitador-equipo` | Prioridad, recursos, coordinación, hitos y reporte al responsable humano. |
| `architect` | Aprueba límites, contratos y ADR; mantiene el veto arquitectónico. |
| `rust-systems-specialist` | Referente de implementación Rust, sistemas, WASM/WASI, FFI, memoria y bajo nivel. |
| `systems` / `lowlevel` | Concurrencia, procesos, filesystem, syscalls, memoria y latencia. |
| `dev1-core` / `dev2-api` / `dev4-data` / `dev5-glue` | Dominio, servicios, persistencia, contratos e integración. |
| `data-expert` | Esquemas, JSON/JSONL, migraciones de estado y consistencia de datos. |
| `security` | Revisión y veto vinculante de seguridad. |
| `qa` / `verificador-evidencias` | Pruebas, evidencia, trazabilidad y gate de aceptación. |
| `platform-engineer` / `infra` | CI, release, Docker, despliegue, instalación y soporte multiplataforma. |
| `dx` | CLI, documentación, ergonomía, integración de agentes y adopción. |
| `knowledge-curator` / `researcher` | Fuentes técnicas, decisiones, conocimiento reusable y `source_ids`. |

### 5.3 Contrato de los agentes de migración

Cada agente nuevo debe declarar, siguiendo el esquema ya existente:

- `id`, `name`, `department`, `version`, `status` y `squad_role`;
- `purpose`, responsabilidades, entradas y salidas;
- triggers, tools mínimos y límites de autonomía;
- conocimientos verificados y `source_ids`;
- obligaciones compartidas K-1…K-15, L-1…L-17 y S-1…S-16 que apliquen;
- quién consulta, quién revisa, quién puede bloquear y a quién escala;
- KPI comprobables y evidencia obligatoria;
- reglas de colaboración, ACK, outbox y aprendizaje;
- límites de escritura por `contracts/ownership.json`.

Los agentes nuevos **no reciben autoridad para fusionar a `main`, modificar gobernanza protegida, instalar herramientas externas, aprobar secrets, realizar despliegues productivos ni reducir gates**. Estas capacidades siguen sujetas al modelo actual y a una aprobación humana cuando corresponda.

### 5.4 Artefactos de integración de agentes

La implementación debe usar los mecanismos canónicos del repositorio y evitar desincronización manual. Como mínimo se deben revisar y actualizar, cuando corresponda:

- `.kaizen/org/prompts/<id>.md` — definición fuente del agente.
- `.kaizen/org/registry.json` — registro.
- `.kaizen/org/catalog.json` — catálogo regenerado desde las definiciones.
- `.kaizen/gov/governance.json` — RACI, obligaciones, participación y autoridad.
- `.opencode/agents/<id>.md` — definición instalada/generada para OpenCode.
- `.kaizen/org/skills/rust-migration/` — skill canónica de workflow y procedimientos.
- `.kaizen/org/knowledge/` y `SOURCES.md` — fuentes técnicas y límites de Rust Anything.
- `.kaizen/evals/` y baseline — evaluación de calidad de los nuevos agentes.

No modificar los archivos generados a mano cuando exista un generador oficial. Utilizar `kaizen-org copy/save`, generación oficial, selftests y `scripts/kaizen-eval check`; comprobar que el catálogo y las definiciones instaladas quedan sincronizados.

---

## 6. Flujo universal de migración de cualquier proyecto a Rust

Este flujo se convertirá en la skill operativa de los agentes y aplicará tanto a un proyecto completo como a un módulo, componente, daemon, CLI, librería o servicio aislado.

### Fase A — Intake y delimitación

**Responsable:** `rust-migration-architect` con `product`/`work-intake`.

1. Identificar propietario del proyecto y autorización para analizar/modificar el repositorio.
2. Confirmar si el alcance es módulo, servicio, componente, CLI o aplicación completa.
3. Identificar lenguaje(s), runtime, SO, arquitectura CPU, framework, build system, dependencias, bases de datos, APIs, tráfico y restricciones de despliegue.
4. Definir qué significa éxito: equivalencia exacta, compatibilidad de API, mejora de rendimiento, menor consumo, seguridad, despliegue o mantenibilidad.
5. Identificar restricciones legales/licencias, datos sensibles, cumplimiento, disponibilidad, RTO/RPO y ventana de cambio.
6. Crear el proyecto/issue, plan, ownership, contratos, riesgos y criterios de salida.

**Salida:** `charter.md`, alcance, KPI, plan inicial, riesgos y responsable humano.

### Fase B — Discovery técnico de solo lectura

**Responsable:** `rust-source-analyst`.

1. Mapear árbol, módulos, paquetes, entrypoints, comandos, servicios y dependencias transitivas.
2. Construir el call graph y las fronteras de módulos críticas cuando el lenguaje/herramientas lo permitan.
3. Detectar estado persistente, archivos, esquema de base de datos, variables de configuración, colas, procesos externos y side effects.
4. Detectar concurrencia, timers, reintentos, locks, orden de eventos y cancelación.
5. Identificar semánticas propias del lenguaje: coerciones, excepciones, overflow, mutabilidad, nullability, timezone, encoding, regex, orden de mapas, arrays, errores y output implícito.
6. Revisar tests existentes, calidad de cobertura y áreas no testeadas.
7. Ejecutar `rust-anything analyze` si el lenguaje es adecuado y registrar limitaciones.
8. Clasificar unidades por criticidad, acoplamiento, beneficio, dificultad y riesgo de rollback.

**Salida:** inventario de unidades con dependencias, contratos, riesgos, soporte de Rust Anything y ruta recomendada de migración.

### Fase C — Decisión de viabilidad y priorización

**Responsable:** `rust-migration-architect`, `product`, `systems` y `finops` cuando aplique.

No todo componente gana al ser migrado a Rust. Antes de programar, documentar:

- beneficio funcional o técnico esperado;
- hot paths medidos y costo actual;
- complejidad de reescritura y costo de interoperabilidad;
- compatibilidad con la plataforma destino;
- capacidades de ecosistema necesarias;
- riesgo de migración y facilidad de rollback;
- costo de mantener temporalmente dos implementaciones.

Priorizar unidades con un razonamiento explícito de beneficio/riesgo; no se permite inventar porcentajes de mejora. Una unidad puede permanecer en su lenguaje de origen si Rust no resuelve un problema real o si la frontera externa debe seguir siendo propietaria de otro runtime.

**Salida:** lista priorizada P0/P1/P2 con decisión `port`, `keep`, `replace-by-service`, `defer` o `reject`, cada una justificada.

### Fase D — Especificación del comportamiento actual

**Responsables:** `rust-contract-engineer` y `rust-migration-qa`.

Registrar el comportamiento antes de tocar la implementación:

- entradas válidas e inválidas;
- outputs y estructuras serializadas;
- errores, excepciones, mensajes y exit codes;
- stdout/stderr;
- archivos creados, actualizados, borrados y permisos;
- cambios de base de datos y orden de transacciones;
- requests/responses HTTP y headers relevantes;
- mensajes y eventos publicados;
- procesos externos invocados y argumentos;
- retry, timeout, rate limits, idempotencia y concurrencia;
- efectos en instalación, actualización y rollback.

Usar pruebas existentes, fixtures, `record`/`app record`, snapshots, tests contractuales y doubles locales. Asegurar que los casos cubran los errores y las condiciones de borde, no solo el happy path.

**Salida:** `behavior-contract.md`, corpus de casos saneados, casos held-out y lista de diferencias aceptables aprobadas.

### Fase E — Arquitectura Rust y contrato de integración

**Responsable:** `rust-migration-architect` con `architect`.

1. Definir API Rust, ownership, tipos, errores, límites de módulos y compatibilidad.
2. Elegir entre reemplazo interno, front-door, IPC, HTTP/gRPC, FFI, WASM o ejecución como proceso, según el caso.
3. Definir protocolo de datos, versionado y transición del estado persistente.
4. Definir shadow mode, feature flag, canary, kill switch y rollback.
5. Aprobar dependencias y fijar versiones/licencias/origen con revisión humana (S-9).
6. Emitir ADR antes de cambios estructurales o incompatibles.

**Salida:** ADR, `interfaces.md`, diagramas, contrato de datos y plan de rollout.

### Fase F — Port incremental

**Responsable:** `rust-porting-engineer`, `rust-interop-engineer` y especialistas del dominio.

- Portar una unidad coherente por branch/PR.
- Mantener el API o la interfaz de proceso original hasta que el reemplazo pase los gates.
- Usar tipos de dominio y errores explícitos, sin simular el lenguaje anterior de forma accidental.
- Evitar `unsafe`; cuando sea imprescindible, aislarlo en módulo mínimo con comentario `SAFETY`, justificación, revisión y pruebas específicas.
- No introducir dependencias de crates sin verificar nombre, repositorio, mantenimiento, licencia y versión.
- No migrar simultáneamente comportamiento y formato de datos salvo ADR y compatibilidad probada.
- Conservar la implementación anterior como fallback durante el periodo aprobado.

**Salida:** crate/feature Rust funcional, tests y evidencia de compatibilidad.

### Fase G — Validación diferencial, seguridad y rendimiento

**Responsables:** `rust-migration-qa`, `rust-migration-security`, `rust-performance-engineer`, más `qa` y `security`.

Gates mínimos:

1. `rust-anything diff`/`gate` o harness alternativo probado para lenguajes no cubiertos.
2. Casos held-out, fuzz/property tests y pruebas de invariantes.
3. Tests unitarios, integración, end-to-end y contractuales.
4. `cargo fmt --check`.
5. `cargo clippy --workspace --all-targets -- -D warnings`.
6. `cargo test --workspace`.
7. Auditoría de dependencias y licencias; el mecanismo exacto (`cargo audit`, `cargo deny` u otro aprobado) se fija en ADR.
8. Escaneo de secretos y validación de S-1…S-16.
9. Inspección de `unsafe`, FFI, límites de proceso y entradas no confiables.
10. Benchmark comparable de latencia, throughput, CPU, memoria y consumo; incluir costos de bridge y procesos hijos.
11. Pruebas en los SO que el proyecto declare soportados.
12. Prueba real de rollback y recuperación de datos.

**Salida:** matriz de gates con comandos ejecutados, resultados reales, artefactos y dictámenes.

### Fase H — Shadow, canary y activación

**Responsable:** `platform-engineer` y runtime team; aprobación humana para producción.

1. Ejecutar Rust en modo shadow, sin producir efectos secundarios, y comparar resultados con la versión anterior.
2. Resolver toda diferencia no explicada.
3. Habilitar una fracción controlada de tráfico o usuarios si el tipo de sistema lo permite.
4. Observar errores, latencia, memoria, eventos perdidos, duplicados, side effects y consistencia.
5. Mantener kill switch y ruta de rollback disponible.
6. Aumentar el tráfico solo con gates aprobados y decisión humana.

**Salida:** evidencia de shadow/canary, autorización y runbook de rollback.

### Fase I — Lift y retiro del legado

El código anterior solo se elimina cuando:

- todos los comandos, exports, flags, rutas, variables y comportamientos requeridos tienen cobertura;
- las pruebas diferenciales y de integración están verdes;
- no quedan fallbacks inexplicados ni obligaciones pendientes;
- el equipo ha firmado las diferencias intencionales;
- estado persistente y formatos son compatibles o están migrados con prueba de recuperación;
- el rollout y rollback se han probado;
- seguridad, QA y arquitectura han aprobado;
- documentación, runbooks y changelog están actualizados;
- el humano responsable autoriza la eliminación y la integración final.

**Salida:** informe de lift, mapa de unidades, eliminación del legado, changelog y retrospectiva.

---

## 7. Secuencia de migración interna de Kaizen-Swarm

La secuencia debe cambiar solo si el inventario demuestra un bloqueo o una dependencia técnica que lo justifique. Los agentes deben evitar migrar todo en paralelo: una base de contratos y un CLI común reducen conflictos.

### Tramo 0 — Preparación, decisiones y baseline

- Abrir un proyecto de equipo dedicado: `kaizen-rust-native-migration`.
- Crear charter, roster del proyecto, plan, ownership, leases y tablero de trabajo.
- Resolver la divergencia de permisos GitHub y registrar ADR.
- Inventariar absolutamente todos los entrypoints, funciones ejecutables, servicios, hooks, scripts sin extensión, procesos externos y workflows.
- Ejecutar la suite existente en un clon local/CI y guardar resultados reales como baseline.
- Crear la matriz de comportamiento para comandos críticos y fixtures saneados.
- Definir plataformas oficiales: Linux, Windows y macOS solo si el alcance de soporte lo confirma.

**Gate del tramo:** inventario revisado, decisiones estructurales aprobadas, baseline reproducible y riesgos críticos identificados.

### Tramo 1 — Agentes Rust y Rust Anything

- Aprobar y fijar versión de Rust Anything.
- Integrar CLI/MCP/skill en OpenCode y verificar acceso desde agentes.
- Crear los ocho perfiles propuestos usando el flujo de `kaizen-org`.
- Actualizar registry, governance, catálogo, generación de `.opencode/agents` y evaluación.
- Preparar templates reusables para `charter`, inventario, contrato de comportamiento, matriz de migración, ADR, gate y rollback.
- Crear una prueba de funcionamiento donde un agente analiza un pequeño componente de prueba y reporta evidencia, sin modificar `main`.

**Gate del tramo:** agentes instalados y evaluados, herramientas disponibles bajo permisos correctos, fuente oficial registrada y selftests verdes.

### Tramo 2 — Workspace Rust y CI dual

- Crear `Cargo.toml` raíz como workspace; fijar toolchain y MSRV.
- Integrar el prototipo `runtime-rust-eventos` al workspace o reemplazarlo tras evaluación; evitar dos runtimes sin propietario.
- Crear crate de core y crate CLI; acordar convención de errores, logs, configuración, paths, IDs y schemas.
- Añadir CI Rust: fmt, clippy, test, seguridad de dependencias y build multiplataforma.
- Mantener temporalmente los gates shell existentes para demostrar que la nueva base no degrada el comportamiento.
- Convertir `tests/run.sh` a tests de integración Rust, preservando sus assertions y casos de seguridad.

**Gate del tramo:** workspace compila en los SO de soporte y CI ejecuta en paralelo gates nuevos y heredados.

### Tramo 3 — Primer piloto de bajo riesgo

Comenzar con un subcomando de solo lectura, preferiblemente `kaizen-doctor check` o un validador equivalente, seleccionado tras el inventario. No comenzar con vault, despliegue ni runtime activo.

- Registrar todos sus inputs, configuración y outputs.
- Implementar la versión Rust.
- Comparar outputs, diagnósticos, exit codes y rutas en Linux y Windows.
- Ejecutar pruebas unitarias, contract, `clippy` y diff/gate.
- Cambiar el invocador de forma reversible y mantener la versión anterior disponible temporalmente.

**Gate del tramo:** paridad aprobada en todos los casos obligatorios y sin regresiones de seguridad/usabilidad.

### Tramo 4 — CLI, gobernanza y control del swarm

Migrar por grupos pequeños:

1. Comandos de diagnóstico, check, metadatos, evaluación y reportes.
2. Validación de gobernanza, permisos, RACI, decisiones y evidence checks.
3. Salas de issues, contratos, ownership, leases, buzones, secuencias, handoffs, ACK, veto y finalize.
4. Organización de agentes, registro, sincronización y generación de OpenCode.
5. Equipo proactivo, comunicación, decisiones, aprendizaje, feedback y conocimiento.

La semántica de `BLOCK`, el arbitraje tras dos turnos, los estados de leases, el ACK obligatorio y el aislamiento por worktree no pueden alterarse accidentalmente.

**Gate del tramo:** tests contractuales de todo el protocolo de swarm verdes; un BLOCK, ACK pendiente o ownership violado sigue bloqueando finalize.

### Tramo 5 — Seguridad y bóveda

La migración de `kaizen-vault` se realiza como proyecto de seguridad independiente, no como un subtask ordinario de porting.

- Congelar y documentar el formato actual de almacenamiento, metadata, parámetros de Argon2id, AES-256-GCM, AAD, versionado, grants, TTL, audit chain, HMAC y anti-rollback.
- Generar fixtures criptográficos con datos totalmente sintéticos.
- Probar lectura de datos creados por la versión anterior y escritura legible por la anterior durante la transición, cuando la arquitectura y los formatos lo permitan.
- Mantener algoritmos y parámetros existentes hasta aprobar cualquier cambio mediante ADR.
- Aislar manejo de memoria sensible, buffers y borrado best-effort; no imprimir valores ni registrar contenido secreto.
- Probar FD 3, `env_clear`, allowlist de comandos, RLIMIT, TTY humana, permisos de filesystem y Windows/Linux.
- Revisar crates criptográficos, mantenimiento, licencias, vulnerabilidades y perfil de seguridad.
- Ejecutar revisión independiente por `security`, `rust-migration-security` y QA especializado.
- Mantener estado PILOT hasta completar G5 Windows y aprobación humana exigida por el README/ADR vigente.

**Gate del tramo:** no se utiliza con secretos reales hasta aprobación humana expresa y evidencia completa de compatibilidad e integridad.

### Tramo 6 — Runtime y servicios de integración

Migrar scheduler/event loop, runtime de equipos, inbox, webhook, notify, WhatsApp bridge y adaptadores MCP/GitHub.

- Separar lógica propia del cliente OpenCode y de las APIs externas.
- Mantener `shadow`/`off` por defecto durante el desarrollo.
- Conservar procesos, señales, cancelación, timeouts, límites de concurrencia, deduplicación y graceful shutdown.
- Asegurar idempotencia y reintentos para notificaciones y eventos.
- Mantener WhatsApp oficial vía BSP, ventanas, plantillas y opt-in según las reglas existentes; no incorporar clientes no oficiales.
- Configurar GitHub con scopes mínimos y sin leer secretos del entorno.
- Cualquier modo que ejecute agentes o side effects reales requiere aprobación específica, runbook y kill switch.

**Gate del tramo:** shadow parity, idempotencia y recuperación demostradas; seguridad y QA sin BLOCK.

### Tramo 7 — Observabilidad, plataforma, instalación y releases

- Migrar exporter y servicios de métricas a Rust preservando nombres, labels y semántica de las métricas.
- Migrar doctor/fix, installer, updater, release y plataforma Windows.
- Probar instalación limpia, actualización in-place, downgrade/rollback, permisos, paths y desinstalación en sistemas soportados.
- Mantener Grafana y Prometheus como servicios externos configurados de forma declarativa.
- Revisar Dockerfile/Compose para ejecutar el binario compilado, con imagen base fijada, usuario no-root y mínimos permisos.

**Gate del tramo:** instalación, actualización y reversión reproducibles en cada plataforma de soporte.

### Tramo 8 — Eliminación del legado y cierre

- Buscar referencias a cada script antiguo en workflows, docs, agents, hooks y procesos de release.
- Confirmar que no queda lógica propia en Bash, Python o PowerShell.
- Retirar wrappers y herramientas antiguas de forma controlada.
- Actualizar README, instalación, CHANGELOG, runbooks y versión.
- Ejecutar `scripts/kaizen check` en la última fase en que siga disponible, luego su equivalente Rust; registrar equivalencia del gate.
- Ejecutar Rust Anything `obligations --check`/`app lift` cuando aplique; para Shell y otras unidades no cubiertas, adjuntar el informe de auditoría propio.
- Realizar retrospectiva y actualizar las skills de migración con las lecciones aprobadas.

**Gate final:** cero lógica ejecutable heredada, gates verdes, sin excepciones sin dueño y aprobación humana de cierre.

---

## 8. Backlog inicial sugerido para GitHub

Los siguientes elementos son unidades de trabajo sugeridas. El orquestador debe convertirlos en issues reales, con prioridad, labels, acceptance criteria y responsable; no se presume que ya existan.

| ID de trabajo | Título | Responsable principal | Criterios de aceptación |
|---|---|---|---|
| `RUST-MIG-001` | Aprobar charter y definición 100 % Rust | `gerente`, `architect` | Alcance aprobado; formatos declarativos y dependencias externas explícitamente excluidos; dueño humano identificado. |
| `RUST-MIG-002` | Resolver permisos GitHub y reglas de escritura | `architect`, `security`, humano | ADR resuelve el conflicto `AGENTS.md`/`governance.json`; scopes y actor orquestador documentados; ningún agente tiene permisos admin. |
| `RUST-MIG-003` | Inventariar todo el código ejecutable | `rust-source-analyst` | Matriz de scripts/entrypoints, lenguaje, dependencias, procesos, efectos y propietarios; incluidas rutas sin extensión y workflows. |
| `RUST-MIG-004` | Crear baseline de comportamiento y calidad | `rust-contract-engineer`, `qa` | `tests/run.sh` y comandos críticos ejecutados; salidas y exit codes capturados; fixtures saneados; fallos y vacíos registrados. |
| `RUST-MIG-005` | Aprobar e integrar Rust Anything | `rust-migration-architect`, `security`, humano | Release fijado, licencia/origen verificados, doctor/selftest verdes, MCP/skill conectados a OpenCode, instrucciones y limitaciones documentadas. |
| `RUST-MIG-006` | Crear perfiles de agentes especializados | `kaizen-org`, `rust-migration-architect` | Ocho perfiles validados, registry y governance actualizados, agentes generados, evaluación de calidad aprobada. |
| `RUST-MIG-007` | Crear workspace Cargo y CI dual | `rust-systems-specialist`, `platform-engineer` | Workspace compilable, toolchain fijado, fmt/clippy/test en CI y gates heredados preservados. |
| `RUST-MIG-008` | Portar runner de pruebas a Rust | `rust-porting-engineer`, `rust-migration-qa` | Todas las assertions actuales de `tests/run.sh` tienen equivalentes Rust; CI deja de depender de la lógica Bash del runner. |
| `RUST-MIG-009` | Portar primer comando de solo lectura | `rust-porting-engineer`, `rust-contract-engineer` | Comando piloto elegido, paridad registrada, pruebas multiplataforma y rollback probado. |
| `RUST-MIG-010` | Portar CLI y gobernanza | `rust-porting-engineer`, `architect` | Subcomandos, políticas, códigos de salida, veto y decisiones preservados; contracts verdes. |
| `RUST-MIG-011` | Portar protocolo de swarm | `rust-porting-engineer`, `rust-migration-qa` | Ownership, leases, mailbox, seq, ACK, BLOCK, finalize y reaper cubiertos con integración. |
| `RUST-MIG-012` | Portar organización, conocimiento y aprendizaje | `rust-porting-engineer`, `data-expert` | Registros, generación de agentes, fuentes, digests, lecciones y baselines compatibles. |
| `RUST-MIG-013` | Migrar vault con compatibilidad criptográfica | `rust-migration-security`, `security`, humano | Fixtures cruzados, integridad, audit chain, HMAC, anti-rollback, FD 3, Windows G5 y firma humana; sin secretos reales en pruebas. |
| `RUST-MIG-014` | Portar runtime e integraciones | `rust-interop-engineer`, `systems` | OpenCode/GitHub/MCP/inbox/notify conservan contratos; shadow parity, idempotencia y kill switch. |
| `RUST-MIG-015` | Portar observabilidad y plataforma | `platform-engineer`, `rust-performance-engineer` | Métricas estables, instalador Rust, update/rollback y build por SO aprobados. |
| `RUST-MIG-016` | Ejecutar lift y retirar código antiguo | `architect`, `qa`, `security`, humano | Inventario sin ejecutables heredados, todos los gates verdes, docs actualizadas y aprobación humana. |
| `RUST-MIG-017` | Publicar la capacidad universal de migración Rust | `rust-migration-architect`, `knowledge-curator` | Skill, plantillas, evaluación, guías por lenguaje, límites de soporte y un caso piloto externo completado. |

### 8.1 Dependencias recomendadas

- `001` debe aprobarse antes de fijar alcance y decisiones estructurales.
- `002`, `003` y `004` son prerequisitos para habilitar escritura y comenzar el port.
- `005` y `006` deben completarse antes de asignar tareas a la nueva escuadra.
- `007` habilita las implementaciones; `008` valida la estrategia de compatibilidad.
- `009` es el piloto para aprobar el patrón de migración.
- `010` y `011` dependen de contratos y workspace.
- `013` puede planificarse en paralelo, pero su activación queda bloqueada por gates de seguridad.
- `014` requiere `002`, `004`, `007` y permisos GitHub resueltos.
- `016` depende de todos los componentes y de las pruebas por plataforma.
- `017` puede redactarse durante el trabajo, pero se declara lista únicamente después de demostrarla en al menos una migración real controlada.

---

## 9. Integración GitHub de los agentes

### 9.1 Modelo de permisos

Hasta resolver la divergencia de gobernanza, se mantiene GitHub en modo **READ-ONLY**. Después de la aprobación del ADR, aplicar:

| Nivel | Permitido | No permitido |
|---|---|---|
| `READ` | Leer repositorio, contenido, commits, issues, PR, checks y releases necesarios para el análisis. | Mutar ramas, issues, labels, archivos o configuración. |
| `WRITE-BRANCH` | Crear ramas de trabajo `kaizen/*`, actualizar la rama asignada, crear issues/PR o comentarios si el ADR lo autoriza y la acción está auditada. | Push a `main`, merge sin gates, cambiar permisos, reglas, secrets o settings. |
| `ADMIN` | Reservado a dueño humano/administradores. | No disponible para los agentes. |

La arquitectura debe privilegiar que los agentes produzcan commits/PR drafts mediante el orquestador. Si se autoriza escritura directa de agentes en ramas, se limitará por branch protection, ownership, revisión y logs. Nunca se pasará un token a prompts o mensajes.

### 9.2 Procedimiento de trabajo por issue

1. Leer issue, `AGENTS.md`, `.kaizen/RULES.md`, `SECURITY-RULES.md`, `ROLES.md` y `PROTOCOL.md`.
2. Crear/usar la sala del issue y un worktree por agente.
3. Declarar ownership en `contracts/ownership.json`; no editar rutas ajenas.
4. Publicar mensajes numerados; usar `handoff` y esperar ACK.
5. Registrar evidencia, tests y dictamen en `reviews/<id>.md`.
6. `BLOCK` de `architect`, `security` o `qa` detiene finalize según sus competencias.
7. El orquestador ejecuta `scripts/kaizen check` y los gates Rust; no se inventan resultados.
8. PR solo por el procedimiento autorizado y con descriptor `docs/kaizen/pr-drafts/`.
9. No se empuja a `main` ni se fusiona sin las puertas de control existentes.

---

## 10. Estándares de implementación Rust

Los estándares se deben convertir en reglas de workspace, CI y plantillas de PR. No se fijan versiones de crates por intuición: cada dependencia pasa S-9 y queda registrada.

### 10.1 Calidad de código

- Toolchain y MSRV declarados y reproducibles.
- Workspace con `Cargo.lock` versionado para binarios y herramientas internas.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` como gates mínimos.
- Lints sin supresiones silenciosas; excepciones con issue y justificación en la misma línea conforme S-10.
- Evitar `unwrap()`/`expect()` en rutas de entrada o procesos operativos; reservarlos para invariantes justificadas y cubiertas.
- No introducir `unsafe` por conveniencia. Toda sección `unsafe` exige módulo acotado, `SAFETY` rationale, revisión, tests y aprobación de seguridad.
- Pruebas deterministas con reloj, filesystem, procesos, red y aleatoriedad inyectables cuando sea relevante.
- Evitar dependencias que dupliquen funcionalidad ya disponible en el standard library sin beneficio demostrado.

### 10.2 Seguridad y dependencias

- Deny-by-default, mínimo privilegio, secretos nunca en logs ni argumentos.
- Validar inputs en fronteras; no concatenar SQL, shell, rutas o plantillas con datos externos.
- Ejecutar procesos con argumentos separados, path allowlist, entorno limpio y directorio explícito.
- Bloquear merge ante vulnerabilidades críticas/altas, findings sin resolución o escáner no ejecutado.
- Verificar crate, repositorio, mantenedor, licencia, versión, advisories y procedencia antes de añadir dependencia.
- Registrar `source_id` de decisiones técnicas y tecnologías externas en `SOURCES.md`.

### 10.3 Rendimiento y recursos

- Medir baseline antes del port, no después.
- Benchmarks con versión, hardware, sistema operativo, datos, calentamiento y carga declarados.
- Separar latencia interna, latencia IPC/FFI y latencia end-to-end.
- Medir RSS, uso de CPU, throughput, colas, locks y costo de serialización.
- No aceptar una mejora microbenchmark que empeore el camino real o el consumo global.
- No optimizar antes de demostrar el hotspot con perfilado representativo.

### 10.4 Windows y multiplataforma

- Probar rutas, permisos, locks, señales, filesystem, nombres reservados, encoding y procesos por OS.
- No asumir que APIs Unix (`flock`, señales POSIX, `resource`, paths) están disponibles en Windows.
- Definir una capa de plataforma explícita y mantener la lógica de dominio independiente.
- Construir, instalar, actualizar y desinstalar desde una cuenta estándar cuando sea posible.
- La capacidad de instalar Rust en un entorno limpio debe documentarse; el usuario final no debe depender de un toolchain de desarrollo si el release entrega binarios.

---

## 11. Gestión de datos, estado y auditoría

Kaizen-Swarm utiliza una cantidad significativa de datos declarativos y persistentes bajo `.kaizen/`. Migrar código no autoriza alterar esos formatos.

- Mantener JSON/JSONL, Markdown y ENV existentes en la primera iteración Rust.
- Definir schemas y versionado explícito para cualquier formato que cambie.
- Toda migración de datos incluye lector de versión anterior, conversión repetible, backup, validación post-migración y rollback.
- Las escrituras deben ser atómicas y seguras ante concurrencia; evitar truncamientos parciales.
- Preservar IDs, `correlation_id`, `source_ids`, secuencias, fingerprints y hashes existentes.
- Las auditorías append-only deben seguir verificables; no reescribir el historial para hacerlo coincidir con el nuevo modelo.
- Los datos de aprendizaje y fallos no se borran; se conserva su linaje.
- Los casos capturados por Rust Anything y fixtures se saneán y se revisan antes de versionarse.

---

## 12. Riesgos y controles

| Riesgo | Impacto | Control obligatorio | Gate/autoridad |
|---|---|---|---|
| Cambiar comportamiento de reglas de gobernanza durante el port | Alto | Contratos actuales, pruebas de veto/ACK/ownership, ADR para cambios. | `architect`, `qa`, humano. |
| Grabar secretos o datos reales en recordings | Crítico | Sandbox verificado, fixtures sintéticos, revisión de artefactos, no leer `.env`. | `security`; S-1/S-2/S-15. |
| Incompatibilidad del vault o pérdida de datos cifrados | Crítico | Vector de pruebas, compatibilidad cruzada, versión de formato, backup, doble lectura temporal y aprobación humana. | `security` + humano; bloqueado hasta G5. |
| Shell no soportado por Rust Anything | Medio/alto | Harness CLI propio, captura de efectos, contract tests, reporte de limitación. | `rust-contract-engineer`, `qa`. |
| Falsa equivalencia por pocos casos registrados | Alto | Held-out, fuzz/property tests, casos de error, invariantes y cobertura de obligaciones. | `qa`. |
| Diferencias de plataforma | Alto | CI Linux/Windows/macOS según alcance; pruebas reales de instalación y filesystem. | `platform-engineer`, `qa`. |
| Introducir unsafe o dependencia vulnerable | Alto | `unsafe` aislado, revisión de crates, auditoría, lints y bloqueo de CI. | `security`. |
| Dos implementaciones activas divergen | Alto | Fuente de verdad por feature flag, métricas, reglas de activación, kill switch y retiro por unidad. | `architect`, `qa`. |
| Agentes escriben fuera de su ownership o en main | Crítico | READ-only hasta ADR, branches `kaizen/*`, worktrees, ownership y branch protection. | `security`, `architect`, humano. |
| Migración altera los archivos generados de agentes | Medio | Generación canónica y evaluación, no edición manual de derivados. | `dx`, `verificador-evidencias`. |
| Mejoras de rendimiento no demostradas | Medio | Benchmarks apples-to-apples y perfilado. | `rust-performance-engineer`. |
| Migrar todo a la vez impide rollback | Alto | PR pequeños, una unidad por vez, rollout por etapas. | `architect`, `qa`. |

---

## 13. Criterios de aceptación globales

La migración interna solo puede declararse finalizada cuando se cumplan todos los criterios aplicables:

### Comportamiento

- Cada comando/servicio/unidad tiene ficha de inventario, contrato y dueño.
- Todas las salidas, errores y side effects requeridos están cubiertos por tests diferenciales o harness propio.
- 100 % de los casos obligatorios de referencia pasan; ningún caso falla sin resolución documentada y aprobada.
- No hay fallback activo sin justificación y autorización; los fallbacks temporales tienen plan de eliminación.
- Los casos de gobernanza (BLOCK, ACK, leases, ownership, finalize, seguridad) permanecen invariantes.

### Calidad Rust

- Workspace completo compila para cada plataforma declarada.
- fmt, clippy, tests, auditoría de dependencias y validaciones de CI están verdes.
- `unsafe` inexistente o limitado a fronteras justificadas y auditadas.
- No hay supresiones sin issue, falsos positivos ocultos o escáneres omitidos.
- Se demuestra recuperación y rollback.

### Seguridad y datos

- Sin secretos/PII en logs, pruebas, issues, PR o recordings.
- Bóveda y auditoría verificadas por QA y seguridad antes de habilitar uso real.
- Formatos persistentes antiguos pueden leerse o se han migrado con procedimiento probado.
- Permisos GitHub y ejecución de agentes quedan en el mínimo privilegio aprobado.

### Operación

- OpenCode, GitHub, MCP, observabilidad y notificaciones funcionan mediante adaptadores probados.
- Instalación limpia, actualización, rollback y desinstalación están probados en sistemas soportados.
- README, CHANGELOG, manual de instalación, ADR y runbooks están actualizados.
- El baseline de calidad no empeora sin ADR humano.

### Definición de 100 % Rust

- No quedan implementaciones ejecutables propias de Kaizen-Swarm en Bash, Python, PowerShell u otro lenguaje.
- No quedan wrappers propios con lógica sustantiva.
- Los únicos formatos no Rust restantes son los declarativos/documentales o pertenecen a sistemas externos expresamente excluidos.
- Existe un informe final de inventario que marca cada unidad como `migrada`, `declarativa`, `externa` o `retirada`, con evidencia.

---

## 14. Instrucción de arranque para el equipo de agentes

El facilitador del equipo debe iniciar el trabajo con la siguiente directiva, adaptando los comandos de inicialización a los procedimientos vigentes y al issue real:

> **Misión:** ejecutar el proyecto `kaizen-rust-native-migration` conforme a este documento. El objetivo es convertir a Rust toda la lógica ejecutable propia de Kaizen-Swarm y crear una escuadra reutilizable de migraciones Rust para proyectos externos.
>
> **Primera ronda (R1 — análisis y contratos):** `product` confirma el alcance; `architect` abre los ADR requeridos y resuelve los conflictos de permisos; `rust-source-analyst` inventaría todos los entrypoints y dependencias; `rust-migration-architect` propone los bounded contexts y secuencia; `rust-contract-engineer` y `qa` establecen baseline y comportamiento; `security` revisa Rust Anything y los riesgos; `verificador-evidencias` verifica fuentes y resultados.
>
> **Condición de parada:** no se migra código ni se habilitan escrituras GitHub mientras falten inventario, contratos, permisos y baseline. No instalar herramientas de terceros sin aprobación humana. No tocar `.env`, secretos, rutas protegidas ni `main`.
>
> **Segunda ronda (R2 — implementación):** solo después de aprobar R1, `rust-systems-specialist`, `rust-porting-engineer` y `rust-interop-engineer` crean workspace, CI y primer piloto. Cada unidad se ejecuta en su worktree con ownership declarado y un PR pequeño.
>
> **Tercera ronda (R3 — verificación):** `rust-migration-qa`, `rust-migration-security`, `rust-performance-engineer`, `platform-engineer` y los roles canónicos emiten dictámenes separados. Cualquier `BLOCK` mantiene el issue sin integrar.
>
> Cada handoff debe llevar ACK. Cada hallazgo se registra en outbox S-11. Cada cambio de arquitectura requiere ADR. Ningún agente certifica una prueba que no ejecutó. El cierre final exige gates, evidencia reproducible y aprobación humana cuando corresponda.

### Primer resultado que debe entregar el equipo

No empezar por traducir scripts. La primera entrega del proyecto debe contener:

1. Inventario completo de ejecutables y procesos con rutas, lenguaje, dependencias, interfaces y side effects.
2. Matriz de contratos de comportamiento de `tests/run.sh`, `kaizen`, `kaizen-swarm`, `kaizen-runtime`, `kaizen-doctor` y `kaizen-vault`.
3. ADR de definición 100 % Rust, arquitectura workspace, Rust Anything y permisos GitHub.
4. Mapa de dependencias y secuencia de port con riesgo/rollback por unidad.
5. Especificación de los nuevos agentes, sus skills y su integración evaluada en OpenCode.

---

## 15. Fuentes consultadas y trazabilidad

### Repositorio Kaizen-Swarm

- [Repositorio](https://github.com/angelnereira/kaizen-swarm)
- [README](https://github.com/angelnereira/kaizen-swarm/blob/main/README.md)
- [AGENTS.md](https://github.com/angelnereira/kaizen-swarm/blob/main/AGENTS.md)
- [Reglas generales](https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/RULES.md)
- [Reglas de seguridad](https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/security/SECURITY-RULES.md)
- [Roles del swarm](https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/swarm/ROLES.md)
- [Protocolo del swarm](https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/swarm/PROTOCOL.md)
- [Roster canónico](https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/swarm/ROSTER.md)
- [Gobernanza](https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/gov/governance.json)
- [Especialista Rust existente](https://github.com/angelnereira/kaizen-swarm/blob/main/.kaizen/org/prompts/rust-systems-specialist.md)
- [Workflow de CI](https://github.com/angelnereira/kaizen-swarm/blob/main/.github/workflows/kaizen-gates.yml)
- [Runner de selftests](https://github.com/angelnereira/kaizen-swarm/blob/main/tests/run.sh)
- [Prototipo runtime Rust](https://github.com/angelnereira/kaizen-swarm/tree/main/runtime-rust-eventos)
- [Código del prototipo](https://github.com/angelnereira/kaizen-swarm/blob/main/runtime-rust-eventos/src/main.rs)

### Rust Anything

- [Repositorio y README](https://github.com/erkamyaman/rust-anything)
- [Releases oficiales](https://github.com/erkamyaman/rust-anything/releases)
- [Instalación y configuración para agentes](https://rustanything.ai/docs/introduction/install)
- [Documentación y comandos](https://rustanything.ai/)

### Notas de investigación

- La cobertura de lenguajes, comandos y gates de Rust Anything debe volver a verificarse al iniciar la instalación; es una herramienta externa en evolución.
- Los claims de rendimiento del proyecto externo no se trasladan a Kaizen-Swarm. Todo resultado propio debe medirse en el hardware y workload definidos por el equipo.
- Los hallazgos de este documento describen los archivos inspeccionados y no sustituyen una ejecución local de pruebas ni la revisión de cada módulo por sus responsables.

---

**Regla de cierre:** Kaizen-Swarm no debe convertirse simplemente en «los mismos scripts escritos en Rust». Debe conservar sus reglas de negocio y gobernanza, ganar una arquitectura nativa sostenible y convertir el conocimiento obtenido en esa migración en una capacidad formal, medible y reutilizable para migrar otros sistemas hacia Rust.

---

## Anexo de incorporación (2026-12-12, Equipo B)

- **Origen:** artefacto entregado por El Presidente el 2026-12-12; el cuerpo del documento no se modificó. Inspección original sobre el árbol `58256d2` (main publicado), anterior a los tramos 1-7 del lote F0-08 aún sin publicar.
- **Divergencia §2.2:** en ese árbol, `AGENTS.md`/`ROLES.md` permitían push en ramas `kaizen/*` mientras `governance.json` lo negaba. En la rama local `kaizen/equipo-b-f0-08-push` (commit `6224320`) ADR-0041 ya resolvió esa divergencia a favor del orquestador (deny en política y definiciones); quedará cerrada en `origin/main` cuando se publique ese árbol. Hasta entonces se mantiene GitHub en solo lectura para los agentes de migración, como pide §9.1.
- **Registro:** ADR-0046 (propuesto). Este plan se adopta como documento rector de trabajo para el Tramo 0 (inventario, contratos, baseline); la ejecución de los tramos 1-8, la creación de los ocho agentes nuevos (§5.1) y la instalación de Rust Anything (§4.4) requieren aprobación humana por gate, conforme a la condición de parada de §14.
- **Conteo verificado al incorporar:** sin correos personales no-ejemplo, sin rutas `/home/<usuario>/` reales y sin tokens conocidos en el texto.
