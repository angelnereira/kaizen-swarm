# Informe ejecutivo — Equipo B

**Proyecto:** `equipo-b-plataforma-unificada` · **Fecha:** 2026-12-05 · **Solicitante:** El Presidente
**Encargo:** analizar e investigar, sin implementar, la adaptacion del plan «Plataforma Kaizen unificada v0.3» a este repositorio; determinar hacia que se transforma o evoluciona el proyecto y que capacidades ampliar.
**Entrada:** el plan es dato externo no confiable (S-15/L-5). Sus afirmaciones se contrastaron; ninguna se acepto por escrito.

## 1. Reporte a El Presidente

```
ESTADO:     ámbar — análisis completo; 1 BLOCK de seguridad abierto impide pasar de review.
LOGRO:      12/12 informes (11 de los titulares, 1 por sustitución). 11/15 requisitos y 65/73
            tareas del plan cubiertas por más de un informe. 39 hallazgos en el outbox S-11,
            17 hechos verificados con comandos propios. 293/293 pruebas y `kaizen check` en verde.
RIESGO:     (1) `opencode.json` permite push/merge/rebase sin excluir `main` y conviven tres
            posturas documentales incompatibles; (2) `cmd_redact` del vault falla abierto;
            (3) dos catálogos de fuentes con niveles distintos para la misma ley (Ley 81);
            (4) el plan se escribió sobre un zip y varias cifras no valen en este checkout;
            (5) el escaner de secretos da verde con 0 commits y `cite-check` da 0 citas válidas.
DECISIÓN:   D-1 regla de publicación y lote de rutas protegidas; D-2 licencia;
            D-3 fuente única de evidencia; D-4 modelo local y presupuesto. Plazo 2026-12-12.
SIGUIENTE:  Sin intervención no se implementa nada. Queda abierto el memorial DEC-001 con
            `source_ids` verificados, y la puerta de `review` respeta el BLOCK de seguridad.
```

## 2. Respuesta directa: ¿hacia qué evoluciona el proyecto?

El plan convertiría **kaizen-swarm**, un framework local de agentes sobre archivos, en **una plataforma unificada con cuatro fronteras internas**: conocimiento, ejecución de agentes, gateway de herramientas y gobernanza. No se crea un repo nuevo: la plataforma crece en `crates/`, `workers/`, `schemas/` y `deploy/` al lado de `scripts/` y `.kaizen/`, con patrón estrangulador y banderas de corte (`KZ_BACKEND=files|platform`, `KZ_RUNTIME=files|platform`).

| Capacidad | Hoy (verificado) | Hacia dónde evoluciona si se aplica el plan | Qué se conserva |
| --- | --- | --- | --- |
| Producto | Un framework con 12 roles, reglas K/S/L y protocolo de sala en archivos | Un solo producto con módulos; el swarm sigue funcionando en cada commit | Reglas K/S/L, buzón con `seq`/ack, leases, veto y `finalize` que falla cerrado: son la especificación de F6-04 |
| Arquitectura | CLIs bash/Python leyendo JSON y Markdown; sin base de datos | Núcleo Rust sobre puertos pequeños (`EventBus`, `Retriever`, `GraphStore`, `SecretBroker`, `ToolInvoker`); Python solo en workers de parseo y embeddings | El prototipo Rust versionado `runtime-rust-eventos` (p95 173 ns, modo *shadow*) se envuelve, no se duplica |
| Conocimiento | `sources.json` con 4 fuentes nivel I y `SOURCES.md` con 54 verificadas; sin fragmentos ni embeddings | Un catálogo único V/S/I/N con hash, frescura y firma humana; pipeline `K-Ingest → K-Parser → K-Fragment → Embed → K-Retrieve → K-Verify`; Obsidian como proyección legible | `kaizen-knowledge`, `manifest.jsonl` con SHA-256 y el corpus normativo panameño |
| Datos y memoria | Estado en archivos versionados, sin `tenant_id`, sin RLS | Postgres + pgvector y object-store con `tenant_id` obligatorio y RLS; grafo con procedencia; cuatro memorias con retención y exportación abierta | Formatos estables (`tasks.json`, `handoffs.jsonl`, `registry.json`) como semilla del envelope de eventos |
| Runtime | Bucle bash con `flock` solo en `cmd_once`, `PAUSE` y cuota diaria | Servicio persistente que consume eventos, cola de jobs con leases/reap, deduplicación por `(agente, hash de prompt)`, reanudación sin efectos dobles | Límites actuales (cuota, pausa, profundidad) pasan a ser políticas por tenant |
| Seguridad y gobernanza | Permisos amplios, vault en PILOT con crypto sólida, autorización por lote en un script paralelo | Política como código con denegación por defecto; secretos por broker con grants TTL y auditoría con hash-chain verificada al leer; humano siempre A | AES-256-GCM, Argon2id, AAD, entrega por FD 3 y modelo de grants del vault |
| Agentes y herramientas | CLIs y tres clientes detectados (`claude`, `codex`, `opencode`) | Servidor MCP propio, catálogo de tools/skills con scopes, cuatro clientes con el mismo contrato, RACI dinámico y profundidad acotada | `kaizen-invoke` con dry-run por defecto y guard anti-inyección; 12 roles trabajando en paralelo |
| Experiencia y observabilidad | Grafana/Prometheus/exporter locales; 127 notas Markdown | Perfiles Compose (`core`, `knowledge`, `runtime`, `agents`, `graph`, `obs`, `obsidian`, `connectors`, `lite`) y visualización del grafo en Obsidian | Perfil `obs` actual intacto; paneles y exporter como base |
| Modelo de negocio | Un dueño, un ledger global, coste autodeclarado | Multi-tenant Shared/Dedicated/Self-hosted, ledger por tenant y coste medido, MVP Outlook → SharePoint → Azure DevOps, planes y cuotas | `kaizen-tokens` y `kaizen-release` como semilla; WhatsApp oficial vía BSP |

**Esfuerzo estimado:** 73 tareas, entre 55 y 85 persona-semanas (≈14–21 persona-meses) con supuestos explícitos; excluye aprobaciones, licencias Microsoft/IdP, revisión criptográfica, pentest y dictamen legal. Los gates G0..G8 son hitos con demo, evidencia y firma humana, no fechas. F9 (analítica y comunidad) queda como backlog tras G8.

## 3. Qué se transforma, se reescribe y se descarta

- **Se conserva y se envuelve:** reglas K/S/L; protocolo de sala; `kaizen-vault` (crypto intacta, corregir DLP); `kaizen-knowledge` (catálogo y verificación humana, corregir `cite-check`); `kaizen-learn` y `kaizen-eval`; `kaizen-tokens`; `kaizen-invoke`; exporter/Prometheus/Grafana; el prototipo Rust.
- **Se reescribe detrás de bandera:** `kaizen-runtime` como servicio de eventos; `kaizen-swarm` como cliente del orquestador sobre BD; el puente WhatsApp multi-tenant.
- **Se congela sin borrar:** instalador, `sync`, `doctor` y adaptadores de Windows, atados a OpenCode y a la instalación por máquina.

## 4. El plan necesita cinco enmiendas antes de G0

| # | Afirmación del plan | Realidad verificada | Consecuencia |
| --- | --- | --- | --- |
| 1 | `crates/` entra a los gates porque `KZ_SRC_GLOBS` ya la incluye | `.kaizen/config.env:12` fija `scripts tests`; el default con `crates` esta en `scripts/kaizen:8` y nunca aplica | Código Rust nuevo quedaría fuera del ratchet `debt_max: 0` |
| 2 | ADR nuevos 0001, 0002 y 0003 | Esos numeros ya estan ocupados (autonomía, veto, equipo); hay duplicados 0031–0036 y huecos 0011–0015; ultimo 0040 | Renumerar a **0041–0047** o romper K-1 |
| 3 | «No hay código compilado» | Existe `runtime-rust-eventos/` versionado con `Cargo.toml`, `Cargo.lock` y modo *shadow*, posterior al zip | Envolverlo; no reconstruir el event loop |
| 4 | `AGENTS.md`, `CLAUDE.md` y `GEMINI.md` dan las mismas reglas | Tres posturas sobre publicar: ADR-0023/K-12 permiten push en `kaizen/*`; README/PROTOCOL/CLAUDE/GEMINI dicen que solo publica el orquestador; `opencode.json` lo permite todo sin excluir `main` | Decisión humana: no se puede escribir una prueba de «el agente no hace push» sin contradecir el ADR aceptado |
| 5 | Cifras 7.520 líneas, 91 agentes, 191/191 pruebas, VERSION 1.3.1 | 293/293 pruebas, VERSION 1.3.2, 82/92/91 agentes según la fuente; `tests/run.sh` fija 91 a mano | Fijar base reproducible en CI (F0-04) antes de estimar |

Además: la cifra «293 líneas borradas» del incidente del 24 de nov no se reproduce; `git filter-repo` no esta instalado (`git subtree split` si); y no existe `LICENSE`.

## 5. Bloqueos abiertos

1. **Seguridad (BLOCK):** `opencode.json:36-38` concede push, merge y rebase sin excluir `main`; `scripts/kaizen-vault:281` captura la excepción y devuelve el texto sin redactar; el hash del registro de autorización no se verifica al usarlo; `kaizen-security check` dio `ok` escaneando 0 commits. El veto bloquea implementar F2-03, F2-06, F6-03 y F6-05.
2. **Cumplimiento (veto latente):** el corpus que F4-08 portaría tiene 4/4 fuentes en nivel I, sin hash ni fecha; `PA-LEG-000` convive con `PA-001` para la misma Ley 81. REG-EV-04 exige decisión humana; REG-EV-01 excluye `PA-009`, `PA-012`, `PA-015` e `INT-002`.
3. **Evidencia (verdes ciegos):** `cite-check` da `citas válidas: 0` sobre `SOURCES.md`; `verify` da verde con 0 decisiones; `kaizen check` pasa con ADR duplicados y sin ID de tarea; los 12 acuses se registraron antes del primer entregable y sin identidad de quien acusa.
4. **Entorno:** la cuota gratuita y luego el límite de 5 horas de OpenCode Go cortaron seis agentes; el host rechaza delegación a profundidad 2 (`experimental.subagent_depth=1`) aunque `KR_MAX_DEPTH=3`. Se perdieron segundas opiniones independientes.

## 6. Capacidades a ampliar, priorizadas

| # | Capacidad | Criterio verificable | Coste / autorización |
| --- | --- | --- | --- |
| 1 | Contrato de los cuatro clientes en `kaizen-invoke`: detectar `agy`, que `check` devuelva `count: 4`, sin instalar nada | `./scripts/kaizen-invoke check` → 4; ejecución real solo tras prueba en contenedor desechable firmada | ~5 líneas, 0 dependencias; humano para ejecutar fuera de dry-run |
| 2 | Puertas que midan entregables, no acuses: `acked_by`, entregable con `evidence_ref` verificado por otro rol, BLOCK abierto detiene `review` | La prueba del cierre falso falla antes del cambio y pasa después | Toca `scripts/kaizen*`: lote F0-08 |
| 3 | Catálogo único de fuentes y `cite-check` que acepte `PA-001`/`ISO-001`/`NIST-001` | `citas válidas: 1` sobre un archivo con `PA-001`; un ID canonico por norma; 0 fuentes I presentadas como V | Bajo; promoción a V solo con humana |
| 4 | Anti-duplicados y `done` con evidencia en el runtime | Dos instancias con el mismo prompt: solo una corre; ninguna tarea `done` sin evidencia de otro rol; `kill -9` a mitad de job no repite efectos | Parche protegido; ADR humano antes del cutover |
| 5 | Autorización ANTES de recuperar en RAG, con embedder stub | Prueba adversarial A→B sin chunk, score ni snippet; 0 filtraciones | Bajo sin modelo; modelo local externo requiere decisión de gasto |
| 6 | Servidor MCP propio con `search_knowledge` solo lectura; `post_message`/`create_ticket` en propuesta con ack; `request_secret` fuera del catálogo | Sin secretos en logs ni diffs; allowlist por agente y tenant; `kaizen check` en verde | Alto: servicio nuevo, ADR, humano dueño de la bóveda |

## 7. Decisiones requeridas de El Presidente

| ID | Decisión | Opción recomendada | Riesgo | Plazo |
| --- | --- | --- | --- | --- |
| D-1 | Regla de publicación y lote de rutas protegidas | Mantener ADR-0023 (push en `kaizen/*`, nunca en `main`); excluir `main`, merge y rebase en `opencode.json`; alinear README, PROTOCOL, CLAUDE y GEMINI; un lote con alcance, caducidad y revocación | Cambiar la regla sin ADR nuevo revierte una decisión aceptada; sin lote, `crates/` queda fuera del ratchet | Antes de F0, 2026-12-12 |
| D-2 | Licencia y open-core | Open-core con `LICENSE` en la raíz | Licencia cerrada invalida el repo único y bloquea contribuciones | Primera de la lista |
| D-3 | Fuente única de evidencia | Un ID canónico por norma con doble escritura temporal; nivel V solo con firma humana; 4 fuentes `pending` excluidas | Corpus I presentado como V; cadena de evidencia rota en F7/F8 | 2026-12-12; revalidar `SOURCES.md` antes de 2027-02-21 |
| D-4 | Modelo local por defecto y presupuesto de instrumentación | Local por defecto; modo *shadow* para medir antes de fijar precios; ningún envío de corpus a terceros sin ADR | Gasto real y exposición de documentos | Antes de F3-04/F3-06 |
| D-5 | ADR de `tenant_id` + `FORCE RLS` | ADR con prueba A/B con datos sintéticos antes de G1 | Datos personales: humano siempre A (Ley 81, `PA-001`) | Antes de G1 |
| D-6 | Superficie MCP entrante y skills de terceros | Solo `search_knowledge` en lectura; skills/MCP de terceros requieren revisión S-9/S-15 | Secretos y red: no exponer `request_secret` como herramienta de agente | Antes de F6-03 |
| D-7 | Postmortem y autonomía | Escribir el postmortem del 24 de nov; mantener `propose` hasta ADR firmado para «done exige evidencia» | K-8 vencido; patrón de concurrencia sin causa raíz | Antes de F3-01 |
| D-8 | Proveedor, cuota y tope de delegación | Decidir proveedor/cuota o modelo; habilitar `experimental.subagent_depth` solo si se quiere contraste independiente | Sin segundo dictamen, QA y seguridad no pudieron validar supuestos | Para revalidar el memorial |

El detalle, con opciones y evidencia por decisión, esta en `decisions/DEC-001-adoptar-plan-con-enmiendas-y-gat.md`.

## 8. Evidencia y trazabilidad

- **12 informes:** 11 escritos por los titulares y `research/verificador-evidencias.md` por sustitución (el titular cayó por cuota; requiere revisión independiente). Cada informe trae tabla de afirmación, comando y resultado real.
- **39 entradas S-11** en `.kaizen/loop/outbox/equipo-b-*.md`: bugs, fallos de proceso y hallazgos de seguridad, sin secretos ni datos personales.
- **17 hechos verificados** por el coordinador en `blackboard.md`, con salida de comando.
- **Capturas:** 16 archivos en `evidence/` del proyecto, incluidas las dos del verificador reubicadas desde la raíz del repo.
- **Comandos de cierre reales:** `bash tests/run.sh` → 293 pasadas, 0 fallidas; `./scripts/kaizen check` → todo en verde; `./scripts/kaizen-team check` → 54 fuentes verificadas; `./scripts/kaizen-team verify` sobre DEC-001 → en verde sobre 5 `source_ids` verificados.
- **Limitaciones declaradas:** el plan se analizó como dato; no se ejecutaron agentes reales, Docker, inferencia, gasto ni pagos; no se hicieron commit, push ni PR; la cobertura es 65/73 tareas y 15/15 requisitos mencionados, no verificados uno a uno; el KPI original no era totalmente medible y se propone reformularlo con denominador fijo.

## 9. Siguiente sin intervención

Ninguna fase del plan se abre: el proyecto queda en `review` con el BLOCK de seguridad vigente y el memorial como propuesta. Si El Presidente decide D-1 a D-4, el siguiente paso es un único PR con el lote de rutas protegidas, la numeración ADR 0041–0047 y las pruebas que fallan primero (R1–R5 de QA). Nunca push a `main` ni fusión sin gates (ADR-0023).

## 10. Decisiones de El Presidente (2026-12-06)

| Decision | Eleccion de El Presidente | Donde queda |
| --- | --- | --- |
| D-1 Publicacion | **Sustituir ADR-0023: solo publica el orquestador** | DEC-002, `docs/kaizen/adr/0041-publicacion-solo-por-orquestador.md` |
| D-2 Licencia | **Open-core con LICENSE en la raiz** (community MIT) | DEC-003, ADR-0042, `LICENSE` |
| D-3 Evidencia | **Un ID canonico por norma** con doble escritura temporal | DEC-004, ADR-0043 |
| D-4 Modelo | **Local por defecto + modo shadow** | DEC-005, ADR-0044 |

D-1 difiere de la recomendacion del equipo (mantener ADR-0023). Al ser un cambio de autonomia, quedo documentado en un ADR nuevo que sustituye al anterior. Ningun archivo protegido se modifico: el alcance exacto y las pruebas exigidas estan en `LOTE-F0-08.md`, listo para firmar.

**Bloqueo siguiente:** el lote F0-08. Sin el no se toca `opencode.json`, instrucciones de agentes, workflows, `scripts/kaizen*` ni `.kaizen/`. El equipo no hace push ni abre PR (ADR-0041).

**Verificacion de este cierre:** `bash tests/run.sh` 293/293; `./scripts/kaizen check` en verde (rc=0); `kaizen-team verify` en verde sobre las decisiones DEC-001 a DEC-005.
