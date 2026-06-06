#!/usr/bin/env bash
# ZISHRINK-RS.1 all-IANA-releases FULL-CHAIN campaign.
#
# For every signed tzdb-*.tar.lz that ships BOTH ziguard.awk and zishrink.awk,
# run the real producer chain and compare:
#
#   ziguard.awk (release) -> main.zi
#   then over that main.zi:
#     awkR  = the release's OWN zishrink.awk      (the "real zishrink")
#     awk26 = the pinned 2026b zishrink.awk        (the script zishrink-rs ports)
#     rs    = zishrink-rs                          (the Rust port)
#
#   Dimension A (port fidelity)       : rs == awk26   -> must hold for ALL releases
#   Dimension B (reproduces release)  : rs == awkR    -> holds where script unchanged
#   Distributed match (gold standard) : rs == the tzdata.zi shipped in the bundle (if any)
#   Validity                          : reference zic compiles rs output (exit 0, N files)
set -u
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
LAB=$ROOT/lab/releases
WORK=$LAB/work
ZISHRINK26=$ROOT/lab/admit/tzdb-2026b/zishrink.awk     # sha256 ff6e7e88…
Z26_SHA=$(sha256sum "$ZISHRINK26" | cut -c1-12)
RSBIN=$ROOT/target/release/zishrink-rs
TSV=$LAB/releases.tsv
LOG=$LAB/run.log
mkdir -p "$WORK"; : > "$LOG"
printf 'release\tbundle_sha256\tsig\tzishrink_sha\tscript_eq_2026b\tA_port_fidelity\tB_reproduces\tB_diff\tdistributed_match\tzic_compiles\tclassification\n' > "$TSV"
log(){ echo "$@" | tee -a "$LOG"; }

BUNDLES=$(curl -s https://data.iana.org/time-zones/releases/ | grep -oE 'tzdb-[0-9]{4}[a-z]?\.tar\.lz' | sort -u)
total=$(echo "$BUNDLES" | wc -l)
log "campaign start: $total bundles; 2026b zishrink.awk sha=$Z26_SHA"

i=0
for b in $BUNDLES; do
  i=$((i+1)); rel=${b#tzdb-}; rel=${rel%.tar.lz}; d="$WORK/tzdb-$rel"
  log "[$i/$total] $rel"
  curl -sf -o "$WORK/$b" "https://data.iana.org/time-zones/releases/$b" || { log "  fetch FAIL"; continue; }
  curl -sf -o "$WORK/$b.asc" "https://data.iana.org/time-zones/releases/$b.asc" 2>/dev/null
  bsha=$(sha256sum "$WORK/$b" | cut -c1-16)
  sig=unverified; [ -f "$WORK/$b.asc" ] && { gpg --verify "$WORK/$b.asc" "$WORK/$b" >/dev/null 2>&1 && sig=GOODSIG || sig=BADSIG; }
  rm -rf "$d"; bsdtar -xf "$WORK/$b" -C "$WORK" 2>/dev/null || { log "  extract FAIL"; continue; }
  [ -d "$d" ] || d=$(find "$WORK" -maxdepth 1 -type d -name "tzdb-$rel*" | head -1)

  if [ ! -f "$d/zishrink.awk" ]; then
    printf '%s\t%s\t%s\t-\t-\t-\t-\t-\t-\t-\t%s\n' "$rel" "$bsha" "$sig" "no_zishrink_predates_tool" >> "$TSV"
    log "  no zishrink.awk"; rm -f "$WORK/$b" "$WORK/$b.asc"; rm -rf "$d"; continue
  fi
  zsha=$(sha256sum "$d/zishrink.awk" | cut -c1-12)
  script_eq=$([ "$zsha" = "$Z26_SHA" ] && echo yes || echo no)
  if [ ! -f "$d/ziguard.awk" ]; then
    printf '%s\t%s\t%s\t%s\t%s\t-\t-\t-\t-\t-\t%s\n' "$rel" "$bsha" "$sig" "$zsha" "$script_eq" "zishrink_predates_ziguard_chain" >> "$TSV"
    log "  has zishrink but no ziguard (pre-full-chain era)"; rm -f "$WORK/$b" "$WORK/$b.asc"; rm -rf "$d"; continue
  fi

  ver=$(cat "$d/version" 2>/dev/null)
  redo=$(cd "$d" && make -s --eval 'zg:; @printf "%s" "$(REDO)"' zg 2>/dev/null); [ -z "$redo" ] && redo=posix_only
  tdata=$(cd "$d" && make -s --eval 'zg:; @printf "%s" "$(TDATA)"' zg 2>/dev/null)
  [ -z "$tdata" ] && for f in africa antarctica asia australasia europe northamerica southamerica etcetera factory pacificnew backward systemv; do [ -f "$d/$f" ] && tdata="$tdata $f"; done
  deps="ziguard.awk$(printf ' %s' $tdata) zishrink.awk"

  # 1) main.zi via the release's own ziguard.awk
  ( cd "$d" && awk -v DATAFORM=main -v PACKRATDATA='' -v PACKRATLIST='' -f ziguard.awk $tdata ) > "$WORK/main.zi" 2>/dev/null
  # 2) the three zishrink variants over that main.zi
  ( cd "$d" && LC_ALL=C awk -v dataform=main -v deps="$deps" -v redo="$redo" -v version="$ver" -f zishrink.awk "$WORK/main.zi" ) > "$WORK/td_awkR.zi" 2>/dev/null
  ( cd "$d" && LC_ALL=C awk -v dataform=main -v deps="$deps" -v redo="$redo" -v version="$ver" -f "$ZISHRINK26" "$WORK/main.zi" ) > "$WORK/td_awk26.zi" 2>/dev/null
  "$RSBIN" --dataform main --deps "$deps" --redo "$redo" --version "$ver" "$WORK/main.zi" > "$WORK/td_rs.zi" 2>/dev/null

  A=$(cmp -s "$WORK/td_rs.zi" "$WORK/td_awk26.zi" && echo yes || echo no)
  if cmp -s "$WORK/td_rs.zi" "$WORK/td_awkR.zi"; then B=yes; bdiff=0; else B=no; bdiff=$(diff "$WORK/td_awkR.zi" "$WORK/td_rs.zi" | grep -c '^[<>]'); fi
  # gold standard: bundle's distributed tzdata.zi
  if [ -f "$d/tzdata.zi" ]; then dist=$(cmp -s "$WORK/td_rs.zi" "$d/tzdata.zi" && echo MATCH || echo differ); else dist=not_shipped; fi
  # validity: reference zic compiles rs output
  rm -rf "$WORK/zic"; if command -v zic >/dev/null && zic -d "$WORK/zic" "$WORK/td_rs.zi" >/dev/null 2>&1; then zc=$(find "$WORK/zic" -type f | wc -l); else zc=no; fi

  if [ "$A" = no ]; then cls=PORT_BUG_investigate
  elif [ "$B" = yes ]; then cls=reproduces_release_exactly
  elif [ "$script_eq" = no ]; then cls=script_evolution_expected
  else cls=UNEXPECTED_same_script_diff; fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$rel" "$bsha" "$sig" "$zsha" "$script_eq" "$A" "$B" "$bdiff" "$dist" "$zc" "$cls" >> "$TSV"
  log "  eq=$script_eq A=$A B=$B bdiff=$bdiff dist=$dist zic=$zc -> $cls"
  rm -f "$WORK/$b" "$WORK/$b.asc" "$WORK"/*.zi; rm -rf "$d" "$WORK/zic"
done

log "=== done ==="
awk -F'\t' 'NR>1{c[$11]++} END{for(k in c)printf "  %-34s %d\n",k,c[k]}' "$TSV" | tee -a "$LOG"
log "Dimension A (rs==2026b-zishrink) failures: $(awk -F"\t" 'NR>1 && $6=="no"{n++} END{print n+0}' "$TSV")"
log "Distributed-tzdata.zi MATCH count: $(awk -F"\t" 'NR>1 && $9=="MATCH"{n++} END{print n+0}' "$TSV")"
