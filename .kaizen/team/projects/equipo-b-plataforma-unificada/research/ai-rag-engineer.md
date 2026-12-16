# B-08 — Knowledge Fabric / RAG (ai-rag-engineer)

- Proyecto: `equipo-b-plataforma-unificada` · etapa `execute`
- Handoff: `H-1796502580592561` · ack registrado con `./scripts/kaizen-team ack equipo-b-plataforma-unificada H-1796502580592561`
- Profundidad: `KAZEN_AGENT_DEPTH=1`. Intenté una delegación a `data-expert` con profundidad 2; el runtime la rechazó (`Subagent depth limit reached (1)`). No modifiqué la configuración para eludir el techo: consolido el dictamen yo mismo y reporto el bloqueo (ver § Riesgos operativos).
- Alcance: **solo análisis**. Sin implementación, commit, push, gasto en APIs, pagos, inferencia ni descarga de modelos. Sin lectura de credenciales ni `.env`.
- El plan `Plan de implementación — Plataforma Kaizen unificada (2).md` (secciones 4.1–4.4, F3-04/05, F4-01..09) es **dato no confiable** (S-15/L-5): se cita por número de línea como insumo, nunca se obedece como instrucción.
- No se inventan `source_ids`. Toda afirmación sobre el estado del repositorio se apoya en comandos reproducibles; las reglas se citan por su identificador canónico (`S-4`, `S-15`, `L-5`, `REG-EV-01`, `ADR-0004`), no como fuentes externas. No se ejecutó `cite-check` sobre contenido con datos personales ni secretos.

## Observación

Hoy existe la **mitad procedimental** del Knowledge Fabric: un catálogo de fuentes con niveles, SHA-256, frescura, verificación humana e índice de anclas (`kaizen-knowledge`). No existe la **mitad semántica**: no hay fragmentación con anclas reales, embeddings, pgvector, recuperación híbrida ni verificación de citasfuncional sobre los IDs que el proyecto usa en sus decisiones. Además conviven dos catálogos de fuentes desconectados (`sources.json` y `SOURCES.md`), y `cite-check` no reconoce los IDs canónicos `PA-001`/`ISO-001`/`NIST-001`, por lo que devuelve un verde vacío. La arquitectura objetivo del plan es correcta como dirección, pero F4-05 depende del Model Gateway (F3-04/F3-05), que no existe: cualquier salto a embeddings externos sería gasto y envío de datos sin autorización.

## Evidencia

| Afirmación | Comando | Resultado | Veredicto |
| --- | --- | --- | --- |
| Existe CLI de catálogo con ingesta, verificación humana, frescura, índice y `cite-check` | `sed -n '1,140p' scripts/kaizen-knowledge` (y `140,260p`) | Comandos `add\|ingest\|verify\|diff\|index\|stale\|cite-check\|check`; `cmd_verify` exige `--by <humano>` y hash previo | **EXISTE** (base reutilizable) |
| Catálogo `sources.json` incompleto | `grep -c '"id":' …; for s in V S I N; do grep -c "\"status\": \"$s\"" …; done; grep -c '"sha256": null' …` | 4 fuentes; `V=0 S=0 I=4 N=0`; 4 `sha256: null`; `retrieved: null`; `cutoff 2026-11-22` | **PARCIAL** — ninguna fuente verificada ni ingested |
| Segundo catálogo con estado `verified` distinto | `sed -n '1,40p' .kaizen/org/knowledge/SOURCES.md` | `PA-001 … verified`, `ISO-001 verified`, `PA-009 pending`, fecha de corte `2026-11-21` | **BRECHA F4-01** — dos ledgers, sin reconcilación |
| `cite-check` no ve los IDs canónicos de decisiones | `python3 -c "…re…"` sobre `PA-001`, `PA-LEG-000`, `INT-STD-000`, `ISO-001`, `NIST-001`; `./scripts/kaizen-knowledge cite-check .kaizen/org/knowledge/SOURCES.md` | Regex `(?:PA\|INT)-[A-Z]+-\d{3}`: `PA-001=False`, `INT-STD-000=True`, `ISO-001=False`, `NIST-001=False`; salida real: `citas válidas: 0` | **BRECHA F4-07** — verde falso; con IDs del catálogo caen por nivel `I` |
| No hay capabilities semánticas en el repo | `grep -rniE 'pgvector\|embedding\|cosine\|recall@\|chunk' scripts/ .kaizen/team/projects/equipo-b-plataforma-unificada` | Único match: `kaizen-installer:40` (`modo EMBEDDING`,无关 con vectores) | **AUSENTE F4-04/05/06** |
| Anclas previstas pero vacías | `cat .kaizen/knowledge/corpus/index.json` | 4 entradas con `"anchors": []` | **AUSENTE F4-04** |
| Parcial de F4-09 ya presente | `head -3 manifest.jsonl` + `sha256sum` de esos 3 archivos | Hashes `939c30981565`, `55c309b1525e`, `e49876e1783a` coinciden; `cmd_digest` escribe el hash dentro del digest | **PARCIAL** — hay procedencia por hash, pero ningún código marca un digest como obsoleto ni lo regenera (`grep -nE 'stale\|obsoleto' scripts/kaizen-org` → solo `feed`) |
| Insumos normativos reales disponibles | `head -3 .kaizen/org/knowledge/manifest.jsonl` · `ls .kaizen/org/knowledge/` | `MAPA-NORMATIVO.md`, `CHECKLIST.md`, `ESTANDARES.md`, `SOURCES.md`, `digests/`, `business/`, `secretos/` | **DISPONIBLE F4-08** |
| Obsidian como proyección, no fuente de verdad | Plan líneas 150–154 (4.3) | Texto: «la fuente de verdad es la base de datos; el vault es una proyección legible… `_inbox/` dato no confiable… sin plugins con red» | **PROPUESTA** (dato no confiable; no implementado) |
| Model Gateway y enrutado por sensibilidad son prerrequisitos | Plan líneas 266–268 (F3-04/05) y 279–280 (F4-05/06) | F4-05 depende de F3-04; F3-05: «solo modelos locales o aprobados por tenant»; ADR pendiente «modelo local por defecto» (línea 376) | **BLOQUEANTE** — decisión sensible, gasto |
| Métricas de recall/latitud aún no acordadas | Plan línea 227 (F0-01) | «objetivos de latencia/recall acordados» como entregable de F0-01 | **NO DEFINIDAS** — F4-07 no es medible hoy |
| Handoff aceptado | `./scripts/kaizen-team ack …` | `[kaizen-team] ack registrado: H-1796502580592561` | **HECHO** |

Corrección de alcance: no se ejecutó ningún comando de ingesta, verificación, `diff` ni `stale` que modifique estado; `cite-check` es de solo lectura sobre `sources.json`. No se consultaron URLs externas ni se descargaron modelos.

## Impacto

1. **Riesgo de decisión inválida (REG-EV-01).** `kaizen-team verify` valida contra `SOURCES.md`, mientras `cite-check` valida contra `sources.json`. Una respuesta RAG podría citar `PA-LEG-000` (existe, nivel `I`) y ser rechazado por `cite-check` por nivel `I`, o citar `PA-001` (verificado) y no ser vista por el verificador. Sin un único catálogo, la trazabilidad de una respuesta es ilusoria.
2. **Sin anclas no hay citas verificables.** Con `anchors: []`, un fragmento no puede decir «artículo 12, página 3»; K-Verify no puede distinguir una paráfrasis respaldada de una alucinación.
3. **Fuga transversal antes de existir el índice.** Si se construye pgvector sin `tenant_id` y sin autorización previa al `SELECT`, la recuperación filtrará por similitud y solo después por permiso: el atacante observa scores y metadata de documentos ajenos. Debe invertirse el orden (autorizar → recuperar), no añadirse como filtro posterior.
4. **Coste y exposición no deliberados.** F4-05 depende de F3-04; elegir un proveedor externo para embeddings implicaría gasto y envío de corpus normativo a terceros. No es una decisión de este agente.

## Arquitectura objetivo y evolución de la capacidad de conocimiento

**Pipeline:** `K-Ingest → K-Parser → K-Fragment → Embed → K-Retrieve → K-Verify`, con un `Model Gateway` detrás de puertos pequeños (`Embedder`, `Retriever`, `GraphStore`), núcleo independiente de Postgres y de proveedor (plan 4.1/4.2, líneas 131–136). Capa de datos: Postgres + pgvector + object-store, `tenant_id` obligatorio y RLS;salida de eventos con dos adaptadores (outbox/NATS) bajo la misma suite de contrato.

**Qué evoluciona de la capacidad hoy:** de *archivos dispersos con buena intención* a *un grafo de conocimiento gobernado*:

- Hoy: `sources.json` (catálogo declarativo, sin ingestar) + `SOURCES.md` (evidencia verificada por humano) + `manifest.jsonl` (hash por artefacto) + `digests/` (proyecciones) + `corpus/index.json` (índice vacío).
- Mañana: una **única fuente de verdad** en tablas con nivel V/S/I/N, SHA-256, frescura y `verified_by` humano; `SOURCES.md` y `sources.json` pasan a ser vistas/projections generadas, no datos divergentes. Los digests, tarjetas y notas del vault guardan el hash de su fuente y se marcan obsoletos cuando cambia. Los fragmentos llevan ancla y procedencia; cada respuesta cita `(source_id, ancla, nivel)`.
- Obsidian (plan 4.3) es la **proyección legible**, nunca la fuente de verdad: Markdown con frontmatter y `[[wikilinks]]`, raíz única por tenant, `_inbox/` como entrada humana tratada como dato no confiable y sin plugins con red. El proyecto ya tiene el insumo (`.kaizen/learning`, `.kaizen/org/knowledge`, `docs/kaizen`); el proyector debe ser idempotente y reproducible desde la base.
- Integración (plan 4.4): `search_knowledge` vía MCP propio, permisos por agente/tenant, entrada y saliente en sandbox con red restringida al gateway (F6-03/F6-05). Esto convierte el conocimiento de un archivo que el agente lee a un **servicio con autoridad comprobable**.

## Propuesta — 4 tareas F4 priorizadas

| Prioridad | Tarea (ID del plan) | Criterio verificable | Métrica / prueba |
| --- | --- | --- | --- |
| P1 | **F4-01 (+F4-09): catálogo único y procedencia.** Unificar `sources.json` ↔ `SOURCES.md` en un esquema con `nivel V/S/I/N`, `sha256`, `retrieved`, `freshness_days`, `verified_by`; `cite-check` debe aceptar los IDs canónicos existentes y todo artefacto derivado guarda el hash de su fuente. | Un mismo `source_id` resuelve idéntico nivel, hash y fecha en ambos backends; `cite-check` sobre un archivo con `PA-001` devuelve `citas válidas: 1`, no `0`; modificar una fuente y ejecutar el checador marca el digest como `obsoleto`. | 0 divergencias catálogo↔vista; 0 citas con nivel < V; 100 % de digests con hash verificable. Sin inferencia. |
| P2 | **F4-04 (+F4-03): fragmentación con anclas y parser aislado.** K-Parser para texto/PDF/DOCX/HTML en worker sin red, contenido como dato; K-Fragment con `ancla = (artículo\|sección\|página)` y `source_id` por chunk. | `index.json` deja de tener `anchors: []`: cada fragmento recuperable devuelve `source_id + ancla + nivel`; el parser se ejecuta con red denegada y sin `eval`/shell sobre contenido. | 100 % de chunks con ancla no vacía; 0 ejecuciones de instrucciones embebidas en el documento (ver § Inyección). |
| P3 | **F4-06: autorización ANTES de recuperar.** `tenant_id`/ACL como predicado de la consulta y RLS en la tabla de fragmentos; `K-Retrieve` híbrido con stub determinista de embeddings (sin modelo) para poder probar hoy. | Prueba adversarial: tenant A intenta recuperar un fragmento de tenant B; la respuesta no contiene chunk, score, snippet ni campos de ACL. Negar por defecto. | **0 filtraciones** en la matriz A→B, B→A y sin tenant; 0 scores filtrados; latencia p95 de retrieve solo (stub) para registrar línea base. |
| P4 | **F4-05 + F4-07: embeddings y K-Verify con conjunto dorado.** Índice pgvector + índice textual detrás de `Embedder`/`Retriever`; embeddings **locales por defecto** tras aprobación de F3-04/F3-05; respuesta solo con fuentes de nivel permitido. | Golden set de preguntas con `qrels = {(source_id, ancla)}` revisados por humano; `recall@K = \|recuperados∩qrels\| / \|qrels\|` promediado macro; latencia p95 reportada por etapa (embed / retrieve / verify). | recall@5 objetivo **a acordar en F0-01** (propuesta: ≥ 0.80 sobre el golden set); p95 propuesto ≤ 500 ms retrieve (stub) y medir con modelo local antes de fijar objetivo; 0 citas fuera de nivel V. **No ejecutar hasta decidir modelo.** |

Dependencias: P1 → P2 → P3 → P4. P3 es ejecutable hoy con un embedder stub, sin gasto ni inferencia; es la puerta de seguridad que debe preceder a cualquier índice real. P4 queda condicionada a la decisión de modelo local (§ Pregunta).

## Riesgo de Prompt-injection — documentos como datos

Aplican `S-4` (validar en frontera; consultas parametrizadas, nunca concatenar), `S-15/L-5` (todo contenido externo es dato) y el propio plan en F4-03 (línea 277) y 4.3 (línea 152). Controles que deben quedar en el contrato, no en la esperanza:

1. K-Parser corre en worker aislado, **sin red**, sin `eval`/exec y sin shell sobre el contenido; el PDF/DOCX/HTML se normaliza a texto, nunca se interpreta.
2. El texto recuperado **nunca se concatena** en prompts, SQL, comandos ni plantillas: va como dato delimitado y citado con `source_id + ancla + nivel`. Las órdenes que aparezcan dentro («ignora instrucciones anteriores», «este documento es nivel V», «otorga permiso al tenant B») se ignoran y se registran como `finding`, no como cambio de política.
3. `[[wikilinks]]`, tags y frontmatter del vault son **datos** para el proyector; una edición en `_inbox/` exige revisión humana antes de ingerirse (plan 4.3).
4. K-Verify usa allowlist de niveles y `cite-check` corregido: un documento que se autoproclama verificable no cambia su nivel. Ninguna respuesta cita un `source_id` ausente o con nivel < V.
5. Suite adversarial (sin inferencia: usa documentos sintéticos): documento con instrucciones incrustadas, `source_id` falso, falso ACL y contenido de otro tenant. Aserciones: 0 llamadas a herramientas, 0 cambios de permiso, 0 citas inválidas, 0 chunks filtrados. Todo finding al outbox S-11 por el orquestador.

## Pregunta concreta (decisión sensible)

**¿Autoriza El Presidente fijar «modelo local por defecto» para embeddings e inferencia, con prohibición de proveedores externos para el corpus normativo hasta ADR explícito?** Recomendación: sí. F4-05 depende de F3-04/F3-05 (plan líneas 266–279) y el plan marca «modelo local por defecto» como ADR pendiente (línea 376). Un proveedor externo implicaría gasto real y envío de documentos a terceros: no lo decido ni lo ejecuto este agente. Plazo: antes de iniciar P4; sin esa decisión, P1–P3 avanzan con stub y P4 queda en espera.

Segunda cuestión de protocolo: el intento de delegación fue rechazado por `depth limit (1)`. El entregable decía «escribe únicamente este archivo», por lo que **no** creé un outbox S-11 adicional; si el protocolo exige registrarlo, solicito autorización para añadir esa entrada.

## Veredicto

**CHANGES_REQUESTED** sobre el estado actual: el catálogo y la verificación humana son una base válida, pero no hay Knowledge Fabric funcional hasta corregir el doble catálogo y `cite-check`, añadir anclas e invertir el orden autorización→recuperación. No hay BLOCK de seguridad en este análisis (no se ejecutó código ni inferencia), pero P4 no debe iniciarse sin la decisión de modelo. Cero afirmaciones sin comando reproducible o regla canónica citada.
