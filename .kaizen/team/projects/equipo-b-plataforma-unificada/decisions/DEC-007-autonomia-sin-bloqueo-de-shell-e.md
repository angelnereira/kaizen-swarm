decision_id: DEC-007
topic: autonomia-sin-bloqueo-de-shell-evit
source_ids: ["PA-001", "ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-12T09:57:13Z
status: verified
human_owner: El Presidente
---

# Decisión: autonomia-sin-bloqueo-de-shell-evit

## Evidencia
- Fuentes verificadas: 4
- Fuentes rechazadas: ninguna

## Opciones y decisión
**Requisito de alto nivel exigido por El Presidente el 2026-12-12:** los agentes deben tener capacidad y libertad para trabajar sin depender de interaccion humana continua; no debe haber bloqueos de shell evitables; si aparece un bloqueo de permisos, el agente debe aprender a resolverlo (workaround sancionado, memoria del fallo) en vez de detenerse a esperar; el humano activa, recibe feedback continuo de lo que se hace y las decisiones sensibles, y el sistema sigue sin pedir permiso por cada paso rutinario.

## Alcance decidido (con limites duros no derogables por chat)
- **Autonomia plena por defecto** para todo el trabajo rutinario dentro del lote y las allowlists vigentes: leer, editar en rutas propias, ejecutar scripts kaizen-*, tests, git add/commit locales en ramas kaizen/*, generar evidencia, registrar lecciones y seguir con el siguiente tramo sin esperar respuesta humana.
- **Bloqueo de shell = evento de aprendizaje, no parada:** primer bloqueo -> workaround sancionado documentado (abajo) + registro outbox S-11 + leccion/known-failure; segunda ocurrencia -> aplicar el workaround de memoria sin preguntar; el trabajo paralelo continua en otros frentes.
- **Feedback continuo sin pedir permiso:** standups, blackboard, handoffs con ack y diario por iteracion. Las decisiones escalan solo en la lista cerrada de abajo.
- **Limites que este requisito NO elimina** (reglas de seguridad del sistema, ADR-0001 L-3 y S-1/S-2/S-6): secretos y credenciales (nunca via shell ni chat), borrado recursivo destructivo, pagos/gasto, push directo a main sin gates ni publicacion por agentes fuera del orquestador, cambios de gobernanza protegida fuera de lote/ADR, y dictamenes legales/fiscales. Para esos casos el agente prepara todo y deja la accion exacta lista para el ejecutor humano/orquestador, sin bloquear el resto del roadmap.

## Workarounds sancionados (memoria operativa)
- `rm -rf` en cualquier parte de un comando -> el host rechaza el comando COMPLETO. Solucion: separar comandos, usar `mktemp -d` y no borrar (limpieza del SO), o `rm` de un archivo concreto.
- `git merge*`/`git push*` denegados al agente -> preparar rama + descriptor + evidencia verificada; el push/fusion lo ejecuta el orquestador o El Presidente. El agente sigue con otros tramos en paralelo.
- `curl`/`wget`/`env`/`printenv` denegados -> herramientas de lectura web del entorno (webfetch/websearch, kaizen-org research) y configuracion por nombre de variable, nunca valores.
- Profundidad de delegacion agotada (host depth=1) -> consolidar en el rol actual y reportar; no reintentar en bucle.
- Cuota de proveedor agotada -> registrar outbox, reintentar una vez en el ciclo siguiente o sustituir con etiqueta explicita; seguir con otros frentes.

## Incertidumbre y escalado
Este requisito modifica la practica (no el texto) de ADR-0001: la lista "nunca sin humano" de L-3 se interpreta en su minimo duro (secretos, pagos, destruccion, publicacion a produccion/main, gobernanza protegida) y todo lo demas queda preautorizado por lotes con alcance/TTL y allowlists. La derogacion formal de cualquier limite duro exigiria ADR nuevo firmado fuera de este canal y aun asi no puede autorizar exponer secretos (S-1/S-2). Fuentes verificadas citadas solo como marco (proteccion de datos, seguridad de la informacion y de aplicaciones); la decision es del Presidente.
