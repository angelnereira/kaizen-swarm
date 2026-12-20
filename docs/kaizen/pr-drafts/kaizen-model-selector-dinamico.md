## Resumen
Agrega selector dinámico de modelos: intenta el modelo configurado y, si falla, prueba automáticamente otros modelos gratuitos del catálogo de OpenCode hasta encontrar uno funcional.

Tarea: model-selector-dinamico (fallback automático de modelos gratuitos)

## Componente afectado
Runtime / equipos de agentes

## Tipo de cambio
- [x] enhancement

## Plan de prueba
- `python3 -m py_compile scripts/kaizen-model-select`
- `bash -n scripts/kaizen-runtime`
- `scripts/kaizen-model-select list opencode-go/subq-savant-1.4-free`
- `scripts/kaizen check`

## Cierre de issues
Closes: none

## Checklist
- [x] Compila
- [x] Documentacion actualizada (descriptor)
- [x] Linea base no empeora
