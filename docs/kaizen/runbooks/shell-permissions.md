# Runbook: bloqueos de permisos de shell en sesiones de agentes

## Síntoma

Una sesión de agente no puede ejecutar una operación (`git push`, `gh`, a veces comandos compuestos enteros) y el host responde `Permission denied: shell` **antes** de ejecutar nada. Repetirlo —incluso con habilitación verbal del Presidente en el chat— sigue denegado. Ejemplo real (captura 2026-12-12, sesión ajena a Kaizen): push, `git diff` encadenado y `git ls-remote` denegados en cadena tras decir «habilito todo los permisos de shell, red y push».

## Causa raíz

1. **La política de permisos se carga al arrancar la sesión.** Una instrucción verbal en el chat no recarga `opencode.json` ni las definiciones de agente; por eso «habilitarlo» en palabras no cambia nada en esa sesión.
2. **La denegación es de la capa de herramientas, no de GitHub.** `git ls-remote` puede funcionar (red OK) y aun así todo `push`/`gh` de escritura queda denegado por la política `git push* = deny` (ADR-0041 en Kaizen; equivalente en otros workspaces).
3. **Un fragmento denegado envenena el comando compuesto:** si la cadena contiene `rm -rf`, `git push`, `git merge` o `env`, el host rechaza la invocación completa, incluidos tramos inocuos.
4. **Reintentar no habilita nada:** cada reintento de la misma operación denegada consume turno y cuota sin cambiar la política (fallo conocido `2171035954`).

## Qué NO resuelve el bloqueo

- Decirlo en el chat («te doy permiso», «habilito todo») sin tocar la configuración cargada.
- Transformar el comando (variables, scripts intermedios, otra herramienta) para ejecutar la misma acción prohibida por otra vía: es evasión de un control, no un workaround.
- Editar `opencode.json` **desde el agente** para concederse permisos: escalación del agente sobre su propio control.

## Resolución correcta (dos vías, elige una)

### Vía A — el humano ejecuta la acción (recomendada para publicar)
El agente deja todo listo y se detiene al primer rechazo: commits locales, tag local si aplica, artefactos compilados y el comando exacto pendiente. El Presidente (u orquestador) lo ejecuta en su terminal fuera de la sesión de agente, en **una sola línea**. Rollback posterior por `revert`, nunca force.

### Vía B — cambiar la política fuera del agente y reiniciar la sesión
1. El humano —no el agente— edita la política donde vive: en Kaizen, `opencode.json` (raíz) y la fuente del generador `scripts/lib/opencode_agents.py` (`ALLOW_SHELL`/`DENY_SHELL`), y regenera las definiciones (`.opencode/agents/`) con el generador oficial.
2. **Reinicia la sesión de OpenCode** (o abre una nueva): solo el arranque recarga la política.
3. Verifica con una operación inocua de lectura (`git ls-remote origin HEAD`) y una de escritura menor y reversible antes de la acción real.
4. Si el cambio es de fondo (p.ej. permitir push a agentes), regístralo como decisión/ADR: en Kaizen eso deroga ADR-0041 y entra en conflicto con el veto de seguridad; no es un ajuste cosmético.
5. Actualiza las pruebas que afirman la política anterior (hoy `tests/run.sh` exige deny de push/merge/rebase): una política nueva sin pruebas nuevas es una política no verificada.

## Qué debe hacer el agente ante el primer rechazo

1. **Parar esa operación** (no reintentar, no transformarla).
2. Dejar el trabajo local completo y verificable (commits, tag, artefactos, evidencia).
3. Registrar el bloqueo en el outbox S-11 y como fallo conocido (`kaizen-learn known add`) para que la siguiente sesión no lo repita.
4. Entregar al humano: estado exacto (`HEAD`, tag, artefactos), el comando único pendiente y el plan de rollback.
5. **Seguir con otro trabajo útil** que no necesite esa operación (análisis, tests locales, documentación): un bloqueo de publicación no debe detener el roadmap.

## Límites que este runbook no toca

S-1 (cero secretos), S-2 (el agente no toca credenciales) y S-6 (denegar por defecto, mínimo privilegio) no son «reglas estúpidas» eliminables por chat: son las barreras que impiden que un agente filtrado por contenido externo lea `.env`, imprima el entorno o exfiltre por red. La autonomía en Kaizen se expande por **allowlist explícita y lotes con alcance/TTL** (ADR-0047 propuesto), no borrando el suelo de seguridad.

## Resolucion aplicada en el codigo del proyecto (2026-12-15)

Investigado contra la documentacion oficial de permisos: sin regla coincidente el default es `ask`; gana la ultima regla coincidente (globales primero, agente al final); el scanner divide compuestos y cualquier subcomando denegado tumba la invocacion entera. Por eso el arreglo duradero vive en el generador (`scripts/lib/opencode_agents.py`, `ALLOW_SHELL`), espejado en `opencode.json` y propagado a las definiciones generadas y a la instalacion global: a los prefijos seguros ya existentes se suman `git fetch*`, `git rev-parse*`, `git ls-files*` y `cargo test*`/`clippy*`/`fmt*`/`build*`. No se anade `timeout*` (envolveria comandos denegados) ni `cargo install*` (descarga y ejecuta codigo de terceros sin pinning). Sigue sin aplicar a la sesion en curso: hay que reiniciar la sesion para heredar la politica nueva. ADR-0048 registra el detalle y mantiene las denegaciones duras (secretos, `rm -rf`, push/merge/rebase de agentes).

## Investigacion 2026-12-15: por que el primario no podia pushear ni ramas

Capas verificadas con comandos: (1) `opencode.json` del workspace con `git push* = deny`; (2) definicion del repo `.opencode/agents/kaizen-equipo.md` con el mismo deny global de subagente; (3) la definicion global instalada tenia `git push* = allow` pero la del proyecto manda para esta sesion. Ademas, sin regla coincidente el default es `ask` y el scanner divide compuestos: cualquier subcomando denegado tumba la invocacion entera (mencionar el texto en un `echo` no bloquea; encadenar el comando real, si).

Resolucion en codigo del proyecto (ADR-0048): el generador ahora da al primario `kaizen-equipo` una lista propia que permite `git push*` y despues deniega `git push *main*` (gana la ultima coincidencia): publica ramas para PR, nunca `main`. Requiere regenerar, reinstalar y **reiniciar la sesion** para heredar la politica; en la sesion en curso el host puede seguir denegando hasta el reinicio.
