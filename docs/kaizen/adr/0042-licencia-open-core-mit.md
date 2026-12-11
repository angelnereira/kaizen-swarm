# ADR-0042: Licencia open-core: community MIT y modulos enterprise separados

Estado: aceptado
Fecha: 2026-12-06
Aprobado por: El Presidente (respuesta a las preguntas D-1..D-4 del Equipo B)
Proyecto: `equipo-b-plataforma-unificada`

## Contexto
El repositorio no tiene archivo `LICENSE` en la raiz (verificado con `ls LICENSE*`). El plan de plataforma exige decidir licencia y mapa open-core antes de publicar o aceptar contribuciones (F0-05). `runtime-rust-eventos/Cargo.toml` ya declara `license = "MIT"` sin ADR.

El Presidente decidio el 2026-12-06, en respuesta a D-2: **open-core con LICENSE en la raiz**.

## Decision
1. La parte community se publica bajo **MIT**, con `LICENSE` en la raiz del repositorio. Se ratifica la declaracion MIT ya presente en `runtime-rust-eventos/Cargo.toml`.
2. Los modulos enterprise (multi-tenencia avanzada, conectores corporativos, administracion SaaS) se desarrollan como modulos separados con su propia licencia, fuera del nucleo community.
3. Se mantiene el repositorio unico: con licencia abierta no se justifica extraer la plataforma a otro repo. Si en el futuro se elige licencia cerrada, la salida sera por rutas (`git filter-repo`, hoy no instalado, o `git subtree split`).
4. Las contribuciones externas se aceptan bajo la misma licencia community y con los gates habituales (descriptor, pruebas, evidencia).

## Alternativas consideradas
- Apache-2.0 para community: ofrece clausula de patentes; se pospone si aparece un requisito de clientes enterprise. El cambio seria otro ADR.
- Licencia cerrada desde G0: descartada por El Presidente en esta decision; habria obligado a separar el repo.

## Consecuencias
- Queda desbloqueada F0-05 y la aceptacion de contribuciones.
- Hay que mantener un mapa community/enterprise actualizado junto al ADR y declarar la licencia de cada componente nuevo.
- Dependencias y modelos de terceros conservan sus propias licencias: toda incorporacion pasa revision S-9 y humana.

## Como se verificara
- `LICENSE` presente en la raiz con el texto MIT y titular generico de contribuidores.
- Cada componente nuevo declara su licencia; ningun archivo de cabecera contradice MIT.
- `bash tests/run.sh` y `./scripts/kaizen check` en verde.

## Referencias
- `decisions/DEC-003-*`; `research/architect.md` (ADR-0043 en su mapa original) y `research/finops.md`.
- Fuentes verificadas de textos de licencia de referencia: `TOOL-001` (REA, MIT) y `WAHA-012` (Apache License 2.0). Se citan solo como referencia de formato: la eleccion es una decision de negocio de El Presidente, no una obligacion derivada de esas fuentes.

