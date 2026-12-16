# Experiencia acumulada: qa

Generado: 2026-12-11T23:04:04Z | Lecciones: 2

## Lecciones con mayor recurrencia
- Un test que asume un directorio vacio en el clon falla cuando el repo ya trae lecciones (x1, failure): Contar desde la linea base del clon (LF0) y esperar LF0+1; nunca asumir que lessons/qa esta vacio en HEAD
- Una prueba atada a un ADR no comprometido falla en el clon por la razon equivocada (x1, correction): tests/run.sh clona HEAD: si el archivo que la prueba copia aun no esta comprometido, la prueba falla antes de llegar a la asercion. Crear artefactos sinteticos dentro del clon

## Cómo usarla
Antes de proponer, revisa estas lecciones. Si aplican, cita el fingerprint y evita repetir el error.
