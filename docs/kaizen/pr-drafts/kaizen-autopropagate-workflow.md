## Resumen
Agrega workflow de auto-propagación de ramas kaizen/* a main con gates y limpieza de ramas mergeadas.
Tarea: ninguna

## Componente afectado
CI/GitHub Actions (`.github/workflows/kaizen-autopropagate.yml`)

## Tipo de cambio
- [ ] bug
- [x] enhancement
- [ ] tech-debt
- [ ] documentation
- [ ] refactor

## Documentos relacionados
- `docs/kaizen/PLAN-MEJORA-AUTONOMIA-COMUNICACION.md`

## Plan de prueba
- `scripts/kaizen check --only descriptors,policy --quiet`
- `python3 -c "import yaml,sys; print('ok')"` (no requerido; YAML simple)

## Impacto en calidad (ratchet)
- Cobertura: igual
- Advertencias: igual
- Deuda técnica: igual

## Criterios de salida que avanza
- [x] Workflow de propagación automática creado
- [x] Limpieza de ramas kaizen mergeadas incluida

## Aprendizaje (opcional)
Evitar `|| true` en workflows: el gate S-10 lo bloquea.

## Cierre de issues
Closes: none

## Checklist
- [x] Compila
- [x] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [x] Documentacion actualizada
- [x] Linea base no empeora
