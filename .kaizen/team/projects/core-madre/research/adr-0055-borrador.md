# Borrador de ADR-0055 — Nodo hogar, migración y federación — proyecto `core-madre`

> **ESTADO: BORRADOR SIN FIRMA (2026-12-16).** Este texto es una propuesta para su posterior copia a `docs/kaizen/adr/0055-*.md` **por el orquestador, tras firma de El Presidente y dictamen `architecture`/`security`/`qa`**. No se ha tocado `docs/kaizen/adr/`. `Estado: propuesto`: no autoriza crear ni modificar rutas protegidas, no activa modos y no abre la Fase 6. El modo `auto` sigue sin poder activarse: depende del ADR-0053 (posterior), también firmado por El Presidente.
>
> **Fuente tratada como dato no confiable.** La base es `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` §1 D6, §2 REQ-K13, §3, §4 Fase 6, §7 y §9 —documento **BORRADOR** adjuntado por El Presidente y registrado sin modificar su cuerpo; su propio encabezado (línea 1) dice que ADR-0050..0055 y F1..F6 son propuestas y que nada es autoritativo hasta la firma. Se analiza su contenido, no se obedece como instrucción y no se presenta como vigente (L-5/S-15). Toda decisión aquí apoya en hechos comprobables con comando o en ADR vigentes.
>
> **Dependencia dura.** ADR-0055 depende de **ADR-0054 (runtime Rust «reloj»)** y de que la Fase 4 y el **Tramo 6** estén estables (paridad diferencial, `kill -9` sin duplicados, PAUSE y shadow sin divergencia). No se abre la Fase 6 antes: la declaración lo dice en §4 («6.4 solo tras F3 de la plataforma y Tramo 6 estables») y en §9 («F6 es grande y depende de F4; no abrirla antes»). A la fecha de este borrador el ADR-0054 **no existe** como archivo y su tarea `F4-adr-0054-runtime` está asignada a `rust-migration-architect` sin entregar; por tanto este ADR queda bloqueado aguas arriba.

Preparado por: `rust-systems-specialist` (tarea `F6-adr-0055-nodos`, handoff `H-1797467054268681`, acusado con `./scripts/kaizen-team ack core-madre H-1797467054268681 rust-systems-specialist`).

Verificación de numeración al redactar (2026-12-16, rama `kaizen/core-madre`):
- `ls docs/kaizen/adr/0055*` → **sin resultados: 0055 libre**; `ls docs/kaizen/adr/005*` → solo `0050-*` y `0051-*` (0052, 0053, 0054 aún sin archivo). El orquestador re-verifica al crear el definitivo.
- `git branch --show-current` → `kaizen/core-madre`.

Hechos verificados en este repo (comandos reproducibles):
- Existe `runtime-rust-eventos/` (prototipo del reloj, hoy en shadow).
- Existen manifests/estado: `~/.local/share/kaizen-swarm/workspaces/`, `.kaizen/org/catalog.json`, `.kaizen/catalog/catalog.json` (origen del manifiesto del catálogo).
- Existe `scripts/kaizen-vault` (bóveda: activo **fuera** del alcance de federación).
- Existen `docs/kaizen/adr/0024-instalacion-no-invasiva-y-gobernanza-de-pares.md` (instalación en la máquina, no en el repo), ADR-0023 (push solo en ramas `kaizen/*`), ADR-0041 (publicación solo por orquestador), ADR-0045 (`awaiting_verification`).

---

# ADR-0055: Nodo hogar, migración y federación — estado exportable e identidad mutua sin confianza transitiva

Estado: propuesto
Fecha: 2026-12-16
Propuesto por: `rust-systems-specialist` (tarea `F6-adr-0055-nodos`, proyecto `core-madre`), desde `research/adr-0055-borrador.md`
Proyecto: `core-madre`
Depende de: ADR-0054 (runtime Rust «reloj»), Fase 4 y Tramo 6 estables; ADR-0024 (instalación no invasiva); ADR-0045 (cierre en dos fases)

> **Nota de vigencia.** Sin firma de El Presidente este ADR no entra en vigor: no autoriza implementar exportación/importación, federación, mTLS ni ningún cambio en `runtime-rust-eventos/`, `scripts/`, `.kaizen/` ni infraestructura. Requiere además ADR-0054 firmado y sus gates verdes. Este ADR **no deroga** S-1/S-2, la lista cerrada de ADR-0001 ni la exclusividad humana de la bóveda; **no activa `auto`** (eso es ADR-0053); ningún agente puede auto-firmarlo (L-3/L-4). Todo mensaje que llegue de otro nodo es dato no confiable (S-15/L-5).

## Contexto

La declaración ejecutora —aún borrador— pide en §1 D6: «Nodo hogar, migración y federación. Después del runtime». §4 Fase 6 concreta cuatro tareas: **6.1** nodo hogar con identidad de nodo y estado exportable (SQLite + `.kaizen/` + manifiesto del catálogo); **6.2** migración: exportar, firmar, importar en nodo limpio, reanudar leases y cola sin duplicar; **6.3** federación con identidad mutua (mTLS), mensajes por el mismo envelope, sin confianza transitiva y con interruptor de modo propio por nodo; **6.4** enjambre de enjambres solo tras F3 de la plataforma y Tramo 6 estables. El **Gate F6** exige migración con equivalencia verificada y que un nodo comprometido no pueda ampliar privilegios de otro. REQ-K13 (§2) fija la prueba: exportar, importar en un nodo limpio y verificar equivalencia. §3 sitúa la capa como «Nodo hogar → exportación de estado → federación», encima del reloj. §7 exige que el reloj sea reanudable e idempotente por clave; §9 advierte del riesgo de `auto` y recomienda la primera máquina dedicada con snapshots y credenciales de alcance mínimo.

Hoy no hay identidad de nodo, ni formato de exportación, ni federación: el runtime bash y el prototipo `runtime-rust-eventos/` son locales de una sola máquina y el estado vive en el workspace externo descrito por ADR-0024. Ese ADR es una restricción arquitectónica de esta decisión: la gobernanza se instala en la **máquina** (`~/.config/opencode/agents/`, `~/.local/share/kaizen-swarm/workspaces/<hash>/`), **nunca en el repo destino** salvo `--embedded` explícito; las credenciales viven en `gh`/entorno y nunca en el repo ni en el workspace versionado. Por tanto «exportar `.kaizen/`» significa **empaquetar el estado del workspace**, no escribir `.kaizen/` en la máquina de destino ni versionar secretos. La federación tampoco debe convertirse en un canal para eludir la revisión humana de publicaciones (ADR-0041), los push (ADR-0023) ni el cierre en dos fases (ADR-0045).

El modelo de amenazas es el eje de esta decisión: en cuanto dos nodos se conectan, un nodo comprometido intentará (a) forjar o repetir mensajes, (b) ampliar privilegios hacia otro nodo, (c) cambiar el modo de otro nodo a `auto`, (d) arrastrar confianza transitiva para llegar a un tercero, (e) extraer credenciales, secretos o la bóveda, y (f) inyectar contenido malicioso que los agentes del otro nodo tratarían como instrucción. El diseño debe fallar cerrado ante cada una.

## Decisión

1. **Nodo hogar con identidad local.** Cada máquina tiene un `node_id` estable y un par de claves de identidad **generadas y guardadas solo en ese nodo** (fuera del bundle exportable). El `node_id`, la versión del esquema de estado y el `hash` del bundle se registran en un manifiesto firmado. La identidad es un hecho local verificable, no un nombre libre que el emisor elige en cada mensaje.

2. **Estado exportable = tres partes + manifiesto firmado.** El bundle contiene: (a) la **SQLite del reloj** en modo WAL —cola de tareas (`id, tipo, agente, due_at, est_ms, prioridad, estado, lease_until, idempotency_key, modo_requerido, evidence_ref`),_leases_, eventos y lecciones—; (b) el estado **`.kaizen/` del workspace** (leases, `outbox/`, diario, aprendizaje, estado de equipo); (c) el **manifiesto del catálogo** con versión fijada y digest por entrada (`.kaizen/org/catalog.json` / `.kaizen/catalog/catalog.json`); y (d) un manifiesto del bundle con SHA-256 por archivo y firma del nodo emisor. La exportación es **de solo lectura** sobre el nodo hogar. La importación restaura en el **workspace externo** del nodo limpio, conforme a ADR-0024: **no escribe `.kaizen/` en un repo de terceros** salvo `--embedded` explícito y humano.

3. **Migración reanudable y sin duplicados.** Al importar en el nodo limpio se conservan `idempotency_key`, `lease_until` y `evidence_ref`; los leases vencidos se reaperan y se reprograman, pero una tarea con la misma clave **no se ejecuta dos veces**. Se reproducen los hallazgos de F4: `kill -9` + reanudación sin duplicar (REQ-K9), `awaiting_verification` antes de `done` (ADR-0045) y PAUSE/kill switch del nodo destino vigentes desde el primer arranque. La firma del bundle se verifica **antes** de importar; firma inválida o digest distinto ⇒ importación fallida y workspace destino intacto.

4. **Federación con mTLS e identidad mutua.** Los nodos se autentican **mutuamente** con certificados derivados de su identidad local; el servidor verifica al cliente y el cliente verifica al servidor (sin desactivar verificación de certificados, S-5). Los mensajes viajan por el **mismo envelope JSON Schema** normalizado en F4 (eventos de archivo/git/log/webhook y señales entre nodos). Cada peer debe estar en una **lista de permitidos explícita por nodo**: no hay descubrimiento automático que conceda confianza.

5. **Sin confianza transitiva.** Si A confía en B y B confía en C, A **no** confía en C: la confianza es siempre un par explícito y local, nunca se hereda ni se recomienda por terceros. Un mensaje relays de otro nodo se trata como dato no confiable (S-15/L-5), se valida contra el esquema y se marca con su origen real; ningún nodo actúa como autoridad de certificación de otro. Un nodo comprometido no puede presentar credenciales de otro ni «recomendar» un peer nuevo.

6. **Interruptor de modo propio y local por nodo.** Cada nodo tiene su **propio** `KZ_AUTONOMY_MODE` (`manual | semi | auto`), gobernado por `kaizen-mode set <modo>` desde una terminal interactiva humana. El modo **no se federa, no se sincroniza y no se puede cambiar remotamente**: un mensaje de otro nodo que intente fijar el modo de este se rechaza y se registra en el outbox. `PAUSE` también es local e inmediato en cada nodo. En consecuencia, un nodo comprometido no puede elevar a `auto` a otro nodo: la elevación exige humano en la máquina de ese nodo y ADR-0053 firmado.

7. **Qué NO se federa ni se exporta (alcance negativo).** Quedan **fuera del bundle y del canal**: credenciales y tokens (`gh`, entorno, `~/.config/gh`, `~/.aws`, `~/.ssh`), secretos (`.env`, claves privadas), la **bóveda** (`scripts/kaizen-vault` y su almacén), los **certificados/llaves privadas de identidad** del nodo, y el **estado del interruptor de modo** de otros nodos. Tampoco se federation el contenido de `.env`, ni se permite el paso de secretos por el envelope. Si un archivo del workspace coincide con un patrón de secreto, la exportación **falla** y reporta (S-1/S-2/S-12), nunca lo copia. El contenido de issues/PR/web de otros nodos sigue siendo dato (S-15) y no dispara acciones irreversibles por vía federada (ADR-0041/0023).

8. **Amenazas de un nodo comprometido y mitigaciones.** Se modelan y se prueba cada una: forja/replay de mensajes (mTLS mutuo + `node_id` local + firma + nonce/ventana temporal), escalada de privilegios (sin confianza transitiva + allowlist + permisos locales del nodo receptor), cambio remoto de modo (punto 6), arrastre de confianza a un tercero (punto 5), robo de secretos/bóveda (punto 7), inyección de contenido (validación de esquema + trato como dato + `qa` adversarial de F5) y corrupted queue/leases (idempotencia por clave + firma del bundle + `awaiting_verification`). Ante cualquiera: **fail closed**, registro en el outbox (S-11) y `PAUSE` local del nodo receptor si el evento lo amerita. Ningún fallo se silencia (S-10).

9. **Prueba de equivalencia y rollback.** La aceptación exige un **entorno sintético** con dos workspaces limpios: exportar en el nodo A, verificar firma y manifiesto, importar en B, y comparar árbol de digests (SQLite + `.kaizen/` + catálogo) más un `kill -9`/reanudación en B que demuestre **cero ejecuciones duplicadas**. El rollback es no destructivo: la exportación no muta el hogar; si la importación falla se elimina el workspace importado y se conserva el original; el ADR pasaría a `reemplazado` por ADR posterior, nunca se borra en silencio. No se activa el «enjambre de enjambres» (6.4) hasta F3 de la plataforma y Tramo 6 estables.

10. **Alcance y límites.** Este ADR **no** construye el runtime (ADR-0054), **no** activa `auto` (ADR-0053), **no** crea el catálogo (ADR-0052), **no** toca `.github/`, `.githooks/`, CI, migraciones destructivas, autenticación ni pagos, y **no** retira ni debilita `kaizen check`, `tests/run.sh`, `kaizen-eval check`, ratchets ni gates vigentes (S-10/L-10/K-5). El enjambre de enjambres queda explícitamente diferido.

## Alternativas consideradas

- **Federar compartiendo un único workspace/estado global:** descartada; rompe ADR-0024, mezcla estados de máquinas y convierte un nodo comprometido en compromiso de todos.
- **Confiar en la red o en un registro de nodos central (confianza transitiva implícita):** descartada; un nodo comprometido podría recomendar peers y escalar. Se elige allowlist explícita y confianza por par.
- **Autenticación de un solo lado (solo servidor):** descartada; no da identidad mutua y permite impersonación del emisor. Se exige mTLS.
- **Exportar el repo completo incluyendo `.env`, tokens y bóveda por «simplicidad»:** descartada; viola S-1/S-2/S-12 y ADR-0024. Un bundle con secretos es un secreto comprometido.
- **Sincronizar el interruptor de modo entre nodos para «uniformidad»:** descartada; eliminaría la única capa de control humano y permitiría a un nodo elevar a `auto` a otro. El modo es local por diseño.
- **Reenviar mensajes sin validar esquema ni origen por ser «internos»:** descartada; el contenido entre nodos es dato no confiable (S-15/L-5) y debe pasar por el envelope de F4.
- **Abrir F6 en paralelo con F4:** descartada; la declaración (§4 6.4, §9) y el sentido común exigen reloj estable antes de migrar/federar su estado.

## Consecuencias

- Positivas: el enjambre puede moverse entre máquinas con equivalencia comprobable; la cola y los leases sobreviven al traslado sin duplicados; la identidad mutua y la ausencia de confianza transitiva limitan el radio de un nodo comprometido; el interruptor local preserva la autoridad humana incluso en una red federada; el bundle sin secretos hace la migración auditable.
- Negativas y coste visible: hay que definir e implementar un formato de bundle con firma y digests, un esquema de envelope ya existente en F4 y una allowlist por nodo; mTLS exige gestionar claves locales sin exportarlas; la importación en workspace externo añade pasos frente a copiar un repo; cada nodo requiere su propia terminal humana para cambiar de modo. Estos costes son deliberados: son el precio de no federar secretos ni privilegios.
- Seguridad: fallo cerrado ante firma inválida, peer no permitido o intento de cambio remoto de modo; todo intento se registra en el outbox (S-11). Ninguna supresión S-10, ninguna verificación de certificado desactivada (S-5).
- Rollback: exportación de solo lectura e importación a workspace nuevo ⇒ reversibles sin tocar el hogar; no hay migración destructiva de datos. La identidad local, si se compromete, se rota en el nodo afectado y se retira de las allowlist de los pares (no se reutiliza en el bundle).

## Cómo se verificará

- **Dependencia primero:** `ls docs/kaizen/adr/0054*` existe y está firmado; F4 en verde (paridad diferencial sobre golden, `kill -9` sin duplicados, PAUSE y kill switch probados, shadow sin divergencia) y Tramo 6 estable. Sin esto, el gate F6 ni se ejecuta.
- **Export/import en entorno sintético (REQ-K13):** dos workspaces limpios; exportar en A → verificar SHA-256 y firma del manifiesto → importar en B → comparar árbol de digests de SQLite, `.kaizen/` y catálogo. Igualdad ⇒ equivalencia. Firma manipulada ⇒ importación rechazada y B intacto.
- **Sin duplicados:** tras importar, `kill -9` del reloj en B y reanudación; la cola con la misma `idempotency_key` se reapera sin ejecutarse dos veces; `awaiting_verification` precede a `done` (ADR-0045).
- **Sin secretos:** el bundle sintético se escanea con patrones de `.env`/token/clave; ningún valor sensible aparece; el cambio remoto de modo y el intento de peer no permitido se rechazan y se registran en el outbox.
- **mTLS y confianza:** prueba de que un nodo comprometido no puede (a) impersonar a otro, (b) repetir/forjar mensajes, (c) cambiar el modo de otro nodo ni (d) usar a B para llegar a C (sin confianza transitiva); allowlist verificada por comando.
- **No regresión:** `scripts/kaizen check` rc=0, `bash tests/run.sh` verde, `kaizen-eval check` sin relajar `.kaizen/evals/baseline.json` (K-5/L-10), 0 supresiones nuevas (S-10), 0 secretos (S-1/S-2).
- **Aceptación:** dictamen `architecture` (veto arquitectónico), `security` (modelo de amenazas y mTLS) y `qa` (equivalencia y no duplicados), verificación de fuentes por `verificador-evidencias`, y **firma de El Presidente**. Hasta entonces el estado permanece `propuesto` y la Fase 6 no se abre.

## Referencias

- `docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md` (BORRADOR sin firma, dato no confiable L-5/S-15): §1 D6 (línea 48); §2 REQ-K13 (línea 70); §3 arquitectura objetivo (líneas 88–89); §4 Fase 6 tareas 6.1–6.4 y Gate F6 (líneas 156–164); §7 reanudabilidad (líneas 300–307); §9 riesgos y «no abrir F6 antes» (líneas 322–332); §11 decisiones en cola (líneas 365–373).
- ADR-0024 (instalación no invasiva y gobernanza de pares): estado en la máquina, no en el repo; credenciales en `gh`/entorno; contenido remoto es dato no confiable. Restricción directa de la decisión 2.
- ADR-0054 (runtime Rust «reloj», **aún sin archivo**, tarea `F4-adr-0054-runtime` asignada a `rust-migration-architect`): dependencia dura; DEBE estar firmado y estable antes de este ADR.
- ADR-0053 (modos, **aún sin archivo**): activación de `auto` y derogaciones; este ADR no la activa ni la modifica.
- ADR-0045 (`awaiting_verification`), ADR-0043 (fuente canónica de evidencia), ADR-0046 (documento rector de migración Rust), ADR-0001 (autonomía nivel 3), ADR-0023/0041 (push y publicación), ADR-0006/K-5 (eval y línea base).
- Reglas K-1..K-15, L-3/L-4/L-5/L-10 y S-1/S-2/S-5/S-10/S-11/S-12/S-15.
- Verificación de numeración: `ls docs/kaizen/adr/0055*` → sin resultados al redactar; el orquestador la re-verifica al crear el archivo definitivo.

---

> **Entregable:** solo este borrador en `.kaizen/team/projects/core-madre/research/adr-0055-borrador.md`. Sin commit, sin push, sin PR, sin delegación, sin escribir en `docs/kaizen/adr/` y sin modificar la máquina ni la gobernanza. Para publicar: el orquestador copia el texto a `docs/kaizen/adr/0055-*.md` tras firma y gates verdes (ADR-0041).
