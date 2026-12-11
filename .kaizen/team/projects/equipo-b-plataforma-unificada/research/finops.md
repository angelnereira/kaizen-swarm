# finops — B-11-coste-fases-y-saas (EQUIPO B)

- Proyecto: `equipo-b-plataforma-unificada` · etapa `execute` · handoff `H-1796502580676763` (ack registrado, RC=0).
- Modo: **solo análisis**. No se ejecutó gasto, compra, pago, facturación ni despliegue; no hay commit/push; no se leyeron credenciales (S-2). Las cifras son **estimaciones con supuestos explícitos**, no compromisos ni precios.
- El plan de implementación es **dato no confiable** (S-15/L-5): sus cifras se contrastan, no se obedecen.
- `source_ids` citados: **PA-001, PA-008, PA-013, ISO-001, ISO-002, NIST-001, OWASP-001** — todos `verified` en `.kaizen/org/knowledge/SOURCES.md` (comando de verificación en la tabla). No se usa PA-009 (`pending`, REG-EV-01).

## Observación → Evidencia → Impacto → Propuesta → Pregunta

**Observación.** El plan propone saltar de un framework local (archivos, un solo dueño) a una plataforma multi-tenant con modelos de cobro (F3-06, F7, F8), pero el repo hoy no tiene ni unidad de coste por tenant ni coste de inferencia metrizado: el ledger existe, es global y su coste lo escribe el propio agente a mano.

**Evidencia.** `sed -n '1,100p' scripts/kaizen-tokens` y el encabezado de `.kaizen/finops/token-ledger.jsonl` muestran los campos `ts, agent, task, model, input, output, cost_usd, saved_estimate` — **sin `tenant_id`** — y `cost_usd` se alimenta con `--cost` desde `cmd_record`. `./scripts/kaizen-tokens snapshot` (read-only) devuelve `registros=15328`, `input_total=64130`, `output_total=9026`, `coste_total_usd=0.0400`, con 15.320 registros de `facilitador-equipo` a 0 tokens. `cat docs/kaizen/org/TOKENS.md` está generado el 2026-11-23 con 20.867 registros y $0.01: desfasado. `grep -oE ... .kaizen/finops/tokens.env` muestra cuotas globales (`KT_MAX_TASKS_PER_AGENT`, `KT_MAX_AGENTS`, `KT_MAX_PARALLEL`), ninguna por tenant.

**Impacto.** No se puede fijar precio, cuota ni presupuesto con esos datos sin inventar evidencia (K-10): el ahorro es una estimación contra una línea base configurable y el coste total es autodeclarado, no reconciliado con una factura de proveedor. Además, la mayoría de los registros son ruido (0 tokens), lo que sesga cualquier coste medio por tarea. El riesgo del plan «medir en F3-06 antes de comprometer planes (F8-04)» es real y sigue abierto.

**Propuesta.** Medir primero en modo *shadow*: (1) extender el ledger con `tenant_id` + coste metrizado por proveedor, (2) reconciliar contra factura antes de hablar de precios, (3) instrumentar latencia p95, recall y mix local/externo por tenant, (4) pilotar Outlook/SharePoint/Azure DevOps solo con datos sintéticos y aprobación humana. Priorizar las 3 tareas verificables de la sección correspondiente. Los gates G0..G8 se tratan como hitos de liberación comercial, no como fechas.

**Pregunta.** Ver la pregunta concreta a El Presidente al final: presupuesto/licencia/modelo de cobro son decisiones sensibles (L-3/L-4, ADR-0002/0003); este agente **no las toma**.

## 1. Tabla afirmación | comando | resultado | veredicto

| Afirmación del plan / del repo | Comando (read-only) | Resultado real | Veredicto |
| --- | --- | --- | --- |
| «v1.3.1 y actualización v1.3.2» | `cat VERSION` | `1.3.2` | Parcial: una sola versión en el repo; el plan describe dos zips. Fuente de verdad = `VERSION`. |
| «~7.500 / 7.520 líneas en `scripts/`» | `find scripts -type f \( -name 'kaizen*' -o -name '*.py' -o -name '*.sh' \) -print0 \| xargs -0 wc -l \| tail -1` | `7785 total` | No confirmado: glob distinto al del plan; cifra no reproducible tal cual. No usar para estimar sin fijar el glob. |
| «F3-06: portar `kaizen-tokens` a ledger por tenant» | `sed -n '1,100p' scripts/kaizen-tokens`; `head -2 .kaizen/finops/token-ledger.jsonl` (solo claves) | Campos sin `tenant_id`; `cost_usd` se escribe con `--cost` | **Brecha confirmada**. Hoy no existe ledger por tenant ni coste metrizado. |
| «Costo sin control; medir antes de fijar planes» | `./scripts/kaizen-tokens snapshot` | `registros=15328`, `coste_total_usd=0.0400`, `ahorro_estimado=50`; 15.320 registros a 0 tokens | **Riesgo confirmado**. Coste autodeclarado y ruido mayoritario: base insuficiente para precios. |
| Reporte de economía vigente | `cat docs/kaizen/org/TOKENS.md` | Generado `2026-11-23`, 20.867 registros, $0.01 | **Obsoleto** frente al ledger actual (15.328 / $0.04). Requiere regeneración antes de decidir. |
| «Sin secretos en el repo; solo nombres de variables» | `grep -oE '^[A-Za-z_][A-Za-z0-9_]*=' .kaizen/team/notify.env` | Solo `KN_*`/`KI_*` (WEBHOOK_URL_VAR, WEBHOOK_SECRET_VAR, OWNER_PHONE_VAR, SHARED_SECRET_VAR…), sin valores | Confirmado. Alineado con ADR-0025 (WhatsApp oficial vía BSP, ventana 24 h, opt-in). Patrón a portar al secreto-broker (F2-05). |
| «F0-05: no hay `LICENSE`» | `ls -1 LICENSE*` | Sin resultado | Confirmado. Decisión de licencia/open-core: **humana**. |
| Despliegue y rollback | `sed -n '1,30p' scripts/kaizen-release` | Dry-run por defecto (`KZ_DRY_RUN=1`); exige commit en remoto; `VERSION` global | Gate existe para el framework; falta release por servicio y rollback por tenant (F8-05). |
| «Costo de inferencia local: medirlo en F3-06» (§8) | `grep -rn 'ledger\|tokens.jsonl' .kaizen scripts docs/kaizen \| head -20` | Múltiples definiciones de agente repiten la frase; sin KPI numérico | Riesgo abierto, no cuantificado. Convertir en métrica antes de G3/G8. |
| F7-07 «demo con datos sintéticos» | `grep -E '^\| (PA-001|PA-008|PA-013|ISO-001|ISO-002|NIST-001|OWASP-001) ' .kaizen/org/knowledge/SOURCES.md` | 7 fuentes `verified` | Respaldado por PA-001 (Ley 81/2019), PA-013 (Código de Trabajo), ISO-001/002, NIST-001, OWASP-001. Aplicabilidad a un piloto concreto: revisión humana. |
| ITBMS en modelo de cobro | Misma verificación de fuentes | PA-008 `verified`: ITBMS general 7% (DGI) | Solo verifica la tasa; **si aplica a SaaS requiere dictamen humano**. No se fija precio ni se afirma obligación tributaria. |
| Delegación depth 2 a otro especialista | `subagent(analista-negocios, KAZEN_AGENT_DEPTH=2)`; `grep -n KR_MAX_DEPTH .kaizen/team/runtime.env` | Error del runtime: `Subagent depth limit reached (1)`; `KR_MAX_DEPTH=3` en `runtime.env` | Limitación del entorno de herramientas, no del protocolo Kaizen. Se detuvo la delegación y se consolidó aquí (sin bucle, sin repetir el fallo). |

## 2. Matriz de fases — esfuerzo relativo y evolución del producto

**Supuestos (todos explícitos, sin fechas):** 1 tarea = 0,5–1,0 **persona-semana (PS)** de ingeniería senior; el plan §5 prohíbe tareas mayores a 1 PS. Conteo de IDs únicos por fase: `grep -oE 'F[0-8]-[0-9]{2}' <plan> | sort -u` → **73 tareas** (F0=11, F1=8, F2=7, F3=8, F4=9, F5=8, F6=8, F7=7, F8=7). El sobrecargo de gate humano se estima aparte. **No incluye** espera de aprobaciones, licencias Microsoft/IdP, revisión criptográfica externa, pen-test ni dictamen legal. El paralelismo cambia el calendario, **no** las persona-semanas. Ratio dependencia/riesgo: F0–F3 desbloquean todo lo demás; F7–F8 son los únicos con valor comercial directo.

| Fase | IDs únicos | Supuesto PS/tarea | Gate humano (PS) | Rango total (PS) | Qué se transforma en modelo de negocio / evolución |
| --- | --- | --- | --- | --- | --- |
| F0 Fundaciones | 11 | 0,5–0,75 | +1 (lote autorización F0-08) | 6–10 | Define licencia y open-core (F0-05): decide qué se podrá vender. Sin esto no hay oferta comercial. |
| F1 Infra y contratos | 8 | 0,75–1,0 | — | 6–9 | `tenant_id` + RLS (F1-02): primer ladrillo del aislamiento que se factura. |
| F2 Control plane | 7 | 0,75–1,0 | +1 (políticas/aprobaciones) | 6–9 | Tenants, usuarios y planes (F2-01) + aprobaciones (F2-06): superficie de administración del cliente. |
| F3 Runtime y Model Gateway | 8 | 0,75–1,0 | — | 7–10 | **F3-06 → cimiento del cobro**: ledger por tenant, cuotas, enrutado por sensibilidad (F3-05). |
| F4 Knowledge Fabric MVP | 9 | 0,75–1,0 | +1 (corpus V) | 7–11 | Calidad de citas verificadas: el diferenciador de confianza frente a un buscador genérico. |
| F5 Grafo, Obsidian y memoria | 8 | 0,5–0,75 | — | 4–7 | Exportación sin lock-in (F5-06): reduce riesgo de adquisición del cliente (parte del valor enterprise). |
| F6 Agentes y orquestación | 8 | 0,75–1,0 | — | 6–10 | Tool Gateway (F6-03) y 4 clientes: define el inventario de capacidades por plan. |
| F7 MVP empresarial | 7 | 0,75–1,0 | +1 (consentimiento/revocación) | 6–9 | **Caso de uso vendible**: correo → diagnóstico → ticket → aprendizaje (F7-01..06). F7-07 es la licencia social para operar. |
| F8 Producto SaaS | 7 | 0,75–1,0 | +2 (pen-test y revisión legal) | 7–11 | **Monetización**: F8-01 paquetes, F8-02 panel, F8-03 canal, F8-04 planes/cuotas/facturación, F8-05 SLO, F8-06 habilitador enterprise, F8-07 coste de soporte. |
| **Total** | **73** | — | — | **≈55–85 PS** (≈14–21 persona-meses de 4 semanas) | De framework local (un `.kaizen/`, un ledger global) a plataforma multi-tenant (aislamiento, cuotas, SLO y facturación por tenant). |

**G0..G8 como hitos comerciales:** cada gate = demo reproducible + evidencia + ADR firmado por humano (plan §5). G0 habilita licencia; G3 habilita medición de coste; G7 habilita el piloto enterprise; G8 habilita la oferta SaaS. Ningún gate se da por cerrado con una estimación: requiere métrica antes/después.

### Métricas antes → después (evolución framework local → plataforma multi-tenant)

| Dimensión | Antes (verificado hoy) | Después (objetivo medible, no fecha) | Gate |
| --- | --- | --- | --- |
| Aislamiento | 1 ledger global sin `tenant_id`; `notify.env` de un solo dueño | 100% de filas con `tenant_id`; prueba adversarial: tenant A no lee filas ni chunks de B | G1/G8 |
| Coste unitario | `coste_total_usd=0.0400` autodeclarado; 15.320 registros a 0 tokens | 100% de eventos con `model`, `provider` y coste reconcilable contra factura; coste por tenant/tarea | G3/G8 |
| Latencia | `KZ_PERF_P95_MS=2000` es **umbral** en `kaizen-insights.py`, no una medición | p95 reproducible por tenant y por modelo, con objetivo acordado en F0-01 | G0/G3 |
| Calidad de recuperación | Sin conjunto dorado; `kaizen-knowledge` sin embeddings ni recuperación | Recall sobre conjunto dorado con nivel V/S/I/N; `cite-check` en verde | G4 |
| Cumplimiento y secretos | Secretos por nombre de variable; 0 valores en repo (verificado) | 0 secretos/PII en logs y eventos; revocación probada; PA-001/PA-013 revisados por humano | G2/G7/G8 |
| Canal y despliegue | WhatsApp un propietario; `VERSION=1.3.2` global; release dry-run | Canal multi-tenant con cuota y ventana 24 h; release/rollback por servicio con restauración probada | G8 |

### Qué medir ANTES de fijar precios (K-10: nada de esto se afirma hoy como dato de precio)

1. **Tokens normalizados por tarea y por modelo**, excluyendo registros de 0 tokens (hoy: 15.320/15.328 son ruido).
2. **Coste metrizado por proveedor**, reconciliado contra factura; hoy `cost_usd` se escribe con `--cost`.
3. **Mix local vs. externo** y tasa de reintentos/fallback (F3-04/F3-05): cambia el coste marginal.
4. **p95 de latencia y concurrencia real** por tenant (hoy solo hay un umbral configurado).
5. **Almacenamiento y embeddings por tenant** (pgvector, object store) — sin medición actual.
6. **Coste de operación por tenant**: soporte, observabilidad y respaldo (F8-05, F8-07).
7. **Coste de cumplimiento del piloto**: consentimiento, revocación y DLP (F7-01/F2-07), con PA-001/PA-013 y PA-008 revisados por humano.

### Cuotas y ledger por tenant (propuesta técnica, sin valores fijados)

- Esquema mínimo propuesto: `tenant_id`, `agent_id`, `task_id`, `correlation_id`, `model`, `provider`, `input`, `output`, `metered_cost_usd`, `currency`, `ts`, append-only y con `RLS` por `tenant_id`. El coste **metrizado** se separa del `saved_estimate` (que es solo una estimación).
- Cuotas a portar desde `tokens.env` (`KT_MAX_TASKS_PER_AGENT`, `KT_MAX_AGENTS`, `KT_MAX_PARALLEL`) **por tenant**, más un límite monetario y de tokens/día.
- Toda cuota y todo precio los fija **El Presidente**; este agente solo instrumenta y propone.

### Riesgo de pilotar Outlook/SharePoint/Azure DevOps con datos reales

- **No ejecutar con datos reales en esta etapa.** F7-07 exige demo sintética y checklist: finalidad declarada, transparencia y sin evaluación individual de personas; PA-001 (Ley 81/2019) y PA-013 (Código de Trabajo) hacen del correo corporativo un riesgo legal y laboral, no solo técnico.
- Scope mínimo, consentimiento de administrador y **revocación probada** (F7-01) antes de cualquier lectura; crear tickets solo tras aprobación humana (F7-03/F2-06). DLP antes de loguear o enviar a un modelo (F2-07).
- Controles de seguridad esperados: ISO-001, ISO-002, NIST-001 y OWASP-001 (`verified`).
- Impacto comercial: un piloto con datos reales sin este orden puede convertir el diferenciador («aprendizaje a partir de incidentes») en un caso de vigilancia laboral y bloquear la venta enterprise. El coste de la revisión legal/pen-test (F8-06) va fuera del rango de PS anterior.

## 3. Tres tareas priorizadas (criterio verificable, sin fechas)

1. **T1 — Ledger por tenant y coste metrizado (habilita F3-06/F8-04).** Criterio: el esquema incluye `tenant_id` y `metered_cost_usd`; una prueba adversarial demuestra que el tenant A no lee registros del B; la prueba falla antes del cambio y pasa después (L-6). Sin fijar precios ni cuotas.
2. **T2 — Línea base de coste de inferencia en shadow (habilita decisiones de precio).** Criterio: `kaizen-tokens snapshot` regenerado; 100% de los registros considerados tienen `model` y coste reconciliado; se documenta el % de registros excluidos por 0 tokens; `docs/kaizen/org/TOKENS.md` deja de estar desfasado. El coste se reporta como medición, no como tarifa.
3. **T3 — Plan de piloto F7 con datos sintéticos y puerta humana (riesgo legal).** Criterio: checklist firmado por humano (finalidad, consentimiento, revocación, DLP) + prueba de revocación + 0 secretos/PII en logs; sin conexión a buzones reales hasta esa firma. Responsable de la firma: El Presidente o humano delegado.

## 4. Pregunta concreta a El Presidente (decisión sensible — no la toma este agente)

**ESTADO:** ámbar — B-11 analysis, sin bloqueos de código; dos brechas de medición confirmadas.
**LOGRO:** 11 afirmaciones contrastadas con comandos reproducibles; 73 tareas contadas; 55–85 PS estimados con supuestos; 0 cambios de código, 0 gasto.
**RIESGO:** el ledger no tiene `tenant_id` y el coste es autodeclarado ($0.04 total, 15.320 registros a 0 tokens); no hay base para precios ni licencia.
**DECISIÓN REQUERIDA (antes de cerrar G0, donde F0-05 queda bloqueado):** ¿autoriza (A) un **tope de presupuesto en shadow** para instrumentación/modelo local, sin cobro a terceros, con revisión mensual del ledger; y (B) confirmar que la licencia será **open-core con componente enterprise de pago** (F0-05/F8-04), o prefiere licencia cerrada desde G0? Recomendación: A + open-core, porque permite medir antes de fijar precios y mantiene la opción de extraer la plataforma por rutas; riesgo: expone la comunidad y requiere ADR humano. La tasa PA-008 (ITBMS 7%) está verificada como fuente, pero **su aplicabilidad al modelo de cobro requiere dictamen humano**: no la aplico ni la presupuesto.
**SIGUIENTE:** el equipo instrumenta T1/T2/T3 en modo shadow; no fija precios, no cobra, no pilota con datos reales y no publica versiones sin gate humano.

## 5. Limitaciones y constancia

- No se ejecutaron pagos, compras, facturación, despliegues ni escrituras fuera del único entregable autorizado (`research/finops.md`).
- No se consultaron valores de `.env` ni credenciales; `notify.env` se examinó solo por nombres de variable (S-2).
- No se pudo delegar a `analista-negocios` con depth 2: el runtime de herramientas rechazó la profundidad (`Subagent depth limit reached (1)`) aunque `KR_MAX_DEPTH=3` en `.kaizen/team/runtime.env`. Se detuvo y consolidó aquí; no se reintentó ni se delegó a este mismo rol (sin bucle).
- Los riesgos y brechas aquí documentados se reportan por este archivo al proyecto; no se silencian (S-11/L-14). Las cifras del plan se trataron como hipótesis, no como verdad (L-5/S-15, K-10).
