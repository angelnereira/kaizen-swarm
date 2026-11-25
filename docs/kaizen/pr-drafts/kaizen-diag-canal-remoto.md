## Resumen
Aceptar el modo BSP cloud oficial ya configurado y añadir un diagnóstico del canal remoto que reporta solo presencia de variables, nunca valores.

## Componente afectado
`scripts/kaizen-whatsapp`, `tests/run.sh`.

## Tipo de cambio
- [x] bug
- [x] enhancement

## Documentos relacionados
- ADR-0025 (WhatsApp oficial vía BSP)
- ADR-0032 (canal saliente por OpenCode/webhook)
- outbox `chat-remoto-c1-c5`

## Plan de prueba
- `bash tests/run.sh`
- `scripts/kaizen check`
- `scripts/kaizen-whatsapp diagnose` (solo presencia; sin valores)

## Impacto en calidad (ratchet)
- Cobertura: sube (2 pruebas)
- Advertencias: igual
- Deuda: igual

## Motivo
El modo configurado localmente es `bsp-cloud-webhook`, que es oficial, pero la validación C5 solo aceptaba `bsp|official` y bloqueaba el canal. Se amplía la lista a `bsp-cloud-webhook|bsp-cloud-api|cloud-api`. El diagnóstico permite verificar sin imprimir secretos ni teléfonos qué falta configurar (HMAC del buzón, URL y secreto del webhook).

## Cierre de issues
Closes: none

## Checklist
- [x] Compila
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [x] Documentacion actualizada
- [x] Linea base no empeora
