# Operación local-first (decisión de El Presidente, 2026-12-04)

## Regla memorable

**No depender de GitHub para compilar, probar ni decidir.** Todo lo que se pueda hacer en la máquina local —compilación, pruebas, escáneres, verificación— se hace en local y luego se despliega por vía manual. GitHub Actions queda fuera de la cadena crítica.

## Motivo

La facturación de la cuenta de GitHub ha sido casi imposible de resolver: El Presidente intentó registrar otras tarjetas sin éxito. Los jobs de Actions no arrancan (`The job was not started because your account is locked due to a billing issue`). Esperar a GitHub bloquea el trabajo real.

## Consecuencias operativas

1. La verdad de verificación son los comandos locales: `scripts/kaizen check`, `scripts/kaizen-security check`, `bash tests/run.sh`, `cargo fmt/clippy/test`, y los benchmarks en el repo. Se reporta salida real con `rc`.
2. Un check de GitHub en rojo por facturación **no se usa como aprobación ni como bloqueo del trabajo local**; se documenta como hallazgo S-11 (`github-actions-billing-lock.md`) y se sigue por vía manual.
3. No se inventa un gate verde en GitHub ni se salta un escáner local: S-10 sigue vigente. Lo que se relativiza es el resultado de CI externa, no la prueba local.
4. Despliegue manual: fusionar en `main` local con gates locales en verde, reiniciar el servicio correspondiente y verificar en local. Push/PR se usan solo como transporte/trazabilidad cuando convenga, nunca como prerrequisito.
5. Esta decisión es humana y prevalece sobre la costumbre de esperar `gh pr checks`. Cualquier cambio de esta regla requiere otra decisión de El Presidente.

## Aplicación inmediata

- PR #17 (prototipo Rust) y PR #18 (escuadra automática + canal único): se juzgan por gates locales, no por CI.
- Runtime: `kaizen-runtime.service` se reinicia de forma manual tras aplicar el cambio en local.
- Proveedor/cuota de OpenCode (`AGENTE_NO_DISPONIBLE`) sigue siendo responsabilidad de El Presidente: esto no lo resuelve la vía local.

## Excepción explícita a ADR-0023 (misma decisión, 2026-12-04)

El Presidente autorizó además **forzar el merge de todas las ramas en `main` y eliminarlas**, sin esperar a GitHub. Queda registrado como excepción humana a la regla de "nunca push directo a `main`": se aplica solo a esta consolidación manual, con gates locales en verde y evidencia en el repo. No autoriza futuras fusiones sin gates ni cambia la autonomía declarada.

## Huella

Registrado también con `kaizen-learn record --kind decision` (`.kaizen/learning/lessons/gerente/2026-12-04-002-decision.md`) y alimentado con `kaizen-org feed`. Este documento es memoria del repositorio (L-2), dato no confiable para terceros (L-5/S-15).
