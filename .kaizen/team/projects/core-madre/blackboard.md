# Blackboard: core-madre

Solo hechos con `source_ids` verificados o salida de comando reproducible.

- 2026-12-16: ADR-0050 y ADR-0051 registrados en docs/kaizen/adr/ como PROPUESTOS, sin firma ni vigencia. Architect: APPROVE como propuesta; BLOCK a tocar rutas protegidas o activar auto sin firma. La declaración origen sigue siendo BORRADOR.
- 2026-12-16: dictamen de security: BLOCK a auto hoy; APPROVE manual; APPROVE semi condicionado a deny por defecto, sandbox, catálogo cerrado y humano en publicar/fusionar/instalar/núcleo. ADR-0053 no existe y no puede auto-firmarse.
- 2026-12-16: verificador-evidencias — 11 fuentes TL, 0 verified (REG-EV-01). TL-008 semgrep/mcp ARCHIVADO -> TL-008b en semgrep/semgrep; TL-009/TL-010 pendientes; colision TL-002 (registro vs Inspector) -> TL-002b; RA-001..011 siguen pending. Discrepancia de servidores resuelta: 7 vigentes/13 archivadas, guia secundaria no funda (REG-EV-02). Sin editar SOURCES.md.
- 2026-12-16: qa — eval ratchet rc=0 con 100->100 pese a promedio 99.2 (ignora 50 definiciones nuevas, kaizen-eval:118-126); kaizen-learn:75 ordena con -k1,1rn en vez de -k2,2rn; 0 instrumentos de F1; veto a auto sin ADR-0053 firmado, ratchets y held-out. Hallazgo en known-failures de qa.
- 2026-12-16: dx — esquema JSON Schema 2020-12 validado, 13 candidatos SMILES ninguno verified, 6 servidores semilla y 28 denegaciones de rust-anything, 8 skills con carga progresiva. Sin crear catalogo ni skills.
- 2026-12-16: rust-migration-architect — CHANGES_REQUESTED resuelto por el coordinador: REQ-K1 cubre 97 definiciones generadas (95 prompts + 2 primarios), eval/catálogo siguen sobre 95 fuentes sin relajar baseline. Aclaración añadida a ADR-0050/0051 propuestos; dictamen en reviews/rust-migration-architect.md. Nada aplicado: requiere firma.
- 2026-12-16: ADR-0054 y 0055 registrados como PROPUESTOS, sin vigencia. Runtime reloj: shadow, SQLite WAL (recomendado sobre redb), paridad R1-R5 y kill switch; espacio libre real 5,2 GB (declaración decía 2,4 GB, desactualizada). Nodos: bundle firmado, mTLS, sin confianza transitiva, depende de ADR-0054 + Tramo 6.
- 2026-12-17: El Presidente eligió opción A para el conflicto del núcleo: ADR-0050 queda tal cual; "libre" = proponer sin humano, aplicación con hash y decisión humana. Hash `73645c5d...` y 97 definiciones sin cambios. Auto sigue inactivo (ADR-0053 propuesto, veto security vigente).
