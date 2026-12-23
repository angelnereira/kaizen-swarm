#!/usr/bin/env bash
# Selftests del framework. Todo se ejecuta en un clon temporal: no ensucia el repo.
set -uo pipefail
# Guardia anti-recursion: kaizen check dentro del clon vuelve a llamar a este script.
if [ "${KSW_TESTING:-0}" = "1" ]; then exit 0; fi
export KSW_TESTING=1

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PASS=0; FAILN=0
ok()   { PASS=$((PASS + 1)); printf 'ok   %s\n' "$1"; }
bad()  { FAILN=$((FAILN + 1)); printf 'FALLA %s\n' "$1" >&2; }
check(){ if "$@" >/dev/null 2>&1; then ok "$*"; else bad "$*"; fi; }

for f in .kaizen/RULES.md .kaizen/security/SECURITY-RULES.md .kaizen/loop/LOOP.md \
         .kaizen/swarm/ROLES.md .kaizen/swarm/PROTOCOL.md .kaizen/swarm/ROSTER.md \
         scripts/kaizen scripts/kaizen-security scripts/kaizen-loop scripts/kaizen-swarm scripts/bootstrap \
         docs/kaizen/adr/0001-autonomia-nivel-3.md; do
  [ -f "$ROOT/$f" ] && ok "existe $f" || bad "falta $f"
done

for f in scripts/kaizen scripts/kaizen-security scripts/kaizen-loop scripts/kaizen-swarm scripts/bootstrap scripts/lib/swarm-common.sh tests/run.sh; do
  bash -n "$ROOT/$f" && ok "sintaxis $f" || bad "sintaxis $f"
done
check python3 -m py_compile "$ROOT/scripts/kaizen-insights.py"
check jq -n '{}'

TMP="$(mktemp -d)"; trap 'rm -rf "$TMP"' EXIT
git clone -q --local --no-hardlinks "$ROOT" "$TMP/repo" || { bad "clon de prueba"; exit 1; }
REPO="$TMP/repo"
export KSW_ROOT="$REPO"

( cd "$REPO" && scripts/kaizen-swarm check >/dev/null 2>&1 ) && ok "kaizen-swarm check" || bad "kaizen-swarm check"

# init idempotente y sala completa
( cd "$REPO" && scripts/kaizen-swarm init 101 --slug prueba >/dev/null 2>&1 )
for f in brief.md plan.md journal.md mailbox contracts/ownership.json contracts/leases.json; do
  [ -e "$REPO/.kaizen/swarm/issues/101/$f" ] && ok "sala 101/$f" || bad "sala 101/$f"
done
( cd "$REPO" && scripts/kaizen-swarm init 101 --slug prueba 2>&1 | grep -q 'ya existe' ) \
  && ok "init idempotente" || bad "init idempotente"

# buzón: mensaje, ack y veto bloquea finalize
( cd "$REPO" && scripts/kaizen-swarm mailbox 101 orchestrator dev1-core proposal 'mensaje de prueba' >/dev/null 2>&1 )
F=$(find "$REPO/.kaizen/swarm/issues/101/mailbox" -name '0002-*.md' -print -quit)
[ -n "$F" ] && ok "mensaje seq 0002" || bad "mensaje seq 0002"
( cd "$REPO" && scripts/kaizen-swarm ack 101 0002 >/dev/null 2>&1 )
grep -q '^status: ack$' "$F" && ok "ack de handoff" || bad "ack de handoff"

printf 'BLOCK\n' > "$REPO/.kaizen/swarm/issues/101/reviews/security.md"
( cd "$REPO" && scripts/kaizen-swarm finalize 101 >/dev/null 2>&1 ) \
  && bad "finalize debe rechazar BLOCK" || ok "finalize rechaza BLOCK"
rm -f "$REPO/.kaizen/swarm/issues/101/reviews/security.md"

# leases: caducado se reapera
( cd "$REPO" && scripts/kaizen-swarm lease 101 tarea-x dev1-core -60 >/dev/null 2>&1 )
( cd "$REPO" && scripts/kaizen-swarm reap 101 2>&1 | grep -q 'reaperados: 1' ) \
  && ok "reap de lease caducado" || bad "reap de lease caducado"
jq -e '.[] | select(.task=="tarea-x" and .status=="reaped")' "$REPO/.kaizen/swarm/issues/101/contracts/leases.json" >/dev/null 2>&1 \
  && ok "lease marcado reaped" || bad "lease marcado reaped"

# dry-run no crea la sala 102
( cd "$REPO" && KSW_DRY_RUN=1 scripts/kaizen-swarm init 102 --slug temporal >/dev/null 2>&1 )
[ ! -d "$REPO/.kaizen/swarm/issues/102" ] && ok "dry-run sin efectos" || bad "dry-run sin efectos"

# finalize en seco con gates y export saneado
FOUT="$(cd "$REPO" && KSW_DRY_RUN=1 scripts/kaizen-swarm finalize 101 2>&1)"
case "$FOUT" in *'[dry-run]'*) ok "finalize dry-run";; *) bad "finalize dry-run";; esac

# security: redaccion, supresiones y fallo cerrado
FAKE="AKIA""IOSFODNN7EXAMPLE"
RED="$(printf 'valor %s y correo alguien@example.com\n' "$FAKE" | "$REPO/scripts/kaizen-security" redact)"
printf '%s\n' "$RED" | grep -q '<REDACTED>' && printf '%s\n' "$RED" | grep -q '<email>' \
  && ! printf '%s\n' "$RED" | grep -q 'AKIA' && ok "redaccion de secretos" || bad "redaccion de secretos"

NOS="# no""sec"
printf 'x = 1 %s\n' "$NOS" > "$REPO/bad.py"
( cd "$REPO" && git add bad.py && scripts/kaizen-security check --cached >/dev/null 2>&1 ) \
  && bad "supresion sin issue debe bloquear" || ok "supresion sin issue bloquea"
printf 'x = 1 # nosec -- #12 motivo\n' > "$REPO/bad.py"
( cd "$REPO" && git add bad.py && scripts/kaizen-security check --cached >/dev/null 2>&1 ) \
  && ok "supresion con issue pasa" || bad "supresion con issue pasa"
( cd "$REPO" && git reset -q bad.py ); rm -f "$REPO/bad.py"

mv "$REPO/.kaizen/security/patterns.txt" "$REPO/.kaizen/security/patterns.bak"
( cd "$REPO" && scripts/kaizen-security check --cached >/dev/null 2>&1 ) \
  && bad "escaner roto debe bloquear" || ok "escaner roto bloquea (fail-closed)"
mv "$REPO/.kaizen/security/patterns.bak" "$REPO/.kaizen/security/patterns.txt"

# organización: inventario, copia/especialización, guardado con versión y conocimiento
( cd "$REPO" && scripts/kaizen-org check >/dev/null 2>&1 ) && ok "kaizen-org check" || bad "kaizen-org check"
N=$(cd "$REPO" && scripts/kaizen-org list 2>/dev/null | awk 'NR>1' | wc -l | tr -d ' ')
[ "$N" = 95 ] && ok "inventario de 95 agentes" || bad "inventario de 95 agentes ($N)"
for f in .kaizen/org/prompts/cumplimiento-panama.md .kaizen/org/prompts/capacidades-negocio.md \
         .kaizen/org/RESEARCH.md .kaizen/org/knowledge/SOURCES.md \
         .kaizen/org/knowledge/panama-compliance/MAPA-NORMATIVO.md \
         .kaizen/org/knowledge/panama-compliance/CONTEXTOS.md \
         .kaizen/org/knowledge/panama-compliance/REGLAS-CUMPLIMIENTO.md \
         .kaizen/org/knowledge/international/IMPLEMENTACION-ISO.md \
         .kaizen/org/knowledge/business/CAPACIDADES.md \
         .kaizen/org/knowledge/panama-compliance/GACETA-OFICIAL.md \
         .kaizen/org/knowledge/business/REA-INTEGRACION.md .kaizen/org/prompts/rea-specialist.md \
         docs/kaizen/adr/0009-integracion-rea-gobernada.md \
         VERSION .kaizen/release/release.env .kaizen/catalog/rea-capabilities.json \
         .kaizen/catalog/catalog.json docs/kaizen/org/CATALOGO-TECNOLOGIAS.md \
         scripts/kaizen-release scripts/lib/catalog_skills.py \
         docs/kaizen/adr/0010-versionado-y-propagacion.md \
         .kaizen/org/knowledge/business/REVERSE-API-ENGINEER.md .kaizen/org/prompts/reverse-api-specialist.md \
         docs/kaizen/adr/0017-integracion-reverse-api-engineer.md \
         .kaizen/org/knowledge/business/COMPUTER-USE.md .kaizen/org/prompts/computer-operator.md \
         scripts/kaizen-desktop docs/kaizen/adr/0018-computer-use-gobernado.md \
         .kaizen/team/DECISIONES.md .kaizen/org/knowledge/business/VOZ-Y-DOCUMENTACION.md \
         scripts/kaizen-voice docs/kaizen/adr/0019-colaboracion-alta-performance-y-memoria-de-fallos.md \
         scripts/grafana-bootstrap scripts/kaizen-feedback \
         docs/kaizen/adr/0020-monitoreo-central-y-usuario-grafana.md docs/kaizen/org/MONITOREO-PROYECTOS.md \
         .kaizen/finops/tokens.env scripts/kaizen-tokens \
         docs/kaizen/adr/0021-economia-de-tokens-y-trabajo-continuo.md docs/kaizen/org/TOKENS.md \
         .kaizen/knowledge/sources.json scripts/kaizen-knowledge \
         docs/kaizen/adr/0022-corpus-normativo-y-citas-verificadas.md docs/kaizen/org/CORPUS-NORMATIVO.md \
         .kaizen/observability/observability.env scripts/kaizen-exporter.py scripts/kaizen-observability \
         observability/prometheus.yml observability/docker-compose.yml \
         observability/grafana/dashboards/kaizen-swarm.json \
         docs/kaizen/adr/0016-observabilidad-grafana.md docs/kaizen/org/OBSERVABILIDAD.md \
         .kaizen/org/prompts/facilitador-equipo.md .kaizen/org/prompts/verificador-evidencias.md \
         .kaizen/org/prompts/monitor-gaceta.md \
         .kaizen/team/TEAM.md .kaizen/team/COMUNICACION.md .kaizen/team/FLUJOS.md .kaizen/team/EVIDENCIA.md \
         .kaizen/team/OWNER.md .kaizen/team/teams.json .kaizen/team/notify.env .kaizen/team/runtime.env \
         scripts/kaizen-installer scripts/kaizen-runtime scripts/kaizen-notify scripts/kaizen-inbox scripts/kaizen-start \
         docs/kaizen/org/CATALOGO-AGENTES.md .kaizen/org/catalog.json \
         docs/kaizen/adr/0002-veto-de-cumplimiento-e-investigacion-normativa.md \
         docs/kaizen/adr/0003-modelo-de-equipo-proactivo.md \
         .kaizen/org/knowledge/business/CAPACIDADES-REFERENCIA.md .kaizen/org/OUTSOURCING.md \
         docs/kaizen/adr/0004-especialistas-y-outsourcing.md \
         .kaizen/evals/eval.env .kaizen/evals/baseline.json scripts/kaizen-eval \
         docs/kaizen/adr/0006-evaluacion-y-ratchet-de-agentes.md docs/kaizen/org/EVALUACION.md \
         .kaizen/learning/learning.env scripts/kaizen-learn \
         docs/kaizen/adr/0007-aprendizaje-continuo-de-agentes.md docs/kaizen/org/APRENDIZAJE.md \
         .kaizen/gov/governance.json scripts/kaizen-gov scripts/lib/gov_seed.py \
         docs/kaizen/adr/0008-gobernanza-semantica-de-roles.md docs/kaizen/org/GOBIERNO.md \
         .kaizen/org/prompts/gcp-cloud-architect.md .kaizen/org/prompts/ai-rag-engineer.md \
         .kaizen/org/prompts/fiscal-integration-specialist.md .kaizen/org/prompts/flutter-m3-design-specialist.md; do
  [ -f "$REPO/$f" ] && ok "existe $f" || bad "falta $f"
done
( cd "$REPO" && scripts/kaizen-org research cumplimiento-panama "vigencia normativa" --url https://www.antai.gob.pa/ >/dev/null 2>&1 )
[ "$(find "$REPO/.kaizen/org/research" -name '*.md' 2>/dev/null | wc -l | tr -d ' ')" -gt 0 ] \
  && ok "expediente de investigacion" || bad "expediente de investigacion"
( cd "$REPO" && scripts/kaizen-org catalog >/dev/null 2>&1 )
C=$(jq -r '.count' "$REPO/.kaizen/org/catalog.json" 2>/dev/null || echo 0)
[ "$C" = 95 ] && ok "catalogo consistente (95)" || bad "catalogo consistente ($C)"
grep -q 'REG-15' "$REPO/.kaizen/org/knowledge/panama-compliance/REGLAS-CUMPLIMIENTO.md" \
  && ok "reglas de cumplimiento" || bad "reglas de cumplimiento"
ORIG=$(md5sum "$REPO/.kaizen/org/prompts/marketing.md" | cut -d' ' -f1)
( cd "$REPO" && scripts/kaizen-org copy marketing marketing-visual --name "Marketing Visual" >/dev/null 2>&1 )
[ -f "$REPO/.kaizen/org/prompts/marketing-visual.md" ] && ok "copy crea especialización" || bad "copy crea especialización"
[ "$(md5sum "$REPO/.kaizen/org/prompts/marketing.md" | cut -d' ' -f1)" = "$ORIG" ] && ok "original intacto" || bad "original intacto"
( cd "$REPO" && scripts/kaizen-org save marketing-visual >/dev/null 2>&1 )
V=$(sed -n 's/^version: //p' "$REPO/.kaizen/org/prompts/marketing-visual.md" | head -1)
[ "$V" = 2 ] && ok "save sube versión" || bad "save sube versión ($V)"
printf '# Documento de prueba\nCorreo: alguien@example.com\n' > "$TMP/knowledge.md"
( cd "$REPO" && scripts/kaizen-org feed marketing-visual "$TMP/knowledge.md" --title "Prueba" >/dev/null 2>&1 \
   && scripts/kaizen-org digest marketing-visual >/dev/null 2>&1 )
DG="$REPO/.kaizen/org/knowledge/digests/marketing-visual.md"
[ -f "$DG" ] && grep -q '<email>' "$DG" && ok "feed + digest saneado" || bad "feed + digest saneado"
( cd "$REPO" && scripts/kaizen-org pulse >/dev/null 2>&1 )
[ "$(find "$REPO/.kaizen/org/decisions/inbox" -name '*.md' | wc -l | tr -d ' ')" -gt 0 ] \
  && ok "pulse proactivo" || bad "pulse proactivo"
( cd "$REPO" && scripts/kaizen-org decide "Probar consenso" >/dev/null 2>&1 )
[ "$(find "$REPO/.kaizen/org/decisions" -maxdepth 1 -name '*.md' | wc -l | tr -d ' ')" -gt 0 ] \
  && ok "decisión registrada" || bad "decisión registrada"
( cd "$REPO" && scripts/kaizen-org disable marketing-visual >/dev/null 2>&1 )
S=$(sed -n 's/^status: //p' "$REPO/.kaizen/org/prompts/marketing-visual.md" | head -1)
[ "$S" = paused ] && ok "disable pausa agente" || bad "disable pausa agente"

rm -f "$REPO/.kaizen/loop/PAUSE"  # aislamiento de prueba: stop-the-line no debe bloquear el test
# equipo: flujo completo con evidencia verificada y bloqueo sin fuentes
( cd "$REPO" && scripts/kaizen-team check >/dev/null 2>&1 ) && ok "kaizen-team check" || bad "kaizen-team check"
( cd "$REPO" && scripts/kaizen-team init demo --goal "Probar equipo" --kpi "Decisiones verificadas" --members facilitador-equipo,verificador-evidencias,cumplimiento-panama >/dev/null 2>&1 )
ST="$(jq -r .stage "$REPO/.kaizen/team/projects/demo/state.json" 2>/dev/null || echo 0)"
[ "$ST" = intake ] && ok "team init" || bad "team init ($ST)"
( cd "$REPO" && scripts/kaizen-team standup demo >/dev/null 2>&1 )
[ "$(find "$REPO/.kaizen/team/projects/demo/standups" -name '*.md' | wc -l | tr -d ' ')" -gt 0 ] \
  && ok "standup" || bad "standup"
( cd "$REPO" && scripts/kaizen-team assign demo "Revisar norma" cumplimiento-panama >/dev/null 2>&1 )
[ "$(jq 'length' "$REPO/.kaizen/team/projects/demo/tasks.json" 2>/dev/null || echo 0)" -ge 1 ] \
  && ok "assign" || bad "assign"
( cd "$REPO" && scripts/kaizen-team decide demo "Sin evidencia" >/dev/null 2>&1 ) \
  && bad "decision sin fuentes debe bloquear" || ok "decision sin fuentes bloquea"
BL=$(grep -l '^status: blocked$' "$REPO"/.kaizen/team/projects/demo/decisions/*.md 2>/dev/null | wc -l | tr -d ' ')
[ "$BL" -ge 1 ] && ok "decision marcada blocked" || bad "decision marcada blocked"
( cd "$REPO" && scripts/kaizen-team decide demo "Con evidencia" --sources PA-001,ISO-001 >/dev/null 2>&1 )
( cd "$REPO" && scripts/kaizen-team verify demo >/dev/null 2>&1 ) && ok "verify con fuentes" || bad "verify con fuentes"
( cd "$REPO" && scripts/kaizen-team sync demo >/dev/null 2>&1 ) && ok "sync" || bad "sync"
( cd "$REPO" && scripts/kaizen-team retro demo >/dev/null 2>&1 ) && ok "retro" || bad "retro"
# Tramo 3: gates de equipo (acuse con identidad y entregables, no solo acuses).
( cd "$REPO" && scripts/kaizen-team init demo-gates --goal "Probar gates" --kpi "Gates verificables" --members facilitador-equipo,qa >/dev/null 2>&1 )
( cd "$REPO" && scripts/kaizen-team advance demo-gates >/dev/null 2>&1 )
( cd "$REPO" && scripts/kaizen-team advance demo-gates >/dev/null 2>&1 )
( cd "$REPO" && scripts/kaizen-team assign demo-gates "Tarea gate" qa >/dev/null 2>&1 )
HID="$(jq -r 'select(type=="object") | .id' "$REPO/.kaizen/team/projects/demo-gates/handoffs.jsonl" 2>/dev/null | head -1)"
[ "$(jq -r --arg id "$HID" 'select(.id==$id) | .correlation_id // empty' "$REPO/.kaizen/team/projects/demo-gates/handoffs.jsonl" 2>/dev/null)" = demo-gates ] \
  && ok "handoff con correlation_id" || bad "handoff con correlation_id"
( cd "$REPO" && scripts/kaizen-team ack demo-gates "$HID" facilitador-equipo >/dev/null 2>&1 ) \
  && bad "ack de no destinatario debe fallar" || ok "ack de no destinatario rechazado"
( cd "$REPO" && scripts/kaizen-team ack demo-gates "$HID" qa >/dev/null 2>&1 ) \
  && ok "ack del destinatario" || bad "ack del destinatario"
[ "$(jq -r --arg id "$HID" 'select(.id==$id) | .acked_by // empty' "$REPO/.kaizen/team/projects/demo-gates/handoffs.jsonl" 2>/dev/null)" = qa ] \
  && ok "acked_by registrado" || bad "acked_by registrado"
( cd "$REPO" && scripts/kaizen-team advance demo-gates >/dev/null 2>&1 ) \
  && bad "execute->review sin entregar debe fallar" || ok "execute->review exige entregables"
jq '.[0].status="done"' "$REPO/.kaizen/team/projects/demo-gates/tasks.json" > "$REPO/.kaizen/team/projects/demo-gates/tasks.tmp" \
  && mv "$REPO/.kaizen/team/projects/demo-gates/tasks.tmp" "$REPO/.kaizen/team/projects/demo-gates/tasks.json"
( cd "$REPO" && scripts/kaizen-team advance demo-gates >/dev/null 2>&1 ) \
  && bad "done sin evidence_ref debe fallar" || ok "done sin evidence_ref bloquea"
jq '.[0].evidence_ref="research/qa.md"' "$REPO/.kaizen/team/projects/demo-gates/tasks.json" > "$REPO/.kaizen/team/projects/demo-gates/tasks.tmp" \
  && mv "$REPO/.kaizen/team/projects/demo-gates/tasks.tmp" "$REPO/.kaizen/team/projects/demo-gates/tasks.json"
( cd "$REPO" && scripts/kaizen-team advance demo-gates >/dev/null 2>&1 ) \
  && ok "execute->review con evidencia" || bad "execute->review con evidencia"
printf 'status: blocked\n' > "$REPO/.kaizen/team/projects/demo-gates/decisions/DEC-999-bloqueo.md"
( cd "$REPO" && scripts/kaizen-team advance demo-gates >/dev/null 2>&1 ) \
  && bad "review->decide con BLOCK debe fallar" || ok "review->decide respeta BLOCK"
rm -f "$REPO/.kaizen/team/projects/demo-gates/decisions/DEC-999-bloqueo.md"
( cd "$REPO" && scripts/kaizen-team advance demo-gates >/dev/null 2>&1 ) \
  && ok "review->decide sin BLOCK" || bad "review->decide sin BLOCK"

# outsourcing por tecnologia: contrato, rechazo sin evidencia y aceptacion verificable
( cd "$REPO" && scripts/kaizen-org outsource wasm-spike --tech Wasmtime --to externo --deliverable "PR" --acceptance "tests verdes" >/dev/null 2>&1 )
[ -f "$REPO/.kaizen/org/outsourcing/wasm-spike/contract.md" ] && ok "contrato outsourcing" || bad "contrato outsourcing"
( cd "$REPO" && scripts/kaizen-org outsource-accept wasm-spike >/dev/null 2>&1 ) \
  && bad "aceptar sin evidencia debe fallar" || ok "aceptar sin evidencia falla"
printf 'source_ids: LOCAL-001\ncommand: bash tests/run.sh\n' > "$REPO/.kaizen/org/outsourcing/wasm-spike/evidence.md"
( cd "$REPO" && scripts/kaizen-org outsource-accept wasm-spike >/dev/null 2>&1 ) && ok "aceptar con evidencia" || bad "aceptar con evidencia"
grep -q '^status: accepted$' "$REPO/.kaizen/org/outsourcing/wasm-spike/contract.md" \
  && ok "contrato accepted" || bad "contrato accepted"

# runtime, instalador y notificaciones (sin llamar a ningun modelo)
( cd "$REPO" && scripts/kaizen-installer check >/dev/null 2>&1 ) && ok "instalador check" || bad "instalador check"
( cd "$REPO" && scripts/kaizen-runtime check >/dev/null 2>&1 ) && ok "runtime check" || bad "runtime check"
# Tramo 6: anti-duplicados, cierre en dos fases con evidencia y reintentos acotados.
grep -q 'awaiting_verification' "$REPO/scripts/kaizen-runtime" && grep -q 'job.duplicate_rejected' "$REPO/scripts/kaizen-runtime" \
  && ok 'runtime dos fases y anti-duplicados' || bad 'runtime dos fases y anti-duplicados'
grep -q 'KR_MAX_ATTEMPTS_PER_TASK' "$REPO/scripts/kaizen-runtime" && grep -q 'evidence_ref' "$REPO/scripts/kaizen-runtime" \
  && ok 'runtime reintentos acotados con evidencia' || bad 'runtime reintentos acotados con evidencia'
[ -f "$REPO/docs/kaizen/adr/0045-awaiting-verification-runtime.md" ] && ok 'ADR-0045 awaiting_verification' || bad 'ADR-0045 awaiting_verification'
( cd "$REPO" && KR_DRY_RUN=1 scripts/kaizen-runtime once equipo-central >/dev/null 2>&1 )
[ -f "$REPO/.kaizen/team/runtime/last.json" ] && ok "runtime ciclo dry-run" || bad "runtime ciclo dry-run"
mkdir -p "$REPO/.kaizen/team/inbox"
printf -- '---\nfrom: angel\nchannel: whatsapp\nstatus: pending\n---\n\nInstrucción de prueba\n' > "$REPO/.kaizen/team/inbox/20261121-000000-whatsapp-angel.md"
( cd "$REPO" && KR_DRY_RUN=1 scripts/kaizen-runtime once equipo-central >/dev/null 2>&1 )
grep -q '^status: processed$' "$REPO/.kaizen/team/inbox/20261121-000000-whatsapp-angel.md" \
  && ok "buzón marcado procesado (sin bucle)" || bad "buzón marcado procesado"
grep -q 'KR_MAX_DEPTH=3' "$REPO/.kaizen/team/runtime.env" && ok "recursión acotada" || bad "recursión acotada"
NA="$TMP/agents"; ( cd "$REPO" && scripts/kaizen-installer opencode --project "$NA" >/dev/null 2>&1 )
AG=$(find "$NA" -name '*.md' 2>/dev/null | wc -l | tr -d ' ')
[ "$AG" -ge 40 ] && ok "agentes OpenCode generados ($AG)" || bad "agentes OpenCode generados ($AG)"
( cd "$REPO" && KN_CHANNELS=file scripts/kaizen-notify send --title "Prueba" --body "Reporte" >/dev/null 2>&1 )
[ ! -s "$REPO/.kaizen/team/runtime/notifications.jsonl" ] && ok "notificacion suprimida en KSW_TESTING=1" || bad "notificacion suprimida en KSW_TESTING=1"
( cd "$REPO" && KSW_TESTING=0 KN_CHANNELS=file scripts/kaizen-notify send --title "Prueba" --body "Reporte" >/dev/null 2>&1 )
[ -s "$REPO/.kaizen/team/runtime/notifications.jsonl" ] && ok "notificacion registrada sin testing" || bad "notificacion registrada sin testing"

# evaluacion de agentes, ratchet y metricas de decision
( cd "$REPO" && python3 scripts/kaizen-eval check >/dev/null 2>&1 ) && ok "eval check" || bad "eval check"
( cd "$REPO" && python3 scripts/kaizen-eval ratchet >/dev/null 2>&1 ) && ok "eval ratchet" || bad "eval ratchet"
( cd "$REPO" && python3 scripts/kaizen-eval metrics add --agent qa --decision DEC-TEST --cost 0.05 --minutes 7 --reverted 0 >/dev/null 2>&1 )
[ "$(grep -c 'DEC-TEST' "$REPO/.kaizen/evals/metrics.jsonl" 2>/dev/null || echo 0)" -ge 1 ] \
  && ok "metrica de decision" || bad "metrica de decision"
VICTIM="$REPO/.kaizen/org/prompts/ai.md"
sed -i '/^## Colaboración/,$d' "$VICTIM"
( cd "$REPO" && python3 scripts/kaizen-eval ratchet >/dev/null 2>&1 ) \
  && bad "ratchet debe detectar degradacion" || ok "ratchet detecta degradacion"
( cd "$REPO" && git checkout -- .kaizen/org/prompts/ai.md )

# aprendizaje continuo: registrar, deduplicar, digerir y promover
( cd "$REPO" && scripts/kaizen-learn check >/dev/null 2>&1 ) && ok "learn check" || bad "learn check"
LF0=$(find "$REPO/.kaizen/learning/lessons/qa" -name '*.md' 2>/dev/null | wc -l | tr -d ' ')
for i in 1 2; do
  ( cd "$REPO" && scripts/kaizen-learn record --agent qa --kind blocker --title "Sin evidencia" \
      --lesson "Toda propuesta exige source_ids verificados" --source "PA-001" >/dev/null 2>&1 )
done
LF=$(find "$REPO/.kaizen/learning/lessons/qa" -name '*.md' | wc -l | tr -d ' ')
[ "$LF" = $((LF0 + 1)) ] && ok "leccion deduplicada" || bad "leccion deduplicada ($LF, base $LF0)"
grep -q '^occurrences: 2$' "$REPO"/.kaizen/learning/lessons/qa/*.md && ok "recurrencia registrada" || bad "recurrencia registrada"
( cd "$REPO" && scripts/kaizen-learn digest qa >/dev/null 2>&1 )
[ -f "$REPO/.kaizen/learning/experience/qa.md" ] && ok "experiencia generada" || bad "experiencia generada"
V0=$(sed -n 's/^version: //p' "$REPO/.kaizen/org/prompts/qa.md" | head -1)
( cd "$REPO" && scripts/kaizen-learn apply qa >/dev/null 2>&1 )
V1=$(sed -n 's/^version: //p' "$REPO/.kaizen/org/prompts/qa.md" | head -1)
[ "$V1" -gt "$V0" ] && ok "apply sube version" || bad "apply sube version ($V0->$V1)"
grep -q 'Aprendizaje acumulado' "$REPO/.kaizen/org/prompts/qa.md" && ok "leccion en definicion" || bad "leccion en definicion"
( cd "$REPO" && scripts/kaizen-learn report >/dev/null 2>&1 )
[ -f "$REPO/.kaizen/learning/report.md" ] && ok "reporte de aprendizaje" || bad "reporte de aprendizaje"

# gobernanza semantica: RACI, derechos y deteccion de procesos sin responsable
( cd "$REPO" && python3 scripts/kaizen-gov regenerate >/dev/null 2>&1 )
( cd "$REPO" && python3 scripts/kaizen-gov check >/dev/null 2>&1 ) && ok "gov check" || bad "gov check"
GO=$(cd "$REPO" && python3 scripts/kaizen-gov raci deployment 2>/dev/null)
case "$GO" in *humano*) ok "raci con humano";; *) bad "raci con humano";; esac
( cd "$REPO" && python3 scripts/kaizen-gov can security veto >/dev/null 2>&1 ) && ok "can veto" || bad "can veto"
( cd "$REPO" && python3 scripts/kaizen-gov can dev1-core approve >/dev/null 2>&1 ) \
  && bad "dev no puede aprobar" || ok "dev no puede aprobar"
jq -e '.processes.reverse_engineering.stages.authorize.A | index("humano")' "$REPO/.kaizen/gov/governance.json" >/dev/null 2>&1 \
  && ok "REA requiere humano" || bad "REA requiere humano"
grep -q '263 herramientas MCP' "$REPO/.kaizen/org/knowledge/business/REA-INTEGRACION.md" \
  && ok "REA documentado instalado" || bad "REA documentado instalado"
RT=$(jq -r '.stats.rea_tools' "$REPO/.kaizen/catalog/catalog.json" 2>/dev/null || echo 0)
[ "$RT" -ge 200 ] && ok "catalogo REA ($RT herramientas)" || bad "catalogo REA ($RT)"
( cd "$REPO" && scripts/kaizen-release status >/dev/null 2>&1 ) && ok "release status" || bad "release status"
( cd "$REPO" && scripts/kaizen-release notes 1.0.0 >/dev/null 2>&1 ) && ok "release notes" || bad "release notes"
jq -e '.processes.api_reverse_engineering.stages.authorize.A | index("humano")' "$REPO/.kaizen/gov/governance.json" >/dev/null 2>&1 \
  && ok "api-recon con humano" || bad "api-recon con humano"
( cd "$REPO" && scripts/kaizen-observability check >/dev/null 2>&1 ) && ok "observabilidad check" || bad "observabilidad check"
python3 -c "import json,sys; json.load(open('$REPO/observability/grafana/dashboards/kaizen-swarm.json')); print('ok')" >/dev/null 2>&1 \
  && ok "dashboard JSON valido" || bad "dashboard JSON valido"
python3 -c "import importlib.util; s=importlib.util.spec_from_file_location('kzexp','$REPO/scripts/kaizen-exporter.py'); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)" >/dev/null 2>&1 \
  && ok "exporter importable" || bad "exporter importable"
jq -e '.processes.computer_use.stages.authorize.A | index("humano")' "$REPO/.kaizen/gov/governance.json" >/dev/null 2>&1 \
  && ok "computer_use con humano" || bad "computer_use con humano"
grep -q 'KO_DESKTOP_ENABLED=0' "$REPO/.kaizen/org/knowledge/business/COMPUTER-USE.md" \
  && ok "computer use desactivado por defecto" || bad "computer use desactivado por defecto"
( cd "$REPO" && scripts/kaizen-voice comment --type issue --topic "Prueba" --body "Cuerpo" >/dev/null 2>&1 ) \
  && ok "voice comment" || bad "voice comment"
( cd "$REPO" && scripts/kaizen-learn known add --agent qa --title "Fallo de prueba" --symptom "timeout" --fix "reintentar" --avoid "verificar antes" >/dev/null 2>&1 )
KG=$(cd "$REPO" && scripts/kaizen-learn known guard qa "timeout" 2>/dev/null)
case "$KG" in *RECUERDA*) ok "memoria de fallos";; *) bad "memoria de fallos";; esac
jq -e '.processes.decision.stages.challenge' "$REPO/.kaizen/gov/governance.json" >/dev/null 2>&1 \
  && ok "retador en decision" || bad "retador en decision"
jq -e '.["decisiones"].model == "opencode-go/subq-savant-1.4-free"' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 \
  && ok "equipo decisiones con modelo operativo" || bad "equipo decisiones con modelo operativo"
grep -q 'KO_GRAFANA_AGENT_USER=kaizen-agent' "$REPO/.kaizen/observability/observability.env" \
  && ok "usuario agente Grafana" || bad "usuario agente Grafana"
grep -q 'kaizen_sibling_project_stage' "$REPO/scripts/kaizen-exporter.py" \
  && ok "monitoreo de hermanos" || bad "monitoreo de hermanos"
bash -n "$REPO/scripts/grafana-bootstrap" "$REPO/scripts/kaizen-feedback" && ok "scripts monitoreo sintaxis" || bad "scripts monitoreo sintaxis"
( cd "$REPO" && scripts/kaizen-tokens check >/dev/null 2>&1 ) && ok "tokens check" || bad "tokens check"
rm -f /tmp/kz-test-ledger.jsonl  # aislamiento: ledger de prueba sin estado previo
KT=$(KT_LEDGER=/tmp/kz-test-ledger.jsonl bash -c "cd '$REPO' && scripts/kaizen-tokens record --agent qa --task t --input 10 --output 2 --cost 0.01 >/dev/null && scripts/kaizen-tokens snapshot" 2>/dev/null)
case "$KT" in *input_total=10*) ok "ledger tokens";; *) bad "ledger tokens";; esac
jq -e '.["finops-tokens"].model == "opencode-go/subq-savant-1.4-free"' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 \
  && ok "equipo finops con modelo operativo" || bad "equipo finops con modelo operativo"
grep -q 'kaizen_tokens_cost_usd' "$REPO/scripts/kaizen-exporter.py" && ok "metricas tokens" || bad "metricas tokens"
( cd "$REPO" && KR_DRY_RUN=1 scripts/kaizen-runtime work equipo-central >/dev/null 2>&1 ) && ok "work continuo" || bad "work continuo"
( cd "$REPO" && scripts/kaizen-knowledge check >/dev/null 2>&1 ) && ok "corpus check" || bad "corpus check"
( cd "$REPO" && scripts/kaizen-knowledge index >/dev/null 2>&1 ) && ok "corpus index" || bad "corpus index"
jq -e '.["normativa-corpus"].model == "opencode-go/subq-savant-1.4-free"' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 \
  && ok "equipo normativa con modelo operativo" || bad "equipo normativa con modelo operativo"
grep -q 'kaizen-knowledge cite-check' "$REPO/.kaizen/org/prompts/monitor-gaceta.md" \
  && ok 'agentes con deber de cita' || bad 'agentes con deber de cita'
# Tramo 5: cite-check reconoce IDs canonicos XX-NNN y rechaza inexistentes/nivel I.
printf 'cita PA-001 e ISO-001\n' > "$TMP/cite-ok.md"
( cd "$REPO" && scripts/kaizen-knowledge cite-check "$TMP/cite-ok.md" >/dev/null 2>&1 ) \
  && ok 'cite-check ids canonicos validos' || bad 'cite-check ids canonicos validos'
printf 'cita ZZ-999 inexistente\n' > "$TMP/cite-bad.md"
( cd "$REPO" && scripts/kaizen-knowledge cite-check "$TMP/cite-bad.md" >/dev/null 2>&1 ) \
  && bad 'cite-check rechaza inexistente' || ok 'cite-check rechaza inexistente'
printf 'cita PA-LEG-000 nivel I\n' > "$TMP/cite-alias.md"
( cd "$REPO" && scripts/kaizen-knowledge cite-check "$TMP/cite-alias.md" >/dev/null 2>&1 ) \
  && bad 'cite-check rechaza alias nivel I' || ok 'cite-check rechaza alias nivel I'
grep -q 'ADR-0041' "$REPO/.kaizen/RULES.md" && ok 'publicacion solo orquestador (ADR-0041)' || bad 'publicacion solo orquestador (ADR-0041)'
jq -e '([.permissions[] | select(.resource=="git push*" or .resource=="git merge*" or .resource=="git rebase*")] | length==3 and all(.[]; .effect=="deny"))' "$REPO/opencode.json" >/dev/null 2>&1 \
  && ok 'push merge rebase denegados en opencode.json' || bad 'push merge rebase denegados en opencode.json'
if grep -q 'Puedes hacer commit y push' "$REPO/.opencode/agents/qa.md" 2>/dev/null; then
  bad 'agente sin permiso de push'
else
  ok 'agente sin permiso de push'
fi
for s in kaizen-workspace kaizen-peer kaizen-remote; do
  [ -x "$REPO/scripts/$s" ] && ok "script $s" || bad "script $s"
done
bash -n "$REPO/scripts/kaizen-workspace" "$REPO/scripts/kaizen-peer" "$REPO/scripts/kaizen-remote" && ok "scripts pares sintaxis" || bad "scripts pares sintaxis"
( cd "$REPO" && scripts/kaizen-workspace init "$REPO" >/dev/null 2>&1 && scripts/kaizen-workspace check "$REPO" >/dev/null 2>&1 ) \
  && ok 'workspace externo' || bad 'workspace externo'
grep -q 'K-15' "$REPO/.kaizen/RULES.md" && ok 'regla no invasiva' || bad 'regla no invasiva'
for s in kaizen-whatsapp; do [ -x "$REPO/scripts/$s" ] && ok "script $s" || bad "script $s"; done
( cd "$REPO" && KN_WHATSAPP_MODE=bsp KAZEN_INBOX_HMAC_SECRET=secreto-de-prueba scripts/kaizen-whatsapp check >/dev/null 2>&1 ) && ok 'whatsapp oficial' || bad 'whatsapp oficial'
grep -q 'KN_WHATSAPP_ALLOW_UNOFFICIAL=0' "$REPO/.kaizen/team/notify.env" && ok 'sin cliente no oficial' || bad 'sin cliente no oficial'
grep -q 'ADR-0025' "$REPO/.opencode/agents/qa.md" 2>/dev/null && ok 'agente con política WhatsApp' || bad 'agente con política WhatsApp'
[ -x "$REPO/scripts/kaizen-welcome" ] && ok 'campaña bienvenida' || bad 'campaña bienvenida'
jq -e '.["whatsapp-onboarding"]' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 && ok 'equipo bienvenida' || bad 'equipo bienvenida'
for f in Dockerfile docker-compose.yml scripts/kaizen-docker scripts/docker-entrypoint.sh observability/prometheus-container.yml; do [ -f "$REPO/$f" ] && ok "docker $f" || bad "docker $f"; done
bash -n "$REPO/scripts/kaizen-docker" "$REPO/scripts/docker-entrypoint.sh" && ok 'docker sintaxis' || bad 'docker sintaxis'
# Tramo 4: CI hermetico y ratchet ampliado (sin supresiones ni escrituras globales).
! grep -rq '|| :' "$REPO/.github/workflows" && ! grep -rq 'continue-on-error' "$REPO/.github/workflows" \
  && ok 'workflows sin supresiones' || bad 'workflows sin supresiones'
grep -q 'contents: read' "$REPO/.github/workflows/kaizen-gates.yml" \
  && ok 'gates contents read' || bad 'gates contents read'
grep -q 'crates' "$REPO/.kaizen/config.env" && grep -q '"warnings_max"' "$REPO/.kaizen/baseline.json" \
  && ok 'ratchet ampliado con warnings' || bad 'ratchet ampliado con warnings'
[ -x "$REPO/scripts/kaizen-conflict" ] && ok 'script conflict' || bad 'script conflict'
grep -A2 'resource: "git push\*"' "$REPO/.opencode/agents/qa.md" 2>/dev/null | grep -q 'effect: "deny"' && ok 'push denegado en agente' || bad 'push denegado en agente'
# ADR-0048: allowlist segura de lectura/verificacion en politica y definiciones generadas.
jq -e '([.permissions[] | select(.resource=="git ls-remote*")] | length==1 and .[0].effect=="allow")' "$REPO/opencode.json" >/dev/null 2>&1 \
  && ok 'allowlist segura en opencode.json' || bad 'allowlist segura en opencode.json'
grep -A2 'resource: "git ls-remote\*"' "$REPO/.opencode/agents/qa.md" 2>/dev/null | grep -q 'effect: "allow"' \
  && ok 'allowlist segura en agente qa' || bad 'allowlist segura en agente qa'
grep -q 'git ls-remote' "$REPO/scripts/lib/opencode_agents.py" \
  && ok 'allowlist en la fuente del generador' || bad 'allowlist en la fuente del generador'
jq -e '([.permissions[] | select(.resource=="cargo test*")] | length==1 and .[0].effect=="allow")' "$REPO/opencode.json" >/dev/null 2>&1 \
  && ok 'allowlist cargo en opencode.json' || bad 'allowlist cargo en opencode.json'
grep -A2 'resource: "cargo test\*"' "$REPO/.opencode/agents/rust-porting-engineer.md" 2>/dev/null | grep -q 'effect: "allow"' \
  && ok 'allowlist cargo en agente rust' || bad 'allowlist cargo en agente rust'
# ADR-0048: el primario kaizen-equipo puede pushear ramas, nunca main (deny posterior y mas especifico).
grep -A2 'resource: "git push \*main\*"' "$REPO/.opencode/agents/kaizen-equipo.md" 2>/dev/null | grep -q 'effect: "deny"' \
  && ok 'primario sin push a main' || bad 'primario sin push a main'
[ -x "$REPO/scripts/kaizen-meta" ] && ok 'meta script' || bad 'meta script'
jq -e '.["meta-auditoria"] and .["direccion-ejecutiva"] and .["incentivos"]' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 && ok 'equipos nuevos' || bad 'equipos nuevos'
[ -x "$REPO/scripts/kaizen-incentive" ] && ok 'script incentivos' || bad 'script incentivos'
( cd "$REPO" && scripts/kaizen-incentive check >/dev/null 2>&1 ) && ok 'incentivos check' || bad 'incentivos check'
jq '.processes.change.stages = {"implement": {"R": ["dev1-core"]}}' "$REPO/.kaizen/gov/governance.json" > "$REPO/.kaizen/gov/tmp.json" \
  && mv "$REPO/.kaizen/gov/tmp.json" "$REPO/.kaizen/gov/governance.json"
( cd "$REPO" && python3 scripts/kaizen-gov check >/dev/null 2>&1 ) \
  && bad "gov detecta proceso sin A" || ok "gov detecta proceso sin A"
( cd "$REPO" && git checkout -- .kaizen/gov/governance.json )


[ -x "$REPO/scripts/kaizen-arch" ] && ok 'CLI copiloto arquitectura' || bad 'CLI copiloto arquitectura'
( cd "$REPO" && scripts/kaizen-arch check >/dev/null 2>&1 ) && ok 'copiloto 9 agentes' || bad 'copiloto 9 agentes'
( cd "$REPO" && scripts/kaizen-arch route "necesito un ADR para la arquitectura" 2>/dev/null | grep -q 'adr-author' ) && ok 'enrutamiento copiloto' || bad 'enrutamiento copiloto'
jq -e '.["arquitectura-copilot"]' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 && ok 'equipo copiloto' || bad 'equipo copiloto'
[ -f "$REPO/docs/kaizen/adr/0033-copiloto-arquitectura.md" ] && ok 'ADR-0033' || bad 'ADR-0033'

[ -x "$REPO/scripts/kaizen-orquesta" ] && ok 'CLI orquestacion' || bad 'CLI orquestacion'
( cd "$REPO" && scripts/kaizen-orquesta check >/dev/null 2>&1 ) && ok 'orquestacion 5 agentes' || bad 'orquestacion 5 agentes'
( cd "$REPO" && scripts/kaizen-orquesta plan "hacer un ADR de seguridad" 2>/dev/null | grep -q '"owner": "Humano' ) && ok 'plan con humano A' || bad 'plan con humano A'
jq -e '.["orquestacion-dinamica"]' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 && ok 'equipo orquestacion' || bad 'equipo orquestacion'

[ -x "$REPO/scripts/kaizen-devcommunity" ] && ok 'CLI comunidad desarrollo' || bad 'CLI comunidad desarrollo'
( cd "$REPO" && scripts/kaizen-devcommunity check >/dev/null 2>&1 ) && ok 'comunidad 6 agentes' || bad 'comunidad 6 agentes'
jq -e '.["comunidad-desarrollo"]' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 && ok 'equipo comunidad desarrollo' || bad 'equipo comunidad desarrollo'

[ -x "$REPO/scripts/kaizen-invoke" ] && ok 'CLI invocacion multi-cliente' || bad 'CLI invocacion multi-cliente'
( cd "$REPO" && scripts/kaizen-invoke check >/dev/null 2>&1 ) && ok 'clientes detectados' || bad 'clientes detectados'
# Tramo 7: con agy instalado, el chequeo debe contar 4 clientes (dry-run; el adaptador sigue no verificado).
if command -v agy >/dev/null 2>&1; then
  INV_OUT="$(cd "$REPO" && scripts/kaizen-invoke check 2>/dev/null)"
  printf '%s' "$INV_OUT" | grep -q '"count": 4' && printf '%s' "$INV_OUT" | grep -q '"agy": true' \
    && ok 'invoke cuenta agy (4 clientes)' || bad 'invoke cuenta agy (4 clientes)'
else
  ok 'invoke cuenta agy (no aplica sin agy)'
fi
( cd "$REPO" && scripts/kaizen-scout check >/dev/null 2>&1 ) && ok 'CLI investigacion' || bad 'CLI investigacion'
jq -e '.["investigacion-capacidades"]' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 && ok 'equipo investigacion' || bad 'equipo investigacion'

[ -x "$REPO/scripts/kaizen-vault" ] && ok 'CLI custodia secretos' || bad 'CLI custodia secretos'
( cd "$REPO" && scripts/kaizen-vault check >/dev/null 2>&1 ) && ok 'vault check' || bad 'vault check'
# F2-07 / ADR-0041: regresion del fallo abierto de cmd_redact (outbox equipo-b-vault-redact-fail-open).
TMPH="$TMP/vault-redact-home"; mkdir -p "$TMPH"
OUT="$(printf 'texto-sintetico-secreto\n' | KAZEN_VAULT_TEST_PASS=prueba HOME="$TMPH" "$REPO/scripts/kaizen-vault" redact 2>/dev/null)"; RC=$?
[ "$RC" -ne 0 ] && [ -z "$OUT" ] && ok 'redact falla cerrado' || bad 'redact falla cerrado'
# Tramo 3 (H-3/F2-04): un lote de autorizacion alterado no verifica ni permite.
( cd "$REPO" && bash contrib/fastpath/kaizen-authorize.sh create --id prueba-integridad --scope 'eval-test-cmd ' --days 1 --reason 'prueba sintetica' --evidence 'prueba tramo 3' >/dev/null 2>&1 ) \
  && ok 'lote de prueba creado' || bad 'lote de prueba creado'
( cd "$REPO" && bash contrib/fastpath/kaizen-authorize.sh verify prueba-integridad >/dev/null 2>&1 ) \
  && ok 'verify lote integro' || bad 'verify lote integro'
jq '.motivo="ALTERADO"' "$REPO/docs/kaizen/authorizations/records/prueba-integridad.json" > "$REPO/docs/kaizen/authorizations/records/prueba-integridad.tmp" \
  && mv "$REPO/docs/kaizen/authorizations/records/prueba-integridad.tmp" "$REPO/docs/kaizen/authorizations/records/prueba-integridad.json"
( cd "$REPO" && bash contrib/fastpath/kaizen-authorize.sh verify prueba-integridad >/dev/null 2>&1 ) \
  && bad 'verify lote alterado debe fallar' || ok 'verify lote alterado falla'
( cd "$REPO" && bash contrib/fastpath/kaizen-authorize.sh check "eval-test-cmd x" >/dev/null 2>&1 ) \
  && bad 'lote alterado no debe permitir' || ok 'lote alterado denegado'
# F0-03: un ADR nuevo con numero duplicado (>=0041) hace fallar --only policy.
printf '# ADR-0041 prueba A\n' > "$REPO/docs/kaizen/adr/0041-copia-prueba-a.md"
printf '# ADR-0041 prueba B\n' > "$REPO/docs/kaizen/adr/0041-copia-prueba-b.md"
( cd "$REPO" && scripts/kaizen check --only policy >/dev/null 2>&1 ) \
  && bad 'ADR duplicado >=0041 debe fallar policy' || ok 'ADR duplicado >=0041 falla policy'
rm -f "$REPO/docs/kaizen/adr/0041-copia-prueba-a.md" "$REPO/docs/kaizen/adr/0041-copia-prueba-b.md"
( cd "$REPO" && scripts/kaizen check --only policy >/dev/null 2>&1 ) \
  && ok 'policy sin duplicado nuevo' || bad 'policy sin duplicado nuevo'
grep -qiE 'chat nunca es un canal seguro|NO al chat' "$REPO/docs/kaizen/adr/0037-custodia-secretos-broker-humano.md" 2>/dev/null && ok 'ADR-0037' || bad 'ADR-0037'
jq -e '.["custodia-secretos"]' "$REPO/.kaizen/team/teams.json" >/dev/null 2>&1 && ok 'equipo custodia' || bad 'equipo custodia'

[ -x "$REPO/scripts/kaizen-doctor" ] && ok 'doctor instalacion' || bad 'doctor instalacion'
( cd "$REPO" && scripts/kaizen-doctor check >/dev/null 2>&1 ) && ok 'doctor check' || bad 'doctor check'
[ -x "$REPO/scripts/kaizen-whatsapp-bridge" ] && ok 'bridge whatsapp' || bad 'bridge whatsapp'
grep -q 'no instales nada en el repo' "$REPO/scripts/lib/opencode_agents.py" && ok 'gobernanza no invasiva' || bad 'gobernanza no invasiva'

# chat interactivo: ruta de proyecto dedicada, fuera del repo
[ -x "$REPO/scripts/chat-opencode" ] && ok 'script chat-opencode' || bad 'script chat-opencode'
CHAT_HOME="$TMP/chatdata"; CHAT_SLUG="test-$$"
export XDG_DATA_HOME="$CHAT_HOME"
( cd "$REPO" && scripts/chat-opencode init "$CHAT_SLUG" --agent qa >/dev/null 2>&1 ) && ok 'chat init' || bad 'chat init'
CHAT_D="$CHAT_HOME/kaizen-swarm/chat/$CHAT_SLUG"
[ -f "$CHAT_D/state.json" ] && ok 'chat state' || bad 'chat state'
[ -d "$CHAT_D/context" ] && [ -d "$CHAT_D/files" ] && [ -d "$CHAT_D/inbox" ] && ok 'chat carpetas' || bad 'chat carpetas'
[ "$(cd "$REPO" && scripts/chat-opencode path "$CHAT_SLUG")" = "$CHAT_D" ] && ok 'chat path' || bad 'chat path'
( cd "$REPO" && scripts/chat-opencode message "$CHAT_SLUG" 'mensaje de prueba' >/dev/null 2>&1 ) && ok 'chat message' || bad 'chat message'
grep -q 'mensaje de prueba' "$CHAT_D/transcript.md" && ok 'chat transcripcion' || bad 'chat transcripcion'
grep -q 'dato no confiable' "$CHAT_D/transcript.md" && ok 'chat etiqueta dato' || bad 'chat etiqueta dato'
( cd "$REPO" && scripts/chat-opencode context "$CHAT_SLUG" 'contexto de prueba' >/dev/null 2>&1 ) && ok 'chat context' || bad 'chat context'
grep -q 'contexto de prueba' "$CHAT_D/context/notes.md" && ok 'chat context file' || bad 'chat context file'
( cd "$REPO" && scripts/chat-opencode ask "$CHAT_SLUG" 'pregunta de prueba' > "$TMP/chat-ask.out" 2>/dev/null ) && ok 'chat ask dry-run' || bad 'chat ask dry-run'
grep -q '<chat_message>' "$TMP/chat-ask.out" && grep -q '</chat_message>' "$TMP/chat-ask.out" && ok 'chat delimitador' || bad 'chat delimitador'
grep -q 'No ejecutes comandos' "$TMP/chat-ask.out" && ok 'chat guardrails' || bad 'chat guardrails'
( cd "$REPO" && scripts/chat-opencode check "$CHAT_SLUG" >/dev/null 2>&1 ) && ok 'chat check' || bad 'chat check'
[ -f "$CHAT_HOME/kaizen-swarm/workspaces/$(printf '%s' "$CHAT_D" | sha256sum | cut -c1-16)/manifest.json" ]   && ok 'chat workspace registrado' || bad 'chat workspace registrado'
unset XDG_DATA_HOME

# C1-C5: controles del canal remoto
grep -q 'hmac.compare_digest' "$REPO/scripts/kaizen-inbox.py" && ok 'C1 HMAC buzón' || bad 'C1 HMAC buzón'
grep -q 'trust: untrusted' "$REPO/scripts/kaizen-inbox.py" && ok 'C3 confianza del mensaje' || bad 'C3 confianza del mensaje'
grep -q 'Instrucción de El Presidente' "$REPO/scripts/kaizen-inbox.py" && bad 'C3 rótulo falso' || ok 'C3 sin rótulo falso'
grep -q 'KN_CHANNELS:=file' "$REPO/scripts/kaizen-notify" && ok 'C4 egress opt-in' || bad 'C4 egress opt-in'
grep -q -- '-fsS' "$REPO/scripts/kaizen-notify" && ok 'C4 curl -f' || bad 'C4 curl -f'
grep -q 'case "$KN_WHATSAPP_MODE"' "$REPO/scripts/kaizen-whatsapp" && ok 'C5 modo BSP' || bad 'C5 modo BSP'
grep -q 'E.164:' "$REPO/scripts/kaizen-whatsapp" && bad 'C5 número impreso' || ok 'C5 número oculto'
grep -q 'bsp-cloud-webhook' "$REPO/scripts/kaizen-whatsapp" && ok 'C5 modo cloud' || bad 'C5 modo cloud'
mkdir -p "$TMP/proj/decisions"
printf '{\n  "id": "H-1",\n  "status": "ack"\n}\n{\n  "id": "H-2",\n  "status": "open"\n}\n' > "$TMP/proj/handoffs.jsonl"
python3 - "$REPO" "$TMP/proj/handoffs.jsonl" <<'PYTEST'
import sys, importlib.util
spec=importlib.util.spec_from_file_location('exp',sys.argv[1]+'/scripts/kaizen-exporter.py')
m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
objs=m.load_json_objects(sys.argv[2])
assert [o['id'] for o in objs]==['H-1','H-2'], objs
PYTEST
[ $? = 0 ] && ok 'exporter JSONL multi-linea' || bad 'exporter JSONL multi-linea'

grep -q 'KI_HMAC_SECRET_VAR' "$REPO/scripts/kaizen-inbox" && ok 'HMAC enlazado' || bad 'HMAC enlazado'
mkdir -p "$TMP/xdgcfg/kaizen-swarm"
printf '%s\n' 'KAZEN_INBOX_HMAC_SECRET=secreto-de-prueba' 'KAZEN_WEBHOOK_URL=https://example.invalid/hook' 'KAZEN_WEBHOOK_SECRET=secreto-de-prueba' > "$TMP/xdgcfg/kaizen-swarm/bridge.env"
chmod 600 "$TMP/xdgcfg/kaizen-swarm/bridge.env"
export XDG_CONFIG_HOME="$TMP/xdgcfg"
( cd "$REPO" && scripts/kaizen-whatsapp diagnose ) > "$TMP/bridge.out" 2>&1 && grep -q 'hmac(KAZEN_INBOX_HMAC_SECRET): configurado' "$TMP/bridge.out" && ok 'bridge.env local leído' || bad 'bridge.env local leído'
unset XDG_CONFIG_HOME

( cd "$REPO" && scripts/kaizen-whatsapp diagnose ) > "$TMP/diag.out" 2>&1 && grep -q 'presencia' "$TMP/diag.out" && ok 'diagnóstico sin valores' || bad 'diagnóstico sin valores'

# flujo continuo de actualización
[ -x "$REPO/scripts/kaizen-sync" ] && ok 'script kaizen-sync' || bad 'script kaizen-sync'
export XDG_CONFIG_HOME="$TMP/xdgcfg" XDG_DATA_HOME="$TMP/xdgdata"
git -C "$REPO" update-ref refs/remotes/origin/main HEAD
( cd "$REPO" && scripts/kaizen-sync status ) > "$TMP/sync-status.out" 2>&1 && grep -q '^version=' "$TMP/sync-status.out" && ok 'sync status' || bad 'sync status'
( cd "$REPO" && scripts/kaizen-sync run ) > "$TMP/sync-dry.out" 2>&1 && grep -q 'dry-run' "$TMP/sync-dry.out" && ok 'sync dry-run' || bad 'sync dry-run'
( cd "$REPO" && scripts/kaizen-sync run --apply > "$TMP/sync.out" 2>&1 ) && ok 'sync apply' || bad 'sync apply'
[ -s "$TMP/xdgdata/kaizen-swarm/sync.jsonl" ] && ok 'sync auditoría' || bad 'sync auditoría'
mkdir -p "$TMP/xdgdata/kaizen-swarm/workspaces/otro-proyecto"
jq -n --arg repo /otro/repo --arg v 0.0.1 --arg mode external-non-invasive '{repo:$repo,version:$v,mode:$mode}' > "$TMP/xdgdata/kaizen-swarm/workspaces/otro-proyecto/manifest.json"
( cd "$REPO" && scripts/kaizen-sync check > "$TMP/sync-check.out" 2>&1 ) && ok 'sync check' || bad 'sync check'
( cd "$REPO" && scripts/kaizen-sync install-hook --apply > "$TMP/sync-hook.out" 2>&1 ) && ok 'sync hook' || bad 'sync hook'
[ -x "$REPO/.git/hooks/post-merge" ] && ok 'hook post-merge' || bad 'hook post-merge'
unset XDG_CONFIG_HOME XDG_DATA_HOME
# F1 — nucleo madre y anti-degradacion (ADR-0050/0051 aceptados por El Presidente).
[ -f "$REPO/.kaizen/org/core/KAIZEN-CORE.md" ] && ok 'F1 existe KAIZEN-CORE' || bad 'F1 existe KAIZEN-CORE'
[ "$(sha256sum "$REPO/.kaizen/org/core/KAIZEN-CORE.md" | cut -d' ' -f1)" = "$(awk '{print $1}' "$REPO/.kaizen/org/core/CORE.sha256")" ] \
  && ok 'F1 hash canonico del nucleo' || bad 'F1 hash canonico del nucleo'
TMPG="$(mktemp -d)"
python3 "$REPO/scripts/lib/opencode_agents.py" "$TMPG" >/dev/null 2>&1
core_missing=0
for f in "$TMPG"/*.md; do
  [ "$(grep -c 'KAIZEN-CORE:BEGIN' "$f")" = 1 ] || core_missing=$((core_missing + 1))
done
[ "$core_missing" = 0 ] && ok 'F1 bloque en toda definicion generada' || bad 'F1 bloque en toda definicion generada'
[ "$(find "$TMPG" -name '*.md' | wc -l)" -ge 95 ] && ok 'F1 95+ definiciones generadas' || bad 'F1 95+ definiciones generadas'
# Regresion del hallazgo qa/3049678350: apply ordena por recurrencia, no por titulo.
mkdir -p "$REPO/.kaizen/learning/lessons/qa"
cat > "$REPO/.kaizen/learning/lessons/qa/2026-01-001-failure.md" <<'EOF'
---
fingerprint: fp-recurrencia-baja
agent: qa
kind: failure
title: MENOR_RECURRENCIA
occurrences: 1
applied: false
---

## Qué aprendimos
mensaje de baja recurrencia
EOF
cat > "$REPO/.kaizen/learning/lessons/qa/2026-01-002-failure.md" <<'EOF'
---
fingerprint: fp-recurrencia-alta
agent: qa
kind: failure
title: MAYOR_RECURRENCIA
occurrences: 5
applied: false
---

## Qué aprendimos
mensaje de alta recurrencia
EOF
( cd "$REPO" && scripts/kaizen-learn apply qa ) >/dev/null 2>&1
python3 - "$REPO/.kaizen/org/prompts/qa.md" <<'PYTEST'
import sys
s=open(sys.argv[1],encoding='utf-8').read()
assert 'MAYOR_RECURRENCIA' in s and 'MENOR_RECURRENCIA' in s, 'lecciones no aplicadas'
assert s.index('MAYOR_RECURRENCIA') < s.index('MENOR_RECURRENCIA'), 'orden por recurrencia incorrecto'
PYTEST
[ $? = 0 ] && ok 'F1 learn apply ordena por recurrencia' || bad 'F1 learn apply ordena por recurrencia'

# DD-01..DD-06 y Fase 8: registro documents, sin activacion de reglas ni modos.
for dd in DD-01 DD-02 DD-03 DD-04 DD-05 DD-06; do
  grep -q "$dd" "$REPO/docs/kaizen/KAIZEN-DECISIONES-OPERATIVAS.md" && ok "operativas $dd registrada" || bad "operativas $dd registrada"
done
grep -q 'El Presidente: ____________________' "$REPO/docs/kaizen/KAIZEN-DECISIONES-OPERATIVAS.md" && ok 'operativas bloque de firma en blanco' || bad 'operativas bloque de firma en blanco'
grep -q '^Estado: aceptado' "$REPO/docs/kaizen/adr/0056-decisiones-operativas.md" && ok 'ADR-0056 aceptado' || bad 'ADR-0056 aceptado'
grep -q 'Angel Nereira' "$REPO/docs/kaizen/adr/0056-decisiones-operativas.md" && ok 'ADR-0056 firmado' || bad 'ADR-0056 firmado'
grep -q 'Angel Nereira' "$REPO/docs/kaizen/adr/0053-modos-de-autonomia.md" && ok 'ADR-0053 firmado' || bad 'ADR-0053 firmado'
grep -q '### Fase 8' "$REPO/docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md" && grep -q 'Gate F8' "$REPO/docs/kaizen/DECLARACION-EJECUTORA-CORE-MADRE.md" && ok 'Fase 8 con gate' || bad 'Fase 8 con gate'
grep -q 'OP-016' "$REPO/.kaizen/team/projects/core-madre/research/fuentes-operativas.md" && ok 'fuentes operativas con correcciones' || bad 'fuentes operativas con correcciones'
# Ninguna derogacion se aplico: las reglas y denylists siguen vigentes.
grep -q '^## S-2 El agente no toca credenciales' "$REPO/.kaizen/security/SECURITY-RULES.md" && ok 'S-2 sigue vigente' || bad 'S-2 sigue vigente'
grep -q '^## S-12 Secreto filtrado' "$REPO/.kaizen/security/SECURITY-RULES.md" && ok 'S-12 sigue vigente' || bad 'S-12 sigue vigente'
grep -q 'no se permite push' "$REPO/contrib/fastpath/kaizen-authorize.sh" && ok 'denylist de push vigente' || bad 'denylist de push vigente'
grep -q 'KZ_AUTONOMY_MODE' "$REPO/docs/kaizen/adr/0053-modos-de-autonomia.md" && ok 'interruptor de modo documentado' || bad 'interruptor de modo documentado'

# Preparacion de Fase 8: artefactos disenados, sin instalacion ni activacion.
[ -f "$REPO/.kaizen/team/projects/core-madre/research/f8-casos-aceptacion.md" ] && ok 'F8 casos de aceptacion disenados' || bad 'F8 casos de aceptacion disenados'
[ -f "$REPO/.kaizen/team/projects/core-madre/research/f8-piezas-borrador.md" ] && ok 'F8 piezas como borrador' || bad 'F8 piezas como borrador'
grep -q 'OP-016' "$REPO/.kaizen/team/projects/core-madre/research/fuentes-operativas.md" && grep -q 'v3.13.3' "$REPO/.kaizen/team/projects/core-madre/research/fuentes-operativas.md" && ok 'F8 pins publicados registrados' || bad 'F8 pins publicados registrados'
[ ! -d "$REPO/.kaizen/skills" ] && ok 'F8 skills no instaladas' || bad 'F8 skills no instaladas'
[ ! -f "$REPO/.kaizen/org/prompts/infra-operator.md" ] && ok 'F8 agente infra-operator no creado' || bad 'F8 agente infra-operator no creado'
[ ! -f "$REPO/.kaizen/org/prompts/shell-expert.md" ] && ok 'F8 agente shell-expert no creado' || bad 'F8 agente shell-expert no creado'
grep -q 'KZ_AUTONOMY_MODE' "$REPO/docs/kaizen/adr/0053-modos-de-autonomia.md" && ok 'F8 interruptor documentado' || bad 'F8 interruptor documentado'

printf '\n%d pruebas pasadas, %d fallidas\n' "$PASS" "$FAILN"
[ "$FAILN" = 0 ]
