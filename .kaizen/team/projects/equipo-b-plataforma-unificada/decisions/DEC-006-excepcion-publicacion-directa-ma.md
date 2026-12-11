decision_id: DEC-006
topic: excepcion-publicacion-directa-main
source_ids: ["PA-001", "ISO-001", "NIST-001", "OWASP-001"]
retrieved: 2026-12-11T14:32:37Z
status: verified
human_owner: El Presidente
---

# Decisión: excepcion-publicacion-directa-main

## Evidencia
- Fuentes verificadas: 4
- Fuentes rechazadas: ninguna

## Opciones y decisión
**Decision tomada por El Presidente el 2026-12-11** al responder a la pregunta de ruta de publicacion: "Push directo a main con excepcion firmada", con alcance Equipo B en paralelo.

## Alcance exacto de esta excepcion (unica vez)
- Arbol: rama lineal `kaizen/equipo-b-f0-08-gates` (commits 40533fc, 6224320, d7e472c) + un commit companero de documentacion del proyecto.
- Incluye: LICENSE, ADR-0041..0044, registro del lote equipo-b-f0-08, journal de decisiones, postmortem 2026-11-24, lessons del Equipo B, `.kaizen/team/teams.json` (alta equipo-b), proyecto `equipo-b-plataforma-unificada` saneado (0 secretos literales; correo candidato y rutas absolutas locales redactados; valor sintetico de prueba redactado).
- **Excluye expresamente:** proyectos `snaptube-*` y `reverse-snaptube-apk` (ajenos, sin descriptor), `scripts/kaizen-invoke` (tramo 7, fuera del alcance del lote F0-08; queda local sin comprometer), y cualquier otro cambio local no inventariado.
- **Ejecutor:** El Presidente (humano/orquestador). Ningun agente ejecuta el push: `opencode.json` deniega `git push*` a agentes por ADR-0041.
- **Rollback:** revertir el commit de avance de main (sin force push); anotar el SHA previo de origin/main antes de publicar.
- **Validez:** solo esta publicacion y solo si el lote equipo-b-f0-08 sigue vigente al momento del push (expira 2026-12-13T01:57:38Z) o El Presidente lo renueva.

## Dictamen de security considerado
`research/publicacion-audit.md` emitio BLOCK al barrido directo y lo levanta de forma condicionada para la ruta PR unico; acepto la excepcion acotada de su seccion 4 final solo con arbol exacto, ejecutor humano, gates en verde sobre el tip y saneamiento. Esta decision cumple esas condiciones; el veto de seguridad no lo levanta un agente.

## Incertidumbre y escalado
ADR-0036 legacy duplicado sigue abierto e inventariado (outbox equipo-b-adr-numeracion-duplicada-y-huecos). Esta excepcion no lo exime ni modifica ADR-0041 con caracter general: queda como excepcion unica, fechada y acotada, y ADR-0041 sigue vigente para todo lo demas. Gates exigidos sobre el tip: bash tests/run.sh, scripts/kaizen check, kaizen-security check main HEAD, kaizen-authorize verify.
