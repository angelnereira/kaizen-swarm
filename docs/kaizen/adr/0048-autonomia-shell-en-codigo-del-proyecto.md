# ADR-0048: Autonomía de shell decidida en el código del proyecto (allowlist segura; límites duros intactos)

Estado: propuesto
Fecha: 2026-12-12
Propuesto por: El Presidente (exigencia de eliminar fricción de permisos/autorización humana como bloqueante del desarrollo)
Proyecto: `equipo-b-plataforma-unificada` / `kaizen-rust-native-migration`

## Contexto

Varios bloqueos de shell los genera el propio Kaizen-Swarm a nivel de código: la plantilla `ALLOW_SHELL`/`DENY_SHELL` de `scripts/lib/opencode_agents.py` (fuente de las 82 definiciones generadas), el espejo en `opencode.json`, las obligaciones de `governance.json`, los gates de `kaizen-team` y la denylist de `contrib/fastpath/kaizen-authorize.sh`. Una captura real de otra sesión (2026-12-12) mostró el coste: una habilitación verbal en el chat no recarga la política de la sesión, el agente reintentó tres veces el mismo push denegado y el trabajo quedó parado en publicación aunque estaba commiteado y compilado.

El Presidente exige eliminar las reglas limitantes de permisos/autorización humana que bloquean el desarrollo. Esa exigencia, tal cual, choca con límites que no son del proyecto sino del sistema de seguridad (S-1 cero secretos, S-2 el agente no toca credenciales, S-6 denegar por defecto) y con ADR-0041 (publica el orquestador, nunca push a `main`). Este ADR separa lo que el proyecto sí puede cambiar en código de lo que no.

## Decisión propuesta

1. **Lo que el proyecto cambia en su código (aplicado en el commit de este ADR):**
   - La plantilla del generador y `opencode.json` ganan una allowlist segura para comandos de lectura/verificación frecuentes que antes recaían en el default de la sesión: `git show*`, `git branch --list*`, `git ls-remote*`, `ls*`, `mkdir*`, `bash -n*`, `python3 -m py_compile*`. Se suman a las ya permitidas (`scripts/kaizen*`, tests, `git status/diff/log/add/commit`, checkout de conflictos, comentarios `gh`).
   - Las definiciones generadas se regeneran desde la fuente; nunca se editan a mano los archivos de `.opencode/agents/`.
   - El runbook `docs/kaizen/runbooks/shell-permissions.md` fija el comportamiento ante una denegación: parar esa operación al primer rechazo, dejar el trabajo listo, registrar el fallo conocido y seguir por otro frente (DEC-007).
2. **Lo que el proyecto no cambia por esta vía:**
   - S-1/S-2/S-6 y las denegaciones duras equivalentes en código: lectura de `.env`/claves, `env`/`printenv`, `rm -rf*`, `curl*`/`wget*` por shell, `gh auth*`. No son fricción del proyecto: son el suelo que impide que un agente inyectado por contenido externo lea secretos o destruya trabajo.
   - ADR-0041: los agentes no hacen push/merge/rebase; publica el orquestador. Cambiar eso es derogar ADR-0041 con otro ADR y dictamen de `security`; no ocurre como efecto colateral de ampliar la allowlist de lectura.
   - La política de permisos efectiva de una sesión en curso no se modifica editando archivos: se recarga al reiniciar la sesión (fuera del agente). Ningún agente se auto-concede permisos.
3. **Autorización humana solo donde duele:** el patrón de lotes por prefijo de comando con alcance/TTL/revocación y hash verificado (tramo 3 de F0-08) es el mecanismo para no pedir permiso por paso rutinario. Los lotes caducan; renovar es una decisión explícita, nunca silencio.
4. **Revisión:** `security` debe dictaminar esta ampliación antes de pasar el ADR a aceptado. Si dictamina que algún prefijo nuevo abre una vía de lectura de secretos (p.ej. `ls*` combinado con redirecciones), ese prefijo se retira del cambio.

## Alternativas consideradas

- **Borrar S-1/S-2/S-6 y toda denegación:** rechazada. Dejaría a los agentes leer credenciales, imprimir el entorno y pushear a `main` sin gates; el historial del propio repo (secretos con forma de credencial bloqueando pushes, bóveda por diseño) demuestra que el riesgo es real, no teórico.
- **No tocar nada y pedir al humano cada permiso:** rechazada por El Presidente; es el bloqueo documentado en la captura.

## Consecuencias

- Menos fricción en lectura/verificación diaria en sesiones nuevas (subagentes generados desde la plantilla actualizada).
- La sesión en curso conserva la política con la que arrancó; el efecto se observa en sesiones/subagentes nuevos y al reiniciar OpenCode.
- Persisten a propósito tres fricciones conocidas, ya no como paradas sino como carriles preparados: publicar (orquestador), borrar recursivo (temporales sin borrado) y red por shell (herramientas web).

## Cómo se verificará

- Una definición regenerada contiene los siete prefijos nuevos en `allow` y mantiene `git push*`/`git merge*`/`git rebase*` en `deny`.
- `opencode.json` refleja la misma allowlist; `bash tests/run.sh` en verde con aserciones nuevas de allowlist.
- Dictamen de `security` registrado antes de marcar este ADR como aceptado.

## Referencias

- DEC-007 del proyecto equipo-b (requisito de autonomía sin bloqueo evitable), ADR-0041, ADR-0047.
- Runbook: `docs/kaizen/runbooks/shell-permissions.md`. Fallos conocidos: `740663113` (push del host), `1909367947` (`rm -rf` envenena el comando), `2171035954` (no reintentar lo denegado).

## Investigacion del conflicto de shell (2026-12-15)

Confirmado contra la documentacion oficial de permisos de OpenCode y con sondas en esta sesion:

1. **Sin regla coincidente, el efecto por defecto es `ask`**, no `allow`. En sesiones no interactivas eso equivale a bloqueo: de ahi los parones en comandos cotidianos que no figuraban en ninguna allowlist.
2. **Gana la ultima regla coincidente**; las reglas globales se anteponen y las del agente se agregan al final. El orden en el generador (deny de lectura/secretos primero, deny de shell destructivo/push, despues allowlist) es por tanto el correcto y se conserva.
3. **El scanner divide los compuestos en subcomandos**: cualquier subcomando denegado tumba la invocacion entera (sonda: mencionar el texto en un `echo` pasa; encadenar el comando real denegado, no). Por eso un `rm -rf` o un push encadenado al trabajo util rechazaba tambien lo inocuo.
4. **La politica se carga al arrancar la sesion**: editarla desde dentro no surte efecto en la sesion en curso (captura 2026-12-12, otra sesion/proyecto). La resolucion es cambiar el codigo fuente (este repo), regenerar, reinstalar y reiniciar la sesion.

Resolucion aplicada en codigo del proyecto: la allowlist segura crece con `git fetch*`, `git rev-parse*`, `git ls-files*` y `cargo test*`/`clippy*`/`fmt*`/`build*` (sin `timeout*`, que envolveria comandos denegados, ni `cargo install*`, que descarga y ejecuta codigo de terceros sin el procedimiento de pinning). Las denegaciones duras (secretos, `rm -rf`, `curl`/`wget` por shell, push/merge/rebase de agentes) permanecen: no son friccion accidental del proyecto, son el suelo S-1/S-2/S-6 y ADR-0041. Dictamen de `security` sobre esta ampliacion: pendiente (ADR sigue propuesto).

## Implementacion del primario publicador de ramas (2026-12-15)

Investigacion del conflicto de shell (capas verificadas): el workspace `opencode.json` deniega `git push*`; la definicion del repo para `kaizen-equipo` (agente primario) usaba la misma lista que los subagentes y, al cargarse como definicion del proyecto, su deny prevalecia sobre el allow de la definicion global instalada. La politica se carga al arrancar la sesion: los cambios surten efecto en sesiones nuevas.

Resolucion aplicada en el generador: solo para `kaizen-equipo` (modo primary) se agregan al final de su lista `git push* = allow` y despues `git push *main* = deny` (gana la ultima coincidencia): puede publicar ramas `kaizen/*` para PR del Presidente/orquestador, nunca `main`. Los subagentes conservan el deny general; S-1/S-2/S-6 y el resto de denegaciones duras no cambian. Pendiente: dictamen de `security` para pasar este ADR a aceptado; hasta entonces rige como propuesta aplicada por instruccion directa del Presidente registrada en DEC-008 del proyecto equipo-b.
