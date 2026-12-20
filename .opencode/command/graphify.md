Usa la capa Graphify de Kaizen para análisis estructural.
1. Ejecuta `scripts/kaizen-graph status`.
2. Si falta el grafo y graphify está instalado, ejecuta `scripts/kaizen-graph build`.
3. Consulta el grafo con el subcomando adecuado (`query/explain/affected/callers/tests/path`).
4. Contrasta los hallazgos con código real y reporta evidencia (comando + resultado + archivos).
5. Si hiciste cambios, ejecuta `scripts/kaizen-graph update`.
