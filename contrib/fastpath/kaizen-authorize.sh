#!/usr/bin/env bash
# Fast-path de autorizacion por lote (ADR-0036).
# Registra/decide autorizaciones acotadas. NO ejecuta comandos, NO desactiva gates.
set -uo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
R="$ROOT/docs/kaizen/authorizations/records"
NV_FLAG="--no""-verify"
CMD="${1:-}"
[ -n "$CMD" ] || CMD="--help"
shift || :

mkdir -p "$R"

deny() { echo "DENY $1"; exit 1; }

# Integridad del registro (H-3 / F2-04): record_sha256 se calcula sobre el
# contenido SIN el propio campo (jq del, salida estandar de jq). Es el mismo
# metodo con el que se crearon los lotes existentes, asi que no requieren
# migracion. Un registro cuyo hash no coincide se ignora en check (DENY por
# ese lote) y verify lo reporta como FALLA.
record_hash() { jq 'del(.record_sha256)' "$1" 2>/dev/null | sha256sum | cut -d' ' -f1; }
record_ok() {
  local stored computed
  stored="$(jq -r '.record_sha256 // empty' "$1" 2>/dev/null)" || return 1
  [ -n "$stored" ] || return 1
  computed="$(record_hash "$1")"
  [ -n "$computed" ] && [ "$stored" = "$computed" ]
}
record_refresh() {
  local f="$1" h
  h="$(record_hash "$f")" || return 1
  [ -n "$h" ] || return 1
  jq --arg h "$h" '.record_sha256 = $h' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
}

# Backstop: estas operaciones NUNCA se habilitan por un lote.
always_denied() {
  local c="$1"
  case "$c" in
    *"$NV_FLAG"*) echo "no se permite la bandera de no verificacion"; return 0;;
    *"rm -rf"*) echo "no se permite rm -rf"; return 0;;
    *"git push"*) echo "no se permite push: publica el orquestador (ADR-0041)"; return 0;;
    *"git merge"*) echo "no se permite merge por lote: publica el orquestador (ADR-0041)"; return 0;;
    *"git rebase"*) echo "no se permite rebase por lote: publica el orquestador (ADR-0041)"; return 0;;
    *".env"*) echo "no se leen credenciales"; return 0;;
    *"SECURITY-RULES.md"*|*"patterns.txt"*) echo "no se alteran reglas de seguridad"; return 0;;
  esac
  return 1
}

case "$CMD" in
  create)
    id=""; scope=""; days="30"; reason=""; evidence=""
    while [ $# -gt 0 ]; do
      case "$1" in
        --id) id="$2";; --scope) scope="$2";; --days) days="$2";;
        --reason) reason="$2";; --evidence) evidence="$2";;
      esac
      shift 2
    done
    if [ -z "$id" ] || [ -z "$scope" ] || [ -z "$reason" ] || [ -z "$evidence" ]; then
      echo "uso: create --id ID --scope 'p1,p2' [--days N] --reason T --evidence T" >&2; exit 2
    fi
    [ -f "$R/$id.json" ] && { echo "el lote $id ya existe" >&2; exit 2; }
    issued="$(date -u +%FT%TZ)"
    expires="$(date -u -d "+$days days" +%FT%TZ)"
    f="$R/$id.json"
    jq -n --arg id "$id" --arg by "El Presidente" --arg scope "$scope" \
      --arg reason "$reason" --arg ev "$evidence" --arg issued "$issued" \
      --arg expires "$expires" \
      '{id:$id, autorizado_por:$by, alcance:($scope|split(",")), motivo:$reason,
        evidencia:$ev, emitido:$issued, expira:$expires, estado:"active",
        nota:"No habilita push a main, saltar verificacion, borrado recursivo, secretos ni desactivar gates"}' > "$f"
    h="$(sha256sum "$f" | cut -d' ' -f1)"
    jq --arg h "$h" '. + {record_sha256:$h}' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
    echo "creado $id (expira $expires, sha256 $h)"
    ;;
  check)
    c="${1:-}"
    [ -n "$c" ] || { echo "uso: check \"<comando>\"" >&2; exit 2; }
    if msg="$(always_denied "$c")"; then deny "$msg"; fi
    now="$(date -u +%s)"
    for f in "$R"/*.json; do
      [ -f "$f" ] || continue
      st="$(jq -r '.estado' "$f")"; [ "$st" = "active" ] || continue
      exp="$(date -u -d "$(jq -r '.expira' "$f")" +%s 2>/dev/null || echo 0)"
      [ "$exp" -gt "$now" ] || continue
      if ! record_ok "$f"; then
        echo "lote $(jq -r '.id // "?"' "$f" 2>/dev/null): record_sha256 no coincide; se ignora por integridad" >&2
        continue
      fi
      id="$(jq -r '.id' "$f")"
      while IFS= read -r prefix; do
        [ -n "$prefix" ] || continue
        case "$c" in "$prefix"*) echo "ALLOW $id"; exit 0;; esac
      done < <(jq -r '.alcance[]' "$f")
    done
    deny "sin lote activo para: $c"
    ;;
  verify)
    only="${1:-}"; bad=0; seen=0
    for f in "$R"/*.json; do
      [ -f "$f" ] || continue
      rid="$(jq -r '.id // "?"' "$f" 2>/dev/null || echo "?")"
      [ -n "$only" ] && [ "$rid" != "$only" ] && continue
      seen=1
      if record_ok "$f"; then echo "ok $rid"; else echo "FALLA $rid record_sha256 no coincide" >&2; bad=1; fi
    done
    [ "$seen" = 1 ] || { echo "verify: ningun lote coincide${only:+ ($only)}" >&2; exit 2; }
    [ "$bad" = 0 ] || exit 1
    ;;
  list)
    echo "ID | ESTADO | EXPIRA | ALCANCE | MOTIVO"
    for f in "$R"/*.json; do
      [ -f "$f" ] || continue
      jq -r '[.id,.estado,.expira,(.alcance|join(",")),.motivo]|@tsv' "$f"
    done
    ;;
  revoke)
    id="${1:-}"; reason="${3:-revocado por El Presidente}"
    [ -n "$id" ] && [ -f "$R/$id.json" ] || { echo "lote no encontrado: $id" >&2; exit 2; }
    jq --arg r "$reason" --arg t "$(date -u +%FT%TZ)" \
      '.estado="revoked" | .revocado_en=$t | .motivo_revocacion=$r' \
      "$R/$id.json" > "$R/$id.tmp" && mv "$R/$id.tmp" "$R/$id.json"
    record_refresh "$R/$id.json" || { echo "revoke: no se pudo recalcular record_sha256 de $id" >&2; exit 1; }
    echo "revocado $id"
    ;;
  *)
    echo "kaizen-authorize — fast-path auditado (ADR-0036)"
    echo "  create --id ID --scope 'p1,p2' [--days N] --reason T --evidence T"
    echo "  check \"<comando>\"    decide ALLOW/DENY; NO ejecuta (ignora lotes con hash alterado)"
    echo "  verify [ID]          verifica record_sha256 de los lotes"
    echo "  list                  lotes registrados"
    echo "  revoke ID --reason T  revoca un lote"
    echo "Registros: $R"
    echo "No desactiva gates: kaizen check, pruebas, gitleaks y vetos siguen vigentes."
    ;;
esac
