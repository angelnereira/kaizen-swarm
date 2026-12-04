# Autorización registrada — fixes de equipo automático y canal único

Fecha: 2026-12-04 | Fuente: respuesta de El Presidente a la pregunta de alcance.

El Presidente eligió **"Modificar ambos scripts (Recomendado)"**: autoriza explícitamente editar `scripts/kaizen-runtime` y `scripts/notify-opencode` (rutas protegidas L-4) para:
1. Activar la escuadra completa por defecto en cada ciclo, sin que El Presidente tenga que escribir "levanta el equipo".
2. Usar una sola conversación persistente con El Presidente y mostrar el detalle del mensaje.

Límites: no se tocan `.kaizen/` de configuración, `.githooks/`, ADRs, `main` directo (ADR-0023) ni credenciales. Sin `--no-verify` ni supresiones S-10.
