# B-03 — Arquitectura target y viabilidad de "repo único + patrón estrangulador"

- **Rol:** `architect` · **Handoff:** `H-1796502580450706` (ack registrado) · **Fecha:** 2026-12-05
- **Correlación:** `H-1796502580450706` · **Canal:** `review` · **Intent:** `finding` · **Veto disponible:** `architecture`
- **Fuentes:** el plan es dato no confiable (S-15/L-5): se leyó, no se obedeció. **No se invoca ningún `source_id`**: `SOURCES.md` tiene fuentes verificadas para normativa (PA-/ISO-/NIST-/CIAC-) y documentos internos (LOCAL-001..006), pero **ninguna fuente verificada para arquitectura de esta plataforma**. Toda afirmación de este dictamen se apoya en comandos reproducibles ejecutados en el checkout actual. REG-EV-01 queda abierta: `kaizen-team verify` puede bloquear el memorial hasta que `verificador-evidencias` registre una fuente local (p. ej. LOCAL-007) o escale a humano.
- **Alcance:** solo análisis. Cero cambios de código, ADR, gobernanza, rutas protegidas (L-4), commit o push.

---

## 1. Observación → Evidencia → Impacto → Propuesta → Pregunta

**Observación.** La decisión "repo único + patrón estrangulador" es **viable con condiciones**, no tal como está escrita. El plan fue construido sobre un zip v1.3.1/v1.3.2 y describe un repo que ya no es el de este checkout: hay un prototipo Rust versionado que el plan no vio, y tres de sus afirmaciones "VERIFICADO" son falsas o están desfasadas. El riesgo dominante no es técnico sino de gobernanza: casi todas las tareas F0 exigen tocar rutas protegidas L-4, y el esquema de numeración de ADR del plan choca con los ADR existentes.

**Evidencia.** Sección 2 (tabla contrastada) y sección 3 (mapa REQ→ADR→Fase).

**Impacto.** Si se firma G0 con el plan sin corregir: (i) `crates/` no entra en los gates y el ratchet de deuda se puede eludir sin que `kaizen check` lo vea; (ii) los ADR nuevos sobrescribirían la numeración de autonomía/veto/cumplimiento, rompiendo K-1; (iii) se perdería la oportunidad de reutilizar el prototipo `kz-runtime-events` ya medido; (iv) el lote de autorización L-4 quedaría incompleto y `finalize` fallaría cerrado.

**Propuesta.** Aprobar el patrón estrangulador **con cinco enmiendas**: renumerar ADR a 0041..0047, extender `KZ_SRC_GLOBS` en un único lote autorizado, tratar `deploy/` y `docker-compose.yml` como infraestructura protegida, adoptar el prototipo Rust como semilla del puerto `EventBus`, y condicionar la salida futura a `git filter-repo` **instalado** (hoy no lo está). Detalle en secciones 3–5.

**Pregunta.** ¿Autoriza El Presidente el **lote único de rutas protegidas** (F0-08) y la **numeración ADR-0041..0047** antes de G0? Ver sección 6.

---

## 2. (a) Afirmaciones del plan contrastadas con el repo real

| # | Afirmación del plan | Comando ejecutado | Resultado real | Veredicto |
| --- | --- | --- | --- | --- |
| 1 | §3.5: "`kaizen check` ya mide código en `src lib app pkg crates` (`KZ_SRC_GLOBS`); una carpeta `crates/` entra a los gates sin inventar nada" | `grep -n KZ_SRC_GLOBS .kaizen/config.env`; `sed -n '1,10p' scripts/kaizen`; `grep -n KZ_SRC_GLOBS scripts/kaizen` | `config.env:12: KZ_SRC_GLOBS="scripts tests"`; `scripts/kaizen:5` hace `. .kaizen/config.env` **antes** de `scripts/kaizen:8: KZ_SRC_GLOBS="${KZ_SRC_GLOBS:-src lib app pkg crates}"` → el default nunca aplica. `src_dirs()` solo ve `scripts tests` | **FALSA en este repo.** El default del script sí incluye `crates`, pero la config del repo lo sobrescribe. El plan se contradice con su propio §3.5 coste 1, que admite que sumar Rust exige tocar `.kaizen/config.env` (L-4). `debt_max: 0` (`.kaizen/baseline.json`) no cubrirá código nuevo hasta corregir esto |
| 2 | §8/§9: ADRs por firmar antes de G0 = "lenguaje (0001), estructura (0002), licencia (0003)" | `ls docs/kaizen/adr/ \| head -20` | `0001-autonomia-nivel-3.md`, `0002-veto-de-cumplimiento-e-investigacion-normativa.md`, `0003-modelo-de-equipo-proactivo.md` ya existen. Último libre: `0040-...`; siguiente: `0041` | **FALSA / colisión.** Reutilizar 0001–0003 rompería K-1 (la documentación manda) y la trazabilidad. El plan detectó duplicados (0031×3, 0032×3, 0033×2, 0034×3, 0035×2, 0036×2; huecos 0011–0015) pero no detectó que sus propios números están ocupados |
| 3 | §3.1: "No hay código compilado ni base de datos" | `git ls-files runtime-rust-eventos`; `cat runtime-rust-eventos/Cargo.toml`; `cat runtime-rust-eventos/README.md` | Hay **código Rust versionado**: `kz-runtime-events` (Cargo.toml + Cargo.lock + src/main.rs), binario en `target/release/`, deps fijadas (`tokio =1.54.1`, `notify =6.1.1`, `sha2 =0.10.9`, `serde =1.0.229`, `serde_json =1.0.154`, `libc =0.2.191`), modo `shadow`, dedupe SHA-256, `flock` + `O_APPEND`, p95 173 ns medido. Creado 2026-12-03, posterior al zip analizado | **FALSA en el checkout actual.** El plan asume "partir de cero en Rust"; ya existe una semilla con suite (`cargo fmt/clippy/test` en verde) y con `CHANGES_REQUESTED` abiertos de security/data-expert/qa. Unificar debe **envolver** este prototipo, no ignorarlo ni duplicarlo |
| 4 | §3.5: "Existen `AGENTS.md`, `CLAUDE.md` y `GEMINI.md`: los clientes de agentes ya reciben las mismas reglas" | `head -25 AGENTS.md`; `cat CLAUDE.md`; `cat GEMINI.md` | Los tres existen pero **no dicen lo mismo**: `AGENTS.md` permite "commit y push en ramas `kaizen/*` y abrir PRs por iniciativa propia" (ADR-0023); `CLAUDE.md` y `GEMINI.md` dicen "No hagas push ni abras PR: lo hace el orquestador". `GEMINI.md` además afirma "tiene precedencia sobre AGENTS.md" | **FALSA en el núcleo.** Es la divergencia que el propio plan detecta en §3.2 hallazgo 4, extendida a los tres clientes. Refuerza F0-09: la política debe ser código con tabla de verdad, no prosa en tres archivos |
| 5 | §3.2: "Versión: README v1.2.0/v1.3.0 frente a `VERSION` = 1.3.1" | `cat VERSION`; `grep -nE 'v1\.[0-9]' README.md \| head` | `VERSION` = **1.3.2**; README mantiene badge `v1.3.0` y tabla `v1.2.0`; 8 tags en el repo | **DESFASADA.** Corregir a 1.3.2 antes de fijar la línea base; el plan se apoya en un zip, no en el estado versionado actual |
| 6 | §3.1: "977 archivos, ~7.500 líneas, 51 CLIs" | `git ls-files \| wc -l`; `ls scripts/kaizen* \| wc -l`; `cat scripts/kaizen* \| wc -l` | 1167 archivos versionados; 46 archivos `scripts/kaizen*`; 6414 líneas con ese glob | **SIN VERIFICAR con ese comando.** Cifra del zip, no reproducible aquí. Debe recalcularse en CI (F0-04) antes de citarla en un ADR |
| 7 | §3.5 "Salida futura: se extraen con `git filter-repo` conservando historial" | `command -v git-filter-repo`; `git filter-repo --version`; `git subtree -h \| head -5`; `git rev-list --count HEAD`; `git rev-list --merges --count HEAD`; `git tag \| wc -l` | `git-filter-repo` **NO instalado** ("not a git command"). `git subtree split` sí existe. Historial: 211 commits, 34 merges, 8 tags, `.git` 29M | **SIN VERIFICAR / dependencia no disponible.** La estrategia de salida no es ejecutable hoy; ver sección 5 |

*Nota de alcance:* `docker-compose.yml` (solo exporter+Prometheus+Grafana, imágenes fijadas), `Dockerfile` (`python:3.12.8-slim-bookworm`, `USER kaizen` uid 10001), 5 workflows en `.github/workflows/` y 3 hooks en `.githooks/` sí quedaron **verificados** y coinciden con §3.1/§3.5. `opencode.json:36-37` (`git push*`/`git merge*` = allow) también coincide con §3.2 hallazgo 4. `tests/run.sh:92,148` fija 91 agentes a mano, como dice §3.4.

---

## 3. (b) Mapa REQ → ADR → Fase (qué se transforma / hacia qué evoluciona)

Numeración corregida: los ADR nuevos empiezan en **0041** (0001–0040 están ocupados). "Transforma" = adaptador sobre lo que ya existe; "evoluciona" = capacidad nueva detrás de bandera.

| REQ | ADR (propuesto) | Fase / Gate | Qué se transforma (estrangulador) | Hacia qué evoluciona el repo |
| --- | --- | --- | --- | --- |
| REQ-01 producto único, swarm sigue vivo | ADR-0042 estructura | F0-02, F0-07 · G0 | `scripts/` y `.kaizen/` quedan congelados como legado funcional | De "framework de agentes" a "núcleo + módulos" en el mismo checkout; cada commit mantiene `tests/run.sh` en verde |
| REQ-02 SOLID, núcleo sobre puertos | ADR-0041 lenguaje, ADR-0043 licencia | F1-05, F2-03, F4-05 · G1/G2 | `kz-runtime-events` se envuelve detrás de `EventBus`; `kaizen-vault` detrás de `SecretBroker` | De CLIs bash que leen archivos a servicios con `Retriever`, `Embedder`, `GraphStore`, `SecretBroker`, `ToolInvoker`, `EventBus` con suite de contrato |
| REQ-03 contenedores acoplables | ADR-0042 | F1-01 · G1 | `docker-compose.yml` (3 servicios) pasa a perfil `obs` sin cambios | De-compose-monolítico a perfiles `core/knowledge/runtime/agents/graph/obs/obsidian/connectors` + `lite` |
| REQ-04 capas explícitas | ADR-0041, ADR-0042 | F1-01..07, F3-01, F3-04 · G1/G3 | `scripts/` (datos en JSON/MD) se lee vía `kz-store-files` | De archivos del repo a Postgres+pgvector/object-store (datos), Linux+Compose (infra), `control-plane`/`knowledge-api` (backend), `model-gateway` (inferencia), `runtime` (runtime) |
| REQ-05 runtime persistente e ingesta | ADR-0045 bus | F3-01, F3-07, F4-02 · G3 | Bucle bash `flock` + PAUSE → adaptador `files`; prototipo Rust `shadow` → adaptador de eventos | De corridas periódicas a servicio con leases, reanudación, webhook HMAC y observador de carpeta; `active` solo tras ADR humano |
| REQ-06 modelos locales + externos | ADR-0046 modelo local | F3-04, F3-05 · G3 | Sin conector actual: `model-gateway` es nuevo, con bandera de enrutado por política | De un único `opencode run` a API compatible OpenAI con ≥1 local y ≥2 externos, PII enrutado solo a modelos aprobados |
| REQ-07 Claude/OpenCode/Codex/Gemini | ADR-0047 nombre (identidad), ADR-0044 políticas | F6-03, F6-05 · G6 | `AGENTS.md`/`CLAUDE.md`/`GEMINI.md` divergentes → una sola política como código | De 3 archivos de instrucciones contradictorios a `ToolInvoker` con contrato único, dry-run y sandbox para los 4 clientes |
| REQ-08 MCP/APIs/agentes/skills | ADR-0044, ADR-0043 | F6-02..04 · G6 | `kaizen-invoke` y el protocolo de sala (buzón/ack/lease/veto) son la especificación | De CLIs y buzón en archivos a `ToolInvoker` + orquestador sobre DB/eventos con la misma suite de paridad |
| REQ-09 Obsidian como capa visual | ADR-0042 | F5-03..05 · G5 | `.kaizen/learning`, `.kaizen/org/knowledge`, `docs/kaizen` → proyección | De markdown disperso a vault generado (frontmatter + `[[wikilinks]]`) por tenant, con `_inbox/` saneado |
| REQ-10 multi-tenant, auth antes de recuperar | ADR-0044, ADR-0045 | F1-02, F2-01, F4-06, F8-01 · G1/G8 | Sin tenant actual (estado global en archivos) | De un único propietario a `tenant_id` obligatorio + RLS + autorización **antes** de `Retriever` |
| REQ-11 gobernanza/humano/secretos | ADR-0043, ADR-0044 | F2-04..06, F3-08 · G2/G3 | ADR-0036 (autorización por lote), ADR-0037 (broker), ADR-0023 (push) se portan como políticas | De reglas en prosa y hash-chain en archivos a motor deny-by-default, `SecretBroker` con grants TTL y aprobación fuera de banda |
| REQ-12 cuatro memorias exportables | ADR-0042 | F5-06, F5-07 · G5 | `kaizen-learn`, `kaizen-eval`, `kaizen-tokens` se envuelven | De JSONL versionado a memorias con retención propia y export abierto (sin lock-in) |
| REQ-13 normativa Panamá verificada | ADR-0043 (licencia de packs) | F4-01, F4-07, F4-08, F5-08 · G4 | `sources.json` + `SOURCES.md` (PA-001..015 verificados/pending) se portan | De catálogo JSON a tablas con nivel V/S/I/N, SHA-256, frescura y `cite-check`; **PA-009/PA-012/PA-015 siguen `pending` → REG-EV-01 bloquea** |
| REQ-14 MVP empresarial | ADR-0044, ADR-0046 | F7-01..07 · G7 | Sin conectores Outlook/SharePoint/Azure DevOps hoy | De flujo manual a correo→evento→diagnóstico con evidencia→ticket tras aprobación humana (datos sintéticos en la demo) |
| REQ-15 aprendizaje y ratchet | ADR-0041 | F5-07, F6-07 · G5/G6 | `.kaizen/baseline.json` (`debt_max: 0`) se extiende a `crates/` | De ratchet que solo ve `scripts tests` a ratchet por tenant con `KZ_SRC_GLOBS` corregido y evaluaciones versionadas |

**Bandera de corte:** `KZ_BACKEND=files|platform` (§4.6) **no existe hoy** — `grep -rnE 'KZ_BACKEND|KZ_RUNTIME' scripts .kaizen/config.env docs` devolvió vacío. Es una propuesta, no un mecanismo probado; debe entrar con su prueba de doble adaptador antes del primer corte. Lo mismo aplica a `KZ_RUNTIME=platform` (F3-01).

---

## 4. (c) ADRs que El Presidente debe firmar antes de G0

Autoridad: `architect` **recomienda**, no aprueba (`approve: false`). Los 7 requieren firma humana; los que tocan L-4 además requieren el lote ADR-0036. Numeración propuesta **0041–0047** (0001–0040 ocupados).

| ADR | Decisión | Recomendación del arquitecto | Riesgo principal / condición de firma |
| --- | --- | --- | --- |
| **0041** (no 0001) | Lenguaje del núcleo | **Rust** para núcleo/gateways/políticas; **Python** solo en workers de parseo/embeddings. Semilla: `runtime-rust-eventos` ya medido (p95 173 ns, 4 tests en verde) | El prototipo declara "NO apto para producción": sin HMAC, sin hash-chain, sin reloj inyectable oficial. Sus 6 crates están fijados pero **sin `source_id` ni `cargo audit`** → S-9/REG-EV-01. Prohibido modo `active` hasta revisión de seguridad; nunca borrar el legado bash en el mismo commit |
| **0042** (no 0002) | Estructura del repo | **Repo único** con `crates/`, `workers/`, `schemas/`, `deploy/`; `scripts/` y `.kaizen/` congelados como legado. Añadir `deploy/` a la lista de rutas de autorización | `crates/` no entra en gates hasta extender `KZ_SRC_GLOBS` (hoy `scripts tests`); `deploy/` contiene Compose = **infraestructura L-4**, y F1-01 toca `docker-compose.yml` raíz. Condición: un solo lote F0-08 con alcance, caducidad y revocación |
| **0043** (no 0003) | Licencia y open-core | **Open-core**: community MIT/Apache-2.0, enterprise como módulos separados; `LICENSE` en raíz (hoy **no existe**) y mapa explícito de qué es community | `runtime-rust-eventos/Cargo.toml` ya dice `license = "MIT"` sin ADR → señal de facto que debe ratificarse. Si se elige licencia cerrada, **cae la viabilidad del repo único** (ver §5) y se bloquean contribuciones externas |
| **0044** | Motor de políticas | **Cedar** (tipado, Rust-native, deny-by-default) con tabla de verdad como prueba; **OPA/Rego** como alternativa si hace falta ecosistema. Debe incluir la regla "el agente no hace push" que hoy contradicen `opencode.json:36-37` y `AGENTS.md` | Ninguno de los dos tiene `source_id` en `SOURCES.md`: alta probabilidad de `pending` → **no apto para G0 sin verificación S-9**. No sustituir la revisión humana de seguridad (ADR-0002) |
| **0045** | Bus por defecto | **Postgres-outbox** en perfil `lite`; **NATS JetStream** solo cuando haya evidencia de carga. Un puerto `EventBus`, una suite de contrato | Hoy no hay Postgres ni NATS en el repo (compose solo exporter/Prom/Grafana). Mantener dos adaptadores desde G1 duplica coste de pruebas; diferir NATS reduce riesgo. El prototipo Rust ya implementa dedupe + `flock`: reutilizar su contrato |
| **0046** | Modelo local por defecto | **Local por defecto** (llama.cpp/Ollama tras ADR de crate), externo solo por política de sensibilidad; medir coste en F3-06 antes de planes F8-04 | Licencia de pesos del modelo sin `source_id`; riesgo de PII a proveedor externo (F2-07/F3-05). La demo F7-07 exige datos sintéticos y sin evaluación individual de personas |
| **0047** | Nombre del producto | Mantener **Kaizen** como producto y `kaizen-fabric` como módulo; no renombrar el repo ni los prompts en G0 | Renombrar rompe ADRs, `docs/`, prompts y los 8 tags; la identidad es decisión sensible de El Presidente. Evitar colisión con marcas de clientes MCP externos |

**Secuencia de firma sugerida:** 0043 (licencia) → 0042 (estructura) → 0041 (lenguaje) → 0044/0045/0046 (políticas, bus, modelo) → 0047 (nombre). La licencia va primero porque decide si el repo único sigue en pie.

---

## 5. (d) Contraejemplo: cuándo NO conviene unificar y cómo salir

**No conviene unificar** si se da cualquiera de estas condiciones, verificables con los datos del repo:

1. **ADR-0043 elige licencia cerrada** → K-15/ADR-0024 prohíbe escribir gobernanza en el repo destino y el modelo open-core ya no encaja. El plan lo reconoce en su §3.5 ("cuándo sí convendría un repo aparte").
2. **El lote L-4 crece más allá de un PR** → hoy exige tocar `.kaizen/config.env`, `.github/workflows/kaizen-gates.yml`, `opencode.json`, `AGENTS.md`/`CLAUDE.md`/`GEMINI.md`, `docker-compose.yml` y `docs/kaizen/loop/`; son 6+ rutas protegidas. Si cada fase necesita un lote nuevo, el coste de gobernanza supera el ahorro de reutilizar gates.
3. **El CI de la plataforma domina al framework** → `kaizen-gates.yml` ya corre `tests/run.sh` + 4 checks en cada PR; añadir Rust (`cargo clippy -D warnings`, `cargo audit`) y Compose puede convertir cada issue del swarm en un pipeline largo.
4. **Necesidad de colaboradores externos solo en la plataforma** → el permiso `git push*` de `opencode.json:36` aplica a todo el repo; no hay aislamiento de contribución por módulo.
5. **Aislamiento normativo distinto** → si un tenant exige separación física de datos bajo PA-001 (Ley 81) con ciclo de despliegue propio, un self-hosted separado es más defendible. PA-001 está `verified`, pero la decisión legal requiere humano (ADR-0002).

**Cómo salir (plan de reversión, no ejecutado):**

- Herramienta deseada: `git filter-repo --path crates/ --path workers/ --path schemas/ --path deploy/ --to-subdirectory-filter <nuevo-repo>`. **No ejecutable hoy**: `command -v git-filter-repo` → vacío y `git filter-repo --version` → "not a git command". Instalarla requiere aprobación humana (S-9).
- Alternativa disponible: `git subtree split --prefix=crates/` (verificado: `git subtree -h` muestra `split`). Conserva historial del subárbol sin reescribir el repo original.
- Riesgo de `filter-repo`: reescribe **todos** los hashes — 211 commits, 34 merges, 8 tags, 1167 archivos, `.git` 29M. Requiere coordinación con El Presidente, congelación de ramas `kaizen/*` y comunicación a los worktrees abiertos. Nunca ejecutar desde una rama con handoffs pendientes.
- Extracción **solo** de rutas de producto: **no llevar `.kaizen/`, `docs/kaizen/`, hooks ni prompts** al repo nuevo (K-15/ADR-0024: la comunidad vive en la máquina, no en el código destino).
- Reversión antes de cualquier corte: la bandera `KZ_BACKEND=files` mantiene los CLIs bash leyendo archivos; `git subtree split` es la salida sin bandera.

---

## 6. (e) Pregunta concreta sobre decisión sensible

**A El Presidente:** ¿Aprueba, como **un único lote autorizado (F0-08/ADR-0036)** y antes de G0, (1) extender `KZ_SRC_GLOBS` de `scripts tests` a `scripts tests crates workers schemas deploy` en `.kaizen/config.env`, (2) añadir `cargo fmt/clippy/test` al job `framework` de `.github/workflows/kaizen-gates.yml`, (3) alinear `opencode.json` con K-12 retirando `git push*`/`git merge*` y con `CLAUDE.md`/`GEMINI.md`, y (4) reservar la numeración **ADR-0041..0047** para las siete decisiones de la sección 4?

- **Opción recomendada:** sí, en un solo PR con alcance por prefijo, caducidad de 30 días, revocación y hash del registro; la firma de licencia (0043) va primero.
- **Riesgo de no aprobar:** G0 no puede abrirse — `crates/` queda fuera del ratchet (`debt_max: 0` no se aplica), los ADR colisionan con 0001–0003 y `finalize` falla cerrado por propiedad violada (L-4).
- **Plazo sugerido:** antes del gate G0; el lote caduca en 30 días y se revalida en la retrospectiva.
- **Escalado adicional:** `verificador-evidencias` debe registrar una fuente local verificada (LOCAL-007) para la decisión de arquitectura o confirmar que `kaizen-team verify` acepta comandos reproducibles; mientras tanto, **veto `architecture` preventivo** sobre cualquier cambio que toque rutas L-4 sin el lote.

---

## 7. Cierre y trazabilidad

- **Dictamen:** `CHANGES_REQUESTED` al plan (no al código). No hay BLOCK sobre el proyecto porque no se ejecutó ningún cambio.
- **Ack del handoff:** registrado (`H-1796502580450706`).
- **Recursión:** se intentó delegar una vez a `platform-engineer` (profundidad 2) para validar la salida `git filter-repo`; el runtime respondió `Subagent depth limit reached (1)`. Se consolidó directamente con comandos en la sección 5. Tope 3 no alcanzado; sin delegación a uno mismo ni a `kaizen-installer`.
- **Verificación ejecutada:** `./scripts/kaizen-team ack equipo-b-plataforma-unificada H-1796502580450706` → "ack registrado". No se ejecutó `scripts/kaizen check` porque este frente no produce cambios; el checklist final del proyecto lo ejecuta el facilitador tras consolidar los 12 informes.
