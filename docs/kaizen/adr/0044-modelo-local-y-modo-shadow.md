# ADR-0044: Modelo local por defecto e instrumentacion en modo shadow

Estado: aceptado
Fecha: 2026-12-06
Aprobado por: El Presidente (respuesta a las preguntas D-1..D-4 del Equipo B)
Proyecto: `equipo-b-plataforma-unificada`

## Contexto
El plan exige un Model Gateway con modelos locales y externos (F3-04/F3-05) y medir coste antes de fijar precios (F3-06/F8-04). Hoy no existe pasarela de modelos, ni embeddings, ni ledger por tenant: el ledger es global y `cost_usd` se escribe a mano (15328 registros, 15323 con 0 tokens). Enviar el corpus normativo a un proveedor externo implicaria gasto real y tratamiento de datos fuera de la maquina.

El Presidente decidio el 2026-12-06, en respuesta a D-4: **modelo local por defecto y modo shadow**.

## Decision
1. **Local por defecto** para embeddings e inferencia. Ningun corpus normativo ni dato personal se envia a un proveedor externo sin un ADR explicito.
2. **Modo shadow**: la instrumentacion mide tokens, coste metrizado por proveedor, latencia p95 y recall antes de fijar precios, cuotas o planes. El coste medido se separa del ahorro estimado.
3. Toda salida externa exige antes DLP **fail-closed**: si la redaccion no puede ejecutarse, no se emite texto (correccion de `scripts/kaizen-vault:281`).
4. Las pruebas de recuperacion usan embedder *stub* deterministico y datos sinteticos: no requieren modelo ni gasto.
5. Ningun gasto, compra, despliegue ni cobro se ejecuta con esta decision. El presupuesto se fija despues, con los datos del modo shadow.

## Alternativas consideradas
- Permitir proveedores externos desde ya: exige ADR de gasto, DLP fail-closed y revision legal (Ley 81, `PA-001`). Queda como opcion futura, no como defecto.
- Aplazar toda decision de modelo: dejaba F4-05 sin rumbo; se descarta porque el trabajo con stub si puede avanzar.

## Consecuencias
- F4-05 y F4-07 pueden disenarse y probarse sin inferencia real; F3-04 queda condicionado a un ADR de crate/modelo local y a revision de licencias (S-9).
- Los precios y las cuotas no se fijan hasta tener medicion reconciliable.
- El modo shadow debe excluir o seudonimizar registros con posibles datos personales (L-12).

## Como se verificara
- Ledger con `tenant_id`, `model`, `provider` y `metered_cost_usd`; prueba de que un tenant no lee registros de otro.
- p95 por etapa (embed, retrieve, verify) y recall sobre un conjunto dorado revisado por humano, con objetivo acordado en F0-01.
- Prueba canario: con redaccion rota, ningun texto sale sin redactar.

## Referencias
- `decisions/DEC-005-*`; `research/ai-rag-engineer.md`, `research/finops.md`, `research/security.md`.
- Fuentes verificadas: `PA-001` (Ley 81/2019), `ISO-001`, `NIST-001`.

