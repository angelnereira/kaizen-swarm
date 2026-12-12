# ADR-0047: Autonomia operativa sin bloqueos de shell evitables (feedback continuo, escalado minimo)

Estado: propuesto
Fecha: 2026-12-12
Propuesto por: El Presidente (requisito de alto nivel, 2026-12-12) — registro DEC-007 del proyecto equipo-b
Proyecto: `equipo-b-plataforma-unificada`

## Contexto

El problema operativo mas repetido en esta comunidad no son los fallos de codigo: son los bloqueos de permisos de shell y la dependencia de interaccion humana para seguir (evidencia: push/merge denegados tras ADR-0041, comandos completos rechazados por contener `rm -rf`, delegacion a profundidad 2 rechazada por el host, cuota de proveedor agotada). Cada bloqueo detenia una linea de trabajo aunque existiera una via sancionada para continuar.

El Presidente exige que los agentes tengan capacidad y libertad para trabajar sin depender de decision humana continua, que aprendan a resolver sus propios bloqueos de shell, y que den feedback continuo de lo que hacen; las decisiones sensibles escalan, el resto no se detiene.

## Decision propuesta

1. **Autonomia por defecto:** todo trabajo rutinario dentro de lotes/allowlist vigentes (lectura, edicion en rutas propias, `scripts/kaizen*`, tests, `git add/commit` locales en ramas `kaizen/*`, evidencia, lecciones) se ejecuta sin pedir permiso ni esperar respuesta humana.
2. **Bloqueo de shell = aprendizaje obligatorio:** ante la primera denegacion, el agente (a) aplica el workaround sancionado si existe, (b) registra outbox S-11 + leccion con huella y fallo conocido consultable por `known guard`, y (c) continua con otros frentes en paralelo. A la segunda ocurrencia, el workaround se aplica de memoria sin escalar.
3. **Workarounds sancionados:** no encadenar `rm -rf` (rechaza el comando entero; usar `mktemp -d` sin borrar o `rm` de archivo unico); push/merge los prepara el agente y los ejecuta el orquestador/Presidente; red externa por herramientas web y `kaizen-org research`, no por `curl`/`wget`; secretos jamas por shell (`env`/`printenv` denegados se mantienen); profundidad agotada -> consolidar y reportar; cuota agotada -> registrar, un reintento por ciclo y sustitucion etiquetada.
4. **Escalado minimo (lista cerrada):** solo escalan a humano/orquestador: secretos y su rotacion, pagos y gasto, push/publicacion a `main` o produccion, cambios de gobernanza protegida fuera de lote/ADR vigente, borrado destructivo y decisiones legales/fiscales. Todo lo demas se decide en el equipo con evidencia y queda en memorial.
5. **Feedback continuo:** standup diario, blackboard solo con hechos verificados, handoff con ack e intencion, diario por iteracion y reporte al Presidente con estado/evidencia/impacto/decision requerida/plazo. El humano activa y verifica; no es un bucle de aprobacion por paso.
6. **Lotes como mecanismo de preautorizacion:** las autorizaciones repetidas se convierten en lotes por prefijo de comando con alcance, TTL corto y revocacion (patron ADR-0036 endurecido en el tramo 3 de F0-08), verificado por hash en cada uso. Un lote vigente nunca se "renueva por silencio" tras expirar.

## Alternativas consideradas

- **Eliminar toda denegacion de shell (incluidas `rm -rf`, push a main y lectura de secretos):** rechazada. Esas denegaciones no son burocracia: son S-1/S-2 (cero secretos), la proteccion de `main` de ADR-0041 y la prevencion de destruccion accidental. Quitarlas por chat derogaria controles que solo un ADR firmado fuera de banda (y aun asi no para secretos) podria tocar.
- **Mantener el comportamiento actual (bloqueo = parada y pregunta):** rechazada por El Presidente; es la causa raiz de la lentitud observada.

## Consecuencias

- Menos esperas humanas en el camino critico; los bloqueos dejan de ser sorpresas y se convierten en memoria ejecutable (guard + regresiones).
- El rol del humano se concentra en activar, verificar memoriales y ejecutar las pocas acciones de la lista cerrada.
- Exige disciplina: ningun workaround de esta ADR autoriza evadir una denegacion por via equivalente (transformar el comando, usar otra herramienta para lo mismo prohibido). Workaround sancionado = via prevista (orquestador, herramienta web, temp sin borrado), nunca la misma accion prohibida por otro canal.

## Como se verificara

- Dos bloqueos reales resueltos por memoria sin escalar (ej.: `rm -rf` en cadena y profundidad/cuota), con su leccion y su `guard` devolviendo el workaround.
- `scripts/kaizen-learn check` y `scripts/kaizen-eval check` sin regresion; suite en verde.
- Revision de `security` sobre esta ADR antes de pasarla a aceptada: cualquier ampliacion de allowlist (nuevos prefijos permitidos) se lista por comando y pasa por la tabla de verdad de F2-03.

## Referencias

- ADR-0001 (autonomia nivel 3 y lista "nunca sin humano"), ADR-0041 (publicacion solo por orquestador), ADR-0045 (cierre con evidencia), lote `equipo-b-f0-08`.
- Outbox: `equipo-b-push-host-permission-rejected.md`, `equipo-b-subagentes-free-limit.md`, `equipo-b-delegacion-profundidad-bloqueada-por-host.md`.
