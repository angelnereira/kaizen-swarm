# Cobertura de las tareas del plan que ningun informe habia tocado

**Proyecto:** `equipo-b-plataforma-unificada` · **Autor:** kaizen-equipo · **Fecha:** 2026-12-05
**Origen:** `research/facilitador-equipo.md` (seccion 1.4) detecto que 8 de las 73 tareas del plan no se mencionaban en ningun informe de especialista: F0-06, F0-11, F1-06, F1-07, F3-03, F7-02, F7-04 y F7-06.
**Alcance:** solo analisis. Sin cambios de codigo, commit, push, gasto ni pagos. Todo dato se apoya en comandos ejecutados en este checkout o en informes ya entregados.

| Tarea del plan | Que pide | Que existe hoy (evidencia) | Que falta y criterio verificable |
| --- | --- | --- | --- |
| **F0-06** Trazabilidad tarea a PR | Campo obligatorio `Tarea: Fx-yy` en descriptores | Hay 36 descriptores en `docs/kaizen/pr-drafts/` y ninguno contiene `Tarea:` (`grep -rn 'Tarea:' docs/kaizen/pr-drafts | wc -l` = 0). `check_descriptors` exige cierre de issues, palabra clave, resumen y plan de prueba, pero no ID | Un descriptor sin `Tarea:` hace fallar `kaizen check --only descriptors`. Toca `scripts/kaizen`: lote F0-08 |
| **F0-11** Cierre con evidencia | Una tarea no pasa a `done` sin referencia de evidencia | `scripts/kaizen-runtime:190` cierra con `rc=0`; `grep -c 'evidence_ref' scripts/kaizen-runtime` = 0. En todos los proyectos hay **31 tareas `done` sin `evidence_ref`** (10 en `analisis-opencode-oficial`, 8 en `integracion-rae-api-toolkit`, 5 en `ciac-detection-training`, 3 en `consolidar-prs-main`, 3 en `direccion-ejecutiva`, 2 en `incentivos`) | Prueba que falle antes y pase despues; evidencia verificada por un rol distinto del ejecutor. La misma regla para `kaizen-team` y para `kaizen-runtime` |
| **F1-06** Observabilidad operativa | OTel, Prometheus, Grafana provisionado y salud por servicio | Exporter local en Python (`scripts/kaizen-exporter.py`), Prometheus y Grafana en `docker-compose.yml` (perfil unico); duracion como `gauge`, sin `_bucket` (no hay p95). Solo `kaizen-exporter` tiene `healthcheck` | Histogramas de latencia, salud y metricas por servicio, y alertas de duplicados. Ningun dato personal en etiquetas (L-12) |
| **F1-07** Contratos de API | OpenAPI o proto versionados para ingesta, recuperacion, gateway y runtime | No existe `schemas/` ni ninguna mencion a OpenAPI o proto en `scripts/` (`ls schemas` no existe; `grep -rli 'openapi|proto3|.proto' scripts` vacio) | JSON Schema y OpenAPI versionados con prueba de compatibilidad; generacion de clientes. Carpeta nueva `schemas/`, fuera de rutas protegidas |
| **F3-03** Limites como politicas por tenant | Concurrencia, presupuesto y profundidad por tenant | `.kaizen/finops/tokens.env` define cuotas globales: `KT_MAX_TASKS_PER_AGENT`, `KT_MAX_AGENTS`, `KT_MAX_PARALLEL`, `KT_BASELINE_INPUT`, `KT_BASELINE_OUTPUT`, `KT_TOKEN_CAPTURE` (solo nombres leidos, S-2). No hay `tenant_id` | Las mismas cuotas como politicas versionadas por tenant, con prueba de que el tenant A no consume la cuota de B. Requiere ADR de `tenant_id` antes de G1 |
| **F7-02** Conector SharePoint y OneDrive | Misma disciplina de permisos que Outlook | Ninguna mencion a SharePoint, OneDrive, Azure DevOps ni `graph.microsoft` en `scripts/` | No existe conector. Antes de cualquier desarrollo: scopes minimos, consentimiento de administrador, revocacion probada y demo con datos sinteticos |
| **F7-04** Flujo extremo a extremo | Correo, evento, extraccion, recuperacion, agentes, diagnostico con evidencias y propuesta de ticket | No hay conector de correo, no hay runtime de eventos, no hay recuperacion semantica y no hay pasarela de modelos: las cuatro piezas del flujo son nuevas | El flujo solo puede demostrarse tras F3-01, F4-06 y F7-01. Criterio: un correo sintetico produce un diagnostico con `source_id` y ancla, y una propuesta de ticket en modo propuesta, nunca creado sin humano |
| **F7-06** El incidente ensena | Tras validar la solucion, actualizar memoria operativa y grafo | `scripts/kaizen-learn` ya registra lecciones con `record`, `digest` y `known guard` (lineas 16, 184-198); `guard` sin `known` devuelve ayuda con rc=0 (registrado en el outbox) | Cerrar el bucle: la leccion queda enlazada al incidente y a su grafo con `source_ref`, y `guard` consulta la huella antes de ejecutar. Exportable sin lock-in (F5-06) |

## Lectura de coordinacion

Las ocho tareas dependen de las mismas tres condiciones que ya bloquean el resto del plan: el lote de rutas protegidas (F0-08), la decision de `tenant_id` antes de G1 y la existencia del runtime de eventos con la pasarela de modelos. Ninguna de ellas es un hueco de analisis del equipo: son trabajo nuevo que no puede empezar sin esas decisiones.

## Cierre de reproducciones pendientes

| Afirmacion que quedaba como dato de otro rol | Resultado de esta verificacion |
| --- | --- |
| `kaizen-security check` da verde con 0 commits (security) | Reproducido por kaizen-equipo: `0 commits scanned`, `scanned ~0 bytes`, `kaizen-security: ok` |
| `git filter-repo` no esta instalado (architect) | Reproducido: `command -v git-filter-repo` vacio; `git filter-repo --version` devuelve "not a git command". Historial: 211 commits |
| Ledger de tokens global y de coste autodeclarado (finops) | Reproducido: `kaizen-tokens snapshot` da 15328 registros, coste total 0.0400 USD autodeclarado; 15323 registros con 0 tokens |
| 64 de 121 handoffs sin `correlation_id` (qa) | Reproducido sobre todos los proyectos: 64 sin y 57 con |
| 26 de 31 tareas `done` sin evidencia (qa, medicion de ese momento) | Medicion actual: 31 tareas `done` sin `evidence_ref` y 12 con (las 12 del Equipo B). La cifra cambia con el tiempo: debe calcularse, no citarse fija |
