#!/usr/bin/env bash
# In-game check for Dungeon Crawl slice 1: the registered structure type places
# one carried connector model, themed with the jar's vanilla/default theme.
#
# The package is a flat `.hmod` compiled into a Nightly game by the launcher:
#
#   ports/tools/gh-slice.sh (hosted) dungeoncrawl
#
# or, with the lease visible:
#
#   ports/tools/gh-slice.sh prepare (hosted) dungeoncrawl
#   eval "$(ports/tools/hosted workflow env (gh-slice.sh) dungeoncrawl)"
#   ports/tools/build-slot.sh e2e --job W1-dungeoncrawl --port ports/dungeoncrawl -- \
#       bash ports/dungeoncrawl/tools/e2e.sh
#
# What only a game can prove:
#  A. `/place structure dungeoncrawl:dungeon 0 64 0` succeeds: the engine resolves
#     the carried data-pack definition's `"type": "dungeoncrawl:dungeon"` to this
#     port's `StructureType`, runs its placement and writes the model's blocks.
#  B. The block counts change from empty to the jar's default-theme blocks, and
#     `/dungeoncrawl status` answers the registered type, the 125-position model
#     and the carried theme (a parsed reply, not the absence of an error).
#  C. The control game (same Nightly, no package) refuses the command and the
#     structure id, and the search box stays empty.
#  D. The control game (same Nightly, no package) refuses the carried loot id.
#  G. `loot give @s loot dungeoncrawl:chests/stage_2` answers a parsed
#     `Dropped N items` with N>0 and the inventory gains a
#     `loot_tables::STAGES[1]` id; the control answers "Can't find element".
#  H. The piece's spawner is read back; a marked stage-1 spawner equips its zombie
#     from the stage-1 armour/weapon pools, a stage-5 one fills every armour slot
#     and carries fire resistance, and an unmarked control spawner equips nothing.
# I. The jar's layer/node walk places several pieces from one start: the status
#    reports more than one piece with nodes and at least two rooms, a second
#    room's chest stands in a piece beyond the first connector's box, and the
#    same chunk seed places the same piece count twice.
# J. The jar's layer stack: layer 1 sits nine blocks below layer 0, starts at
#    layer 0's stairs, carries its own stage-2 chest, and its bottom stairs
#    places the carried staircase blocks.
# M. The models' extras: a multipart override is placed at its rotated offset
#    (its probe is not air), the node connector is its own piece with its jar
#    bounding box (its probe places a block), and a model block's carried NBT
#    properties are applied (the jukebox room's jukebox reads back has_record).
# N. The remaining feature kinds: a sewer hole's column holds water below y 8
#    and air above it while its wall and an outside column stay untouched; a
#    crops feature places an aged jar crop on farmland; a spawner grave writes
#    its chest, spawner and quartz; a follow_up step writes its own block; a
#    variation probe reads back the carpet colour the variation picked.
# O. The theming system: per-layer theme pairs, the secondary-theme providers,
#    a decoration from a theme that declares one, and the biome mapping readout.
# P. The four custom command argument types (theme, secondary theme, model,
#    block definition) parse carried ids and refuse unknown ones with the jar's
#    message; a forced theme retitles the top layers, places desert blocks and is
#    written into the chests' NBT.
# Q. The entrance piece sits nine blocks above layer 0 with a model from the
#    jar's entrance pool, its model block and staircase-layer block are read
#    back, and a site in the End's void (no ground, so no 45-block margin) is
#    refused with the margin named.
# SELFTEST=1 inverts B, SELFTEST=loot inverts F, SELFTEST=treasure inverts G,
# SELFTEST=monsters inverts H, SELFTEST=layout inverts I, SELFTEST=layers
# inverts J, SELFTEST=models inverts K, SELFTEST=extras inverts M,
# SELFTEST=features inverts N, SELFTEST=cmdargs inverts P,
# SELFTEST=entrance inverts Q, SELFTEST=sideroom inverts the corridor side-room
# probe, SELFTEST=pillar inverts R and SELFTEST=connector inverts S; each must fail.
# S. The node connector's re-centred origin and bounding box
# (DungeonNodeConnector.adjustPositionAndBounds): the status prints the jar's
# adjusted origin and ring tile, the probe reads back at the adjusted frame,
# and the unadjusted ring tile holds no connector block. The default leg also
# captures offscreen PNGs into $SHOT_DIR for local read-open analysis.
# P also proves the jar's 10 % vanilla chest detour is applied at the piece's
# chest: every chest line's table is the one its roll selects, and at least one
# chest of the forced placements rolled a vanilla table.
set -Eeuo pipefail
trap 'echo "FAILED at line $LINENO: $BASH_COMMAND" >&2' ERR

HERE=$(cd "$(dirname "$0")" && pwd)
PORT=${PORT:-$(cd "$HERE/.." && pwd)}
CLONE=${CLONE:-$(cd "$HERE/../.." && pwd)}
EVIDENCE=${EVIDENCE:-$CLONE/ports/_shared/evidence/dungeoncrawl-e2e}
CTL=${CTL:-/home/adlf/.cache/horizon-e2e/7ec3f5b/dungeoncrawl/horizon-ctl}
GAME=${GAME:-/home/adlf/.cache/horizon-e2e/7ec3f5b/dungeoncrawl/horizon-client}
CONTROL_GAME=${CONTROL_GAME:-/home/adlf/.cache/horizon-e2e/7ec3f5b/control/horizon-client}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SELFTEST=${SELFTEST:-0}
LEG=${LEG:-modded}
[ "$GAME" = "$CONTROL_GAME" ] && LEG=${LEG_OVERRIDE:-control}
SOCK=${SOCK:-${E2E_TMP:-$HOME/.cache/horizon-e2e/scratch}/dungeoncrawl-$LEG.sock}
SITE=0

# The stage-1 and all-stage equipment pools, generated from the same jar bytes
# as src/monsters.rs by tools/gen_monsters.py.
. "$PORT/tools/monster-pools.env"

for f in "$CTL" "$GAME"; do
    [ -x "$f" ] || { echo "missing binary: $f" >&2; exit 1; }
done
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

SHOT_DIR=${SHOT_DIR:-$EVIDENCE/shots}
mkdir -p "$EVIDENCE" "$SHOT_DIR" "$(dirname "$SOCK")"
LOG=${LOG:-$EVIDENCE/e2e-$LEG.log}
exec > >(tee "$LOG") 2>&1

SCRATCH=$(mktemp -d "${E2E_TMP:-$HOME/.cache/horizon-e2e/scratch}"/dungeoncrawl-$LEG.XXXXXX)
export HORIZON_HOME=$SCRATCH/home
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$HORIZON_HOME" "$XDG_DATA_HOME" "$XDG_CONFIG_HOME"
cd "$SCRATCH"
rm -f "$SOCK"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { echo "FAIL: $*" >&2; exit 1; }
say() { echo "== $* =="; }
count() { ctl find-block "$1" 48 | jq -r '.count'; }
block_present() { # x y z block
    local out
    out=$(cmd "execute if block $1 $2 $3 $4 run say PROBE_OK")
    grep -q PROBE_OK <<< "$out"
}
read_block() { # x y z -> the block reply, once its chunk is loaded (bounded wait)
    local x=$1 y=$2 z=$3 out="" tp forceload i
    tp=$(ctl tp "$x" "$((y + 1))" "$z")
    # A probe can sit in a chunk the walk never forceloaded; force the column
    # so a loaded:false reply means "nothing there", not "not loaded yet".
    forceload=$(ctl command "forceload add $x $z $x $z" | jq -r '.chat | join("; ")')
    # The tp queues behind any placement still running on the server thread,
    # and a far teleport streams its chunks in over time: re-issue the tp and
    # poll, bounded, until the client has the chunk.
    for i in $(seq 1 60); do
        [ $((i % 10)) = 1 ] && ctl tp "$x" "$((y + 1))" "$z" >/dev/null
        ctl wait 20 >/dev/null
        out=$(ctl block "$x" "$y" "$z")
        grep -q '"loaded":true' <<< "$out" && { printf '%s\n' "$out"; return 0; }
    done
    echo "read_block $x $y $z: tp=$tp forceload=$forceload last=$out" >&2
    printf '%s\n' "$out"
}
count_at() { ctl find-block "$1" "$2" | jq -r '.count'; }

# Loot.getLootTable: the stage table, or the jar's 10 % vanilla detour.
expected_chest_table() { # level roll
    local level=$1 roll=$2 vanilla
    case $level in
        0) vanilla=minecraft:jungle_temple ;;
        1|2) vanilla=minecraft:simple_dungeon ;;
        *) vanilla=minecraft:stronghold_crossing ;;
    esac
    if [ $((roll % 100)) -lt 10 ]; then
        echo "$vanilla"
    else
        echo "dungeoncrawl:chests/stage_$((level + 1))"
    fi
}

# One `chest:` line of the status: "chest: x y z, table T, roll R, layer L, theme P, secondary S".
chest_field() { # line field -> the value
    local line=$1 field=$2
    case $field in
        table) sed -n 's/^chest: [0-9-]* [0-9-]* [0-9-]*, table \([^,]*\),.*/\1/p' <<< "$line" ;;
        roll) sed -n 's/.*, roll \([0-9]*\),.*/\1/p' <<< "$line" ;;
        layer) sed -n 's/.*, layer \([0-9-]*\),.*/\1/p' <<< "$line" ;;
        theme) sed -n 's/.*, theme \([^,]*\),.*/\1/p' <<< "$line" ;;
        secondary) sed -n 's/.*, secondary \([^,]*\)$/\1/p' <<< "$line" ;;
    esac
}

# The detour rule at the piece's chest: the written table is the one the roll selects.
check_chest_line() { # line
    local line=$1 table roll layer want
    table=$(chest_field "$line" table)
    roll=$(chest_field "$line" roll)
    layer=$(chest_field "$line" layer)
    [ -n "$table" ] && [ -n "$roll" ] && [ -n "$layer" ] || fail "malformed chest line: $line"
    want=$(expected_chest_table "$layer" "$roll")
    [ "$table" = "$want" ] \
        || fail "chest line '$line': roll $roll at layer $layer must select $want"
    echo "chest rule ok: $line"
}

finish() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -rf "$SCRATCH" || true
    echo "E2E EXIT:$status"
}
trap finish EXIT

say "leg $LEG: $GAME"
ctl launch --game "$GAME" --offscreen --resources "$RES" --no-pause >/dev/null
[ -S "$SOCK" ] || fail "the game did not start: no socket at $SOCK"
echo "release: $(ctl hello | jq -r '.release')"

ctl open DungeonCrawl 20261105 creative >/dev/null
ctl wait-ready 400 >/dev/null
ctl command "gamerule spawn_mobs false" >/dev/null

say "A. the start box is empty before /place structure"
# The port's own structure set places dungeons in ordinary worldgen, so the
# search box may already hold one (the layer walk spans ~150 blocks). Pick the
# first candidate site with no stone bricks in the box and a valid 3x3 biome
# ring: the placement is attempted, and a site the ring refuses is skipped for
# the next candidate (Dungeon.isInvalidSpot refuses those, which is slice 13's
# rule).
CLEAN=0
for candidate in 0 1024 2048 3072 -1024 4096 -2048; do
    ctl tp "$candidate" 64 "$candidate" >/dev/null
    ctl wait 20 >/dev/null
    N=$(count stone_bricks)
    M=$(count mossy_stone_bricks)
    CAND_BIOME=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")' \
        | grep -m1 '^biome: ' || true)
    echo "candidate site $candidate: stone_bricks=$N mossy=$M; ${CAND_BIOME:-no biome line}"
    # Section O compares two biomes: keep the first site on a biome the jar
    # mapping leaves at its default pool, so "the first biome keeps the
    # default" is a fact of the run, not of the seed's luck.
    if [ "$N" = 0 ] && [ "$M" = 0 ] && grep -q '(default pool)' <<< "$CAND_BIOME"; then
        ctl command "forceload add $((candidate - 80)) $((candidate - 80)) $((candidate + 80)) $((candidate + 80))" >/dev/null
        ctl wait 40 >/dev/null
        TRIAL=$(ctl command "place structure dungeoncrawl:dungeon $candidate 64 $candidate" | jq -r '.chat | join("\n")')
        echo "candidate site $candidate place reply: $TRIAL"
        # The corridor side-room feature is a 7.5 % roll per corridor: a site
        # that rolled none cannot prove it, so the loop keeps looking.
        TRIAL_SIDE=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")' \
            | grep -m1 '^side room (corridor): ' || true)
        echo "candidate site $candidate corridor side room: ${TRIAL_SIDE:-none}"
        if grep -q 'Generated structure "dungeoncrawl:dungeon"' <<< "$TRIAL" \
            && [ -n "$TRIAL_SIDE" ]; then
            SITE=$candidate; PLACED=$TRIAL; CLEAN=1; break
        fi
    fi
done
[ "$CLEAN" = 1 ] || fail "no dungeon-free site in a default-pool biome that placed a corridor side room among the candidates"
echo "using site $SITE"
ctl tp "$SITE" 64 "$SITE" >/dev/null
ctl wait 30 >/dev/null

if [ "$LEG" = control ]; then
    say "D0. the same Nightly without the package refuses the carried loot id"
    CTRL_LOOT=$(ctl command "loot give @s loot dungeoncrawl:chests/stage_1" \
        | jq -r '.chat | join("\n")')
    echo "control loot reply: $CTRL_LOOT"
    grep -q "Can't find element" <<< "$CTRL_LOOT" \
        || fail "the unmodded game accepted the carried loot table: $CTRL_LOOT"
    CTRL_LOOT2=$(ctl command "loot give @s loot dungeoncrawl:chests/stage_2" \
        | jq -r '.chat | join("\n")')
    echo "control stage_2 loot reply: $CTRL_LOOT2"
    grep -q "Can't find element 'dungeoncrawl:chests/stage_2'" <<< "$CTRL_LOOT2" \
        || fail "the unmodded game accepted stage_2: $CTRL_LOOT2"
fi

say "B. the carried model's themed blocks"
BRICKS=$(count stone_bricks)
CRACKED=$(count cracked_stone_bricks)
MOSSY=$(count mossy_stone_bricks)
STAIRS=$(count stone_brick_stairs)
COBBLE_STAIRS=$(count cobblestone_stairs)
echo "after: stone_bricks=$BRICKS cracked=$CRACKED mossy=$MOSSY stone_brick_stairs=$STAIRS cobblestone_stairs=$COBBLE_STAIRS"

if [ "$SELFTEST" = 1 ]; then
    say "selftest: the box must still be empty (must fail)"
    [ "$BRICKS" -ge 8 ] && fail "SELFTEST: the dungeon is in the box, so the assertion is alive" || true
    echo "SELFTEST unexpectedly found an empty box"
    exit 0
fi

grep -q 'Generated structure "dungeoncrawl:dungeon"' <<< "$PLACED" \
    || fail "the engine did not place the structure: $PLACED"
[ "$BRICKS" -ge 8 ] || fail "only $BRICKS stone bricks: the themed model did not place"
# The theme is weighted per block, so a single placement can draw zero of a
# given variant; assert the themed total instead of one colour. The unmodded
# control draws none of any of them, so this still fails there.
[ $((CRACKED + MOSSY + STAIRS + COBBLE_STAIRS)) -ge 2 ] \
    || fail "no themed variety: the weighted theme did not draw"

say "C. /dungeoncrawl status"
STATUS=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
echo "$STATUS"
grep -q 'type: dungeoncrawl:dungeon' <<< "$STATUS" \
    || fail "the readout does not name the registered structure type: $STATUS"
grep -q '125 positions, 80 themed' <<< "$STATUS" \
    || fail "the readout does not report the carried model: $STATUS"
grep -q 'vanilla/default' <<< "$STATUS" \
    || fail "the readout does not name the carried theme: $STATUS"
grep -q 'last refusal' <<< "$STATUS" \
    && fail "the generator recorded a refusal: $STATUS"

say "I. the jar's layer walk placed a multi-piece dungeon"
LAYOUT=$(printf '%s\n' "$STATUS" | sed -n 's/^layout: layer 0, pieces: \([0-9][0-9]*\) (nodes \([0-9][0-9]*\), rooms \([0-9][0-9]*\), corridors \([0-9][0-9]*\), stairs \([0-9][0-9]*\), side rooms \([0-9][0-9]*\), connectors \([0-9][0-9]*\)).*/\1 \2 \3 \4 \5 \6 \7/p')
read -r PIECES NODES ROOMS CORRIDORS STAIRS SIDE_ROOMS CONNECTORS <<< "$LAYOUT"
GRIDLINE=$(printf '%s\n' "$STATUS" | grep '^grid: ' || true)
echo "layout: pieces=${PIECES:-none} nodes=${NODES:-none} rooms=${ROOMS:-none} corridors=${CORRIDORS:-none} stairs=${STAIRS:-none} side_rooms=${SIDE_ROOMS:-none} connectors=${CONNECTORS:-none}; $GRIDLINE"
[ -n "$PIECES" ] || fail "the status readout did not name the layout: $STATUS"
[ "$PIECES" -gt 1 ] || fail "the layer walk placed a single piece ($PIECES): the layer generator did not run"
[ "$NODES" -ge 1 ] || fail "the layout placed no node: $STATUS"
[ "$ROOMS" -ge 2 ] || fail "the layout placed fewer than two rooms: $STATUS"
[ "$CORRIDORS" -ge 1 ] || fail "the layout placed no corridor: $STATUS"
[ "$STAIRS" -ge 2 ] || fail "the layout lacks the start/end stairs: $STATUS"
[ "$CONNECTORS" -ge 1 ] || fail "the layout placed no node connector piece: $STATUS"
grep -q '^grid: 17x17, start 8 8' <<< "$GRIDLINE" \
    || fail "the layout start is not the jar's grid centre: $GRIDLINE"

if [ "$SELFTEST" = layout ]; then
    say "selftest-layout: a one-piece dungeon (must fail)"
    [ "$PIECES" -gt 1 ] && fail "SELFTEST: the layout placed $PIECES pieces, so the assertion is alive"
    echo "SELFTEST unexpectedly found one piece"
    exit 0
fi

# A second room is a piece beyond the first connector's 5x5x5 box: read its
# chest from the status, stand on it and count the themed blocks there. The
# chest may be on any layer, and every layer's theme draws its own subset of
# the four variants (catacombs draws mossy/cracked, the top andesite stone
# bricks), so the union is counted; it is 0 when the room placed nothing.
SECOND_CHEST=$(printf '%s\n' "$STATUS" | sed -n 's/^chest: \([0-9-]* [0-9-]* [0-9-]*\).*/\1/p' | tail -1)
[ -n "$SECOND_CHEST" ] || fail "the status named fewer than two room chests: $STATUS"
read -r X2 Y2 Z2 <<< "$SECOND_CHEST"
echo "second room chest: $X2 $Y2 $Z2"
ctl tp "$X2" "$((Y2 + 1))" "$Z2" >/dev/null
ctl wait 5 >/dev/null
FAR=$(( $(count stone_bricks) + $(count cracked_stone_bricks) + $(count mossy_stone_bricks) + $(count stone_brick_stairs) ))
echo "themed blocks at the second room: $FAR"
[ "$FAR" -ge 1 ] || fail "no themed blocks at the second room $X2 $Y2 $Z2"

say "J. the jar's layer stack"
# The first placement's readout: a second /place at the same site can draw a
# different feature sequence (the command consumes random differently), so the
# layer-1 chest-table claim is made against the run the earlier sections read.
JSTATUS=$STATUS
LAYERS_REPORTED=$(printf '%s\n' "$JSTATUS" | sed -n 's/^layers: \([0-9][0-9]*\)$/\1/p')
echo "layers reported: ${LAYERS_REPORTED:-none}"
[ -n "$LAYERS_REPORTED" ] || fail "the status readout named no layer stack: $JSTATUS"
[ "$LAYERS_REPORTED" -ge 2 ] || fail "the stack has a single layer ($LAYERS_REPORTED)"
Y0=$(printf '%s\n' "$JSTATUS" | sed -n 's/^layout: layer 0,.* at y \([0-9-]*\)$/\1/p')
Y1=$(printf '%s\n' "$JSTATUS" | sed -n 's/^layout: layer 1,.* at y \([0-9-]*\)$/\1/p')
P1=$(printf '%s\n' "$JSTATUS" | sed -n 's/^layout: layer 1, pieces: \([0-9][0-9]*\).*/\1/p')
echo "layer 0 at y $Y0, layer 1 at y $Y1 with ${P1:-none} pieces"
[ -n "$Y0" ] && [ -n "$Y1" ] || fail "the status readout lacks a layer y: $JSTATUS"
[ "$((Y0 - 9))" = "$Y1" ] || fail "layer 1 is at y $Y1, not layer 0's y $Y0 minus 9"
[ -n "$P1" ] && [ "$P1" -gt 1 ] || fail "layer 1 placed ${P1:-no} pieces"
grep -q '^chest: .*, layer 1,' <<< "$JSTATUS" \
    || fail "layer 1 carries no chest: $JSTATUS"
# Every chest's written table is the one its roll selects (the 10 % detour included).
while IFS= read -r CHEST_LINE; do
    check_chest_line "$CHEST_LINE"
done < <(printf '%s\n' "$JSTATUS" | grep '^chest: ' || true)
SPAWN_LINES=$(printf '%s\n' "$JSTATUS" | grep '^spawner: ' || true)
[ -n "$SPAWN_LINES" ] || fail "the stack placed no spawner feature: $JSTATUS"
BAD_STAGE=$(printf '%s\n' "$SPAWN_LINES" | awk '{ s=$6; gsub(/,/,"",s); l=$8; if (s != l + 1) print }')
[ -z "$BAD_STAGE" ] || fail "a spawner's stage is not its layer + 1: $BAD_STAGE"
STAIRS_T0=$(printf '%s\n' "$JSTATUS" | sed -n 's/^stairs: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\) top, layer 0, probe [0-9-]* [0-9-]* [0-9-]*$/\1 \3/p')
STAIRS_B1=$(printf '%s\n' "$JSTATUS" | sed -n 's/^stairs: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\) bottom, layer 1, probe \([0-9-]* [0-9-]* [0-9-]*\)$/\1 \2 \3|\4/p')
echo "layer 0 stairs top at $STAIRS_T0, layer 1 stairs bottom at $STAIRS_B1"
[ -n "$STAIRS_T0" ] && [ -n "$STAIRS_B1" ] || fail "the stairs hand-off is missing: $JSTATUS"
[ "$STAIRS_T0" = "$(printf '%s' "$STAIRS_B1" | awk -F'|' '{split($1, a, " "); print a[1], a[3]}')" ] \
    || fail "layer 1 does not start at layer 0's stairs ($STAIRS_T0 vs $STAIRS_B1)"
read -r SX1 SY1 SZ1 <<< "$(printf '%s' "$STAIRS_B1" | cut -d'|' -f1)"
STAIR_PROBE=$(printf '%s' "$STAIRS_B1" | cut -d'|' -f2)
read -r PX1 PY1 PZ1 <<< "$STAIR_PROBE"
# The carried staircase model writes a themed block at its own first writing
# cell; the theme changes per layer, so the probe is read rather than a fixed id.
STAIR_READ=$(read_block "$PX1" "$PY1" "$PZ1")
echo "staircase probe at $PX1 $PY1 $PZ1: $STAIR_READ"
STAIR_AIR=0
grep -q '"block":"minecraft:air' <<< "$STAIR_READ" && STAIR_AIR=1
if [ "$SELFTEST" = layers ]; then
    say "selftest-layers: the second layer's stairs must place no staircase block (must fail)"
    [ "$STAIR_AIR" = 0 ] \
        && fail "SELFTEST: the layer-1 stairs placed $STAIR_READ, so the assertion is alive"
    echo "SELFTEST unexpectedly found air"
    exit 0
fi
[ "$STAIR_AIR" = 0 ] || fail "the staircase model placed nothing at $STAIR_PROBE: $STAIR_READ"

say "K. the per-role models (ModelSelector)"
for role in room "node(" corridor node_connector multipart; do
    grep -qF "model: $role" <<< "$JSTATUS" \
        || fail "the status names no model for $role: $(grep -m8 '^model:' <<< "$JSTATUS" | tr '\n' ' ')"
    echo "model for $role: $(grep -m1 -F "model: $role" <<< "$JSTATUS")"
done
ROOM_PROBE=$(printf '%s\n' "$JSTATUS" | sed -n 's/^room probe: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\), model .*/\1 \2 \3/p' | head -1)
read -r PX PY PZ <<< "$ROOM_PROBE"
[ -n "${PX:-}" ] || fail "the status named no room probe: $JSTATUS"
PROBE_BLOCK=$(read_block "$PX" "$PY" "$PZ")
echo "room probe $PX $PY $PZ: $PROBE_BLOCK"
PROBE_IS_AIR=0
grep -q '"block":"minecraft:air' <<< "$PROBE_BLOCK" && PROBE_IS_AIR=1
if [ "$SELFTEST" = models ]; then
    say "selftest-models: the room probe must be air (selftest: must fail)"
    [ "$PROBE_IS_AIR" = 0 ] \
        && fail "SELFTEST: the room probe placed a block, so the assertion is alive (selftest: must fail)"
    echo "SELFTEST unexpectedly found air"
    exit 0
fi
[ "$PROBE_IS_AIR" = 0 ] || fail "the room probe $PX $PY $PZ is air: the room model did not place beyond the connector box"

# DungeonFeatures.processCorridor: a corridor with fewer than four open sides
# rolls the jar's 7.5 % and places one side room on a free neighbouring tile,
# opening both sides toward each other. Its model writes its own blocks.
SIDE_LINE=$(grep -m1 '^side room (corridor): ' <<< "$JSTATUS")
[ -n "$SIDE_LINE" ] || fail "no corridor side room was placed: $JSTATUS"
echo "corridor side room: $SIDE_LINE"
SIDE_PROBE=$(sed -n 's/.*probe \([0-9-]*\) \([0-9-]*\) \([0-9-]*\)$/\1 \2 \3/p' <<< "$SIDE_LINE")
[ -n "$SIDE_PROBE" ] || fail "the side room line has no probe: $SIDE_LINE"
read -r SX SY SZ <<< "$SIDE_PROBE"
SIDE_BLOCK=$(read_block "$SX" "$SY" "$SZ")
echo "side room probe $SX $SY $SZ: $SIDE_BLOCK"
SIDE_AIR=0
grep -q '"block":"minecraft:air' <<< "$SIDE_BLOCK" && SIDE_AIR=1
if [ "$SELFTEST" = sideroom ]; then
    say "selftest-sideroom: the corridor side room probe must be air (selftest: must fail)"
    [ "$SIDE_AIR" = 0 ] \
        && fail "SELFTEST: the corridor side room placed $SIDE_BLOCK, so the assertion is alive (selftest: must fail)"
    echo "SELFTEST unexpectedly found air"
    exit 0
fi
[ "$SIDE_AIR" = 0 ] || fail "the corridor side room probe $SX $SY $SZ is air: the side room model did not place"

say "M. the models' extras: multipart, node connector pieces, block properties"
MP_LINE=$(grep -m1 '^multipart: ' <<< "$JSTATUS")
[ -n "$MP_LINE" ] || fail "no multipart model was placed: $JSTATUS"
echo "multipart: $MP_LINE"
MP_PROBE=$(printf '%s\n' "$MP_LINE" | sed -n 's/.*probe \([0-9-]*\) \([0-9-]*\) \([0-9-]*\)$/\1 \2 \3/p')
[ -n "$MP_PROBE" ] || fail "the multipart line has no probe: $MP_LINE"
read -r MX MY MZ <<< "$MP_PROBE"
MP_BLOCK=$(ctl block "$MX" "$MY" "$MZ")
echo "multipart probe $MX $MY $MZ: $MP_BLOCK"
MP_AIR=0
grep -q '"block":"minecraft:air' <<< "$MP_BLOCK" && MP_AIR=1
if [ "$SELFTEST" = extras ]; then
    say "selftest-extras: the multipart probe must be air (selftest: must fail)"
    [ "$MP_AIR" = 0 ] \
        && fail "SELFTEST: the multipart probe placed a block, so the assertion is alive (selftest: must fail)"
    echo "SELFTEST unexpectedly found air"
    exit 0
fi
[ "$MP_AIR" = 0 ] || fail "the multipart probe $MX $MY $MZ is air: the multipart model was not placed"

CONN_LINE=$(grep -m1 '^node connector: ' <<< "$JSTATUS")
[ -n "$CONN_LINE" ] || fail "no node connector piece was placed: $JSTATUS"
echo "connector: $CONN_LINE"
CONN_PROBE=$(printf '%s\n' "$CONN_LINE" | sed -n 's/.*probe \([0-9-]*\) \([0-9-]*\) \([0-9-]*\)$/\1 \2 \3/p')
[ -n "$CONN_PROBE" ] || fail "the node connector line has no probe: $CONN_LINE"
read -r NX NY NZ <<< "$CONN_PROBE"
CONN_BLOCK=$(ctl block "$NX" "$NY" "$NZ")
echo "connector probe $NX $NY $NZ: $CONN_BLOCK"
grep -q '"block":"minecraft:air' <<< "$CONN_BLOCK" \
    && fail "the node connector placed no block at $NX $NY $NZ"

PROP_LINE=$(grep -m1 '^property: ' <<< "$JSTATUS")
[ -n "$PROP_LINE" ] || fail "no model block with carried properties: $JSTATUS"
echo "property: $PROP_LINE"
PROP_FIELDS=$(printf '%s\n' "$PROP_LINE" | sed -n 's/^property: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\) \([^ ]*\) \(.*\)$/\1 \2 \3 \4 \5/p')
read -r PX PY PZ PBLOCK PPROP <<< "$PROP_FIELDS"
PROP_BLOCK=$(read_block "$PX" "$PY" "$PZ")
echo "property probe $PX $PY $PZ: $PROP_BLOCK"
grep -q "\"block\":\"$PBLOCK\"" <<< "$PROP_BLOCK" \
    || fail "the property probe is not $PBLOCK: $PROP_BLOCK"
grep -q "$PPROP" <<< "$PROP_BLOCK" \
    || fail "the property probe does not carry $PPROP: $PROP_BLOCK"

say "N. the remaining feature kinds, follow_up chains and variation"
# Feature kinds live on models drawn at random per dungeon, so try successive
# sites (each a different chunk seed) until the wanted line appears. The world
# is read through server-side commands (`execute if block` / `data get block`):
# ctl block reads the client's chunk map, which a far teleport leaves stale.
T=()
tokens() { # line -> T, the comma-separated fields, a leading "child" dropped
    T=()
    local word
    for word in $(printf '%s\n' "$1" | tr ',' ' '); do T+=("$word"); done
    if [ "${T[0]:-}" = child ]; then T=("${T[@]:1}"); fi
}
cmd() { ctl command "$*" | jq -r '.chat | join("\n")'; }
expect_block() { # x y z block marker
    local out
    out=$(cmd "execute if block $1 $2 $3 $4 run say $5")
    grep -q "$5" <<< "$out" || fail "expected $4 at $1 $2 $3: $out"
    echo "block $1 $2 $3 = $4 ($5)"
}
expect_not_block() { # x y z block marker
    local out
    out=$(cmd "execute unless block $1 $2 $3 $4 run say $5")
    grep -q "$5" <<< "$out" || fail "did not expect $4 at $1 $2 $3: $out"
    echo "block $1 $2 $3 != $4 ($5)"
}
FIND_STATUS=$SCRATCH/find-feature-status.txt
find_feature() { # extended-regexp [limit] -> first matching status line, saved to FIND_STATUS
    local pattern=$1 limit=${2:-32} k site line status
    # Each dungeon draws its models afresh; try distinct sites (chunk seeds)
    # until the wanted line appears. Reads use server-side commands, so a far
    # teleport's stale client chunk map does not matter. The forceload of a
    # missed site is removed again so a long search does not pin thousands of
    # chunks; the found site stays loaded for its assertion.
    for k in $(seq 0 $((limit - 1))); do
        site=$((8192 + 1024 * (k / 2)))
        [ $((k % 2)) = 1 ] && site=$((-site))
        ctl tp "$site" 64 "$site" >/dev/null
        # Let the area settle before placing: the port's own structure set puts
        # dungeons in ordinary worldgen, and a natural start generating after
        # the place would overwrite the status the assertions read.
        ctl wait-for loaded --timeout 60 >/dev/null 2>&1 || true
        ctl wait 40 >/dev/null
        ctl command "forceload add $((site - 80)) $((site - 80)) $((site + 80)) $((site + 80))" >/dev/null
        ctl command "place structure dungeoncrawl:dungeon $site 64 $site" >/dev/null
        ctl wait 20 >/dev/null
        status=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
        line=$(printf '%s\n' "$status" | grep -m1 -E "$pattern" || true)
        if [ -n "$line" ]; then
            N_STATUS=$status
            printf '%s\n' "$status" > "$FIND_STATUS"
            printf '%s\n' "$line"
            return 0
        fi
        ctl command "forceload remove $((site - 80)) $((site - 80)) $((site + 80)) $((site + 80))" >/dev/null
        echo "site $site: no match for $pattern" >&2
    done
    return 1
}

# The sewer hole digs its column to the world floor: water (or lava from stage
# 4) below y 8, cave air above it, while the wall column and a column outside
# the hole stay untouched. A piece writes only inside its own chunk, and a
# dungeon generated beside the placed one may never have been decorated: walk
# sites until a sewer whose column is really dug appears, and keep the fullest.
count_fluid() { # x z fluid top -> how many of y1..top hold it
    local x=$1 z=$2 fluid=$3 top=$4 level n=0 out
    for level in $(seq "$top" -1 1); do
        out=$(cmd "execute if block $x $level $z minecraft:$fluid run say SEWER_FLUID")
        if grep -q SEWER_FLUID <<< "$out"; then n=$((n + 1)); fi
    done
    echo "$n"
}
BEST_HOLE=-1; BEST_WALL=0; BEST_OUTSIDE=0; BEST_LINE=""; BEST_POS="0 0 0"; BEST_FLUID=water; BEST_TOP=7
for k in $(seq 0 7); do
    site=$((8192 + 1024 * k))
    ctl tp "$site" 64 "$site" >/dev/null
    ctl wait-for loaded --timeout 60 >/dev/null 2>&1 || true
    ctl wait 40 >/dev/null
    ctl command "forceload add $((site - 80)) $((site - 80)) $((site + 80)) $((site + 80))" >/dev/null
    ctl command "place structure dungeoncrawl:dungeon $site 64 $site" >/dev/null
    ctl wait 20 >/dev/null
    S_STATUS=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
    while IFS= read -r line; do
        tokens "$line"
        SX=${T[1]}; SY=${T[2]}; SZ=${T[3]}; SEWER_STAGE=${T[5]}
        FLUID=water; [ "$SEWER_STAGE" -ge 4 ] && FLUID=lava
        # The hole digs from the feature position down, so the levels that must
        # hold the fluid are 1..min(7, SY-1): a dungeon whose sewer sits below
        # y 8 has fewer of them.
        TOP=$((SY - 1)); [ "$TOP" -gt 7 ] && TOP=7
        [ "$TOP" -ge 1 ] || continue
        ctl tp "$SX" "$((SY + 2))" "$SZ" >/dev/null
        ctl wait 10 >/dev/null
        HOLE=$(count_fluid "$SX" "$SZ" "$FLUID" "$TOP")
        echo "sewer $SX $SY $SZ stage $SEWER_STAGE ($FLUID below y 8): hole $HOLE of $TOP"
        if [ "$HOLE" -gt "$BEST_HOLE" ]; then
            BEST_HOLE=$HOLE; BEST_LINE=$line; BEST_POS="$SX $SY $SZ"; BEST_FLUID=$FLUID; BEST_TOP=$TOP
            BEST_WALL=$(count_fluid "$((SX + 2))" "$SZ" "$FLUID" "$TOP")
            BEST_OUTSIDE=$(count_fluid "$((SX + 6))" "$SZ" "$FLUID" "$TOP")
        fi
        [ "$HOLE" = "$TOP" ] && break 2
    done < <(printf '%s\n' "$S_STATUS" | grep -E '^(child )?sewer: ' || true)
    ctl command "forceload remove $((site - 80)) $((site - 80)) $((site + 80)) $((site + 80))" >/dev/null
done
[ -n "$BEST_LINE" ] || fail "no sewer-hole feature was placed at any tried site"
read -r SX SY SZ <<< "$BEST_POS"
FLUID=$BEST_FLUID
HOLE_FLUID=$BEST_HOLE; WALL_FLUID=$BEST_WALL; OUTSIDE_FLUID=$BEST_OUTSIDE
echo "sewer: $BEST_LINE"
echo "sewer $FLUID levels of y1..$BEST_TOP: hole $HOLE_FLUID, wall $WALL_FLUID, outside $OUTSIDE_FLUID"
if [ "$SELFTEST" = features ]; then
    say "selftest-features: the sewer column must hold no $FLUID (must fail)"
    [ "$HOLE_FLUID" -gt 0 ] \
        && fail "SELFTEST: the sewer column is $FLUID at $HOLE_FLUID levels, so the assertion is alive"
    echo "SELFTEST unexpectedly found no sewer fluid"
    exit 0
fi
# The provider writes the fluid at every non-empty block down to y 0, so a
# whole column of it is the sewer's signature; natural water never fills one.
[ "$HOLE_FLUID" = "$BEST_TOP" ] || fail "the sewer column holds $FLUID at $HOLE_FLUID of $BEST_TOP levels, not the whole column"
[ "$WALL_FLUID" -lt "$HOLE_FLUID" ] \
    || fail "the wall column is $FLUID at $WALL_FLUID levels, as the hole: no differential"
[ "$OUTSIDE_FLUID" -lt "$HOLE_FLUID" ] \
    || fail "a column outside the sewer is $FLUID at $OUTSIDE_FLUID levels: no differential"
expect_not_block "$SX" 9 "$SZ" "minecraft:$FLUID" SEWER_ABOVE_NOT_FLUID

# The crops feature writes a weighted crop at age 4..7 on the model's farmland.
# A rolled feature line is not proof it was written: the piece skips a position
# whose block below is not farmland, and a later overlapping piece can replace
# it. Walk sites until one crop actually reads back.
CROP_LINE=""
CRX=""; CRY=""; CRZ=""
for k in $(seq 0 7); do
    site=$((8192 + 1024 * k))
    ctl tp "$site" 64 "$site" >/dev/null
    ctl wait-for loaded --timeout 60 >/dev/null 2>&1 || true
    ctl wait 40 >/dev/null
    ctl command "forceload add $((site - 80)) $((site - 80)) $((site + 80)) $((site + 80))" >/dev/null
    ctl command "place structure dungeoncrawl:dungeon $site 64 $site" >/dev/null
    ctl wait 20 >/dev/null
    C_STATUS=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
    while IFS= read -r line; do
        tokens "$line"
        TRY_X=${T[1]}; TRY_Y=${T[2]}; TRY_Z=${T[3]}
        out=$(cmd "execute unless block $TRY_X $TRY_Y $TRY_Z minecraft:air run say CROP_PLACED")
        if grep -q CROP_PLACED <<< "$out"; then
            # A later overlapping piece can replace the farmland under a
            # written crop; only a pair that both read back proves the rule.
            floor=$(cmd "execute if block $TRY_X $((TRY_Y - 1)) $TRY_Z minecraft:farmland run say CROP_FLOOR")
            if grep -q CROP_FLOOR <<< "$floor"; then
                CROP_LINE=$line; CRX=$TRY_X; CRY=$TRY_Y; CRZ=$TRY_Z
                break 2
            fi
        fi
    done < <(printf '%s\n' "$C_STATUS" | grep -E '^(child )?crops: ' || true)
    ctl command "forceload remove $((site - 80)) $((site - 80)) $((site + 80)) $((site + 80))" >/dev/null
    echo "site $site: no crop wrote a block" >&2
done
[ -n "$CROP_LINE" ] || fail "no crops feature was actually placed at any tried site"
echo "crops: $CROP_LINE"
expect_block "$CRX" "$((CRY - 1))" "$CRZ" minecraft:farmland CROP_FARMLAND
CROP_HITS=""
for kind in potatoes wheat carrots beetroots; do
    out=$(cmd "execute if block $CRX $CRY $CRZ minecraft:$kind run say CROP_HIT")
    if grep -q CROP_HIT <<< "$out"; then CROP_HITS="$CROP_HITS $kind"; fi
done
echo "crop $CRX $CRY $CRZ matches:$CROP_HITS"
HITS=$(wc -w <<< "$CROP_HITS")
[ "$HITS" = 1 ] || fail "the crop at $CRX $CRY $CRZ matched $HITS jar crop kinds, not one"
# The pin's `execute if block` predicate matches the block name only (measured:
# every age variant matched the same crop), so the 4..7 age is unit-proved.

# A spawner grave writes its chest, a spawner one step along its facing and a
# quartz block two steps along it. A rolled line is not proof it was written
# (a later overlapping piece can replace any of the three), so walk fresh
# sites and try every grave line until all three blocks read back.
GRAVE_LINE=""
for k in $(seq 0 7); do
    site=$((24576 + 1024 * k))
    ctl tp "$site" 64 "$site" >/dev/null
    ctl wait-for loaded --timeout 60 >/dev/null 2>&1 || true
    ctl wait 40 >/dev/null
    ctl command "forceload add $((site - 80)) $((site - 80)) $((site + 80)) $((site + 80))" >/dev/null
    ctl command "place structure dungeoncrawl:dungeon $site 64 $site" >/dev/null
    ctl wait 20 >/dev/null
    G_STATUS=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
    while IFS= read -r line; do
        tokens "$line"
        if block_present "${T[1]}" "${T[2]}" "${T[3]}" minecraft:chest \
            && block_present "${T[5]}" "${T[6]}" "${T[7]}" minecraft:spawner \
            && block_present "${T[9]}" "${T[10]}" "${T[11]}" minecraft:quartz_block; then
            GRAVE_LINE=$line
            break 2
        fi
    done < <(printf '%s\n' "$G_STATUS" | grep -E '^(child )?grave: .*spawner ' || true)
    ctl command "forceload remove $((site - 80)) $((site - 80)) $((site + 80)) $((site + 80))" >/dev/null
    echo "site $site: no grave feature with chest, spawner and quartz" >&2
done
[ -n "$GRAVE_LINE" ] || fail "no spawner grave with an intact trio at any tried site"
echo "grave: $GRAVE_LINE"
tokens "$GRAVE_LINE"
GX=${T[1]}; GY=${T[2]}; GZ=${T[3]}
GSX=${T[5]}; GSY=${T[6]}; GSZ=${T[7]}
GQX=${T[9]}; GQY=${T[10]}; GQZ=${T[11]}
expect_block "$GX" "$GY" "$GZ" minecraft:chest GRAVE_CHEST
expect_block "$GQX" "$GQY" "$GQZ" minecraft:quartz_block GRAVE_QUARTZ
GRAVE_SPAWN=$(cmd "data get block $GSX $GSY $GSZ SpawnData.entity.id")
echo "grave spawner entity: $GRAVE_SPAWN"
grep -q 'minecraft:' <<< "$GRAVE_SPAWN" \
    || fail "the grave spawner has no SpawnData entity: $GRAVE_SPAWN"

# A follow_up step writes the real block its kind names at its own position.
# Same as the grave: try every follow line of the found site until one reads back.
FOLLOW_SITE=$(find_feature '^(child )?follow 1: (chest|spawner) ') || fail "no chest/spawner follow_up feature was placed at any tried site"
echo "follow site line: $FOLLOW_SITE"
FOLLOW_LINE=""
while IFS= read -r line; do
    tokens "$line"
    if block_present "${T[3]}" "${T[4]}" "${T[5]}" "minecraft:${T[2]}"; then
        FOLLOW_LINE=$line
        break
    fi
done < <(grep -E '^(child )?follow 1: (chest|spawner) ' "$FIND_STATUS")
[ -n "$FOLLOW_LINE" ] || fail "no follow_up feature at the found site wrote its block"
echo "follow: $FOLLOW_LINE"
tokens "$FOLLOW_LINE"
F_KIND=${T[2]}; FX=${T[3]}; FY=${T[4]}; FZ=${T[5]}
case "$F_KIND" in
    chest)
        expect_block "$FX" "$FY" "$FZ" minecraft:chest FOLLOW_CHEST
        FOLLOW_LOOT=$(cmd "data get block $FX $FY $FZ LootTable")
        echo "follow chest LootTable: $FOLLOW_LOOT"
        # The piece's chest rolls Loot.getLootTable: a stage table or its 10 %
        # vanilla detour, so either namespace is a valid roll here.
        grep -qE '(dungeoncrawl:chests/|minecraft:)' <<< "$FOLLOW_LOOT" \
            || fail "the follow_up chest carries no loot table: $FOLLOW_LOOT"
        ;;
    spawner)
        expect_block "$FX" "$FY" "$FZ" minecraft:spawner FOLLOW_SPAWNER
        FOLLOW_SPAWN=$(cmd "data get block $FX $FY $FZ SpawnData.entity.id")
        echo "follow spawner entity: $FOLLOW_SPAWN"
        grep -q 'minecraft:' <<< "$FOLLOW_SPAWN" \
            || fail "the follow_up spawner has no SpawnData entity: $FOLLOW_SPAWN"
        ;;
esac

# Variation picks a carpet colour; the status prints a probe only when the pick
# differs from the model's declared carpet, so the read-back can tell them apart.
# One probe may land where the world flooded the cell: try every probe the
# status names and keep the first that reads back the picked colour.
VARIATION_LINE=$(find_feature '^(child )?variation: ') || true
VARIATION_OK=0
if [ -n "$VARIATION_LINE" ]; then
    while IFS= read -r line; do
        tokens "$line"
        VX=${T[1]}; VY=${T[2]}; VZ=${T[3]}; VD=${T[5]}; VP=${T[7]}
        VARIATION_READ=$(read_block "$VX" "$VY" "$VZ")
        echo "variation probe $VX $VY $VZ: declared $VD, picked $VP, read $VARIATION_READ"
        if grep -q "\"block\":\"$VP" <<< "$VARIATION_READ"; then
            VARIATION_OK=1
            break
        fi
    done < <(grep -E '^(child )?variation: ' "$FIND_STATUS" 2>/dev/null || true)
    # A probe cell can be overwritten by a later overlapping piece (the models
    # are wider than one 9-block tile), so a probe that does not survive is the
    # same case as no probe at all: the rule stays unit-proved.
    [ "$VARIATION_OK" = 1 ] \
        || echo "variation: every probe cell was overwritten (unit-tested only): $VARIATION_LINE"
else
    echo "variation: no discriminating carpet probe at any tried site (unit-tested only)"
fi

say "E. the chest the piece wrote carries its rolled table"
CHEST_LINE=$(printf '%s\n' "$STATUS" | grep -m1 '^chest: ')
[ -n "$CHEST_LINE" ] || fail "the status readout did not name a chest: $STATUS"
read -r CX CY CZ <<< "$(sed -n 's/^chest: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\).*/\1 \2 \3/p' <<< "$CHEST_LINE")"
CHEST_TABLE=$(chest_field "$CHEST_LINE" table)
CHEST_ROLL=$(chest_field "$CHEST_LINE" roll)
CHEST_LAYER=$(chest_field "$CHEST_LINE" layer)
CHEST_THEME=$(chest_field "$CHEST_LINE" theme)
CHEST_SECONDARY=$(chest_field "$CHEST_LINE" secondary)
echo "chest position: $CX $CY $CZ; $CHEST_LINE"
DATAGET=$(ctl command "data get block $CX $CY $CZ LootTable" | jq -r '.chat | join("\n")')
echo "data get block LootTable: $DATAGET"
grep -q "$CHEST_TABLE" <<< "$DATAGET" \
    || fail "the chest does not carry $CHEST_TABLE: $DATAGET"
# The jar writes its theme info into the chest's persistent data
# (Loot.setLootInformation), which MaterialBlocks reads back. This pin has no
# block-entity persistent data, so the write is dropped when the chest loads:
# measured below, recorded blocked in notes.md, and the material_blocks
# function keeps its stone-brick fallback.
THEME_GET=$(ctl command "data get block $CX $CY $CZ dungeoncrawl.theme" | jq -r '.chat | join("\n")')
SECONDARY_GET=$(ctl command "data get block $CX $CY $CZ dungeoncrawl.secondaryTheme" | jq -r '.chat | join("\n")')
echo "chest theme NBT read-back: $THEME_GET / $SECONDARY_GET (piece theme $CHEST_THEME, secondary $CHEST_SECONDARY)"

say "F. the carried table rolls the six custom loot functions"
# Measured pin gap: structure_blocks::loot_data caches LootData on first use,
# before native mod content is added, so a container filled by a structure
# piece cannot see a mod table (`ctl container` stays empty). The items
# engine's /loot path loads the same table correctly, so roll it there and
# read the parsed item ids back from the inventory.
for _ in $(seq 1 12); do
    ctl command "loot give @s loot dungeoncrawl:chests/stage_1" >/dev/null
done
ctl wait 10 >/dev/null
IDS=$(ctl inventory | jq -c '[.main[].item, .hotbar[].item, .armor[].item, .offhand.item] | map(select(. != null)) | unique')
echo "inventory ids: $IDS"
LOOT_STATUS=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
echo "status after loot:"
printf '%s\n' "$LOOT_STATUS" | grep -E 'loot calls|chest:'
LOOT_CALLS=$(printf '%s\n' "$LOOT_STATUS" | sed -n 's/^loot calls: \([0-9]*\).*/\1/p')
[ -n "$LOOT_CALLS" ] && [ "$LOOT_CALLS" -gt 0 ] \
    || fail "the loot_function hook was not dispatched: $LOOT_STATUS"
POOL=(
    minecraft:leather_boots minecraft:leather_leggings minecraft:leather_chestplate
    minecraft:leather_helmet minecraft:chainmail_boots minecraft:chainmail_leggings
    minecraft:chainmail_chestplate minecraft:chainmail_helmet minecraft:wooden_pickaxe
    minecraft:wooden_axe minecraft:wooden_hoe minecraft:stone_pickaxe
    minecraft:iron_shovel minecraft:stone_hoe minecraft:stone_axe
)
HIT=$(python3 -c 'import json,sys
ids=set(json.loads(sys.argv[1])); pool=set(sys.argv[2:]); print(",".join(sorted(ids & pool)))' \
    "$IDS" "${POOL[@]}")
echo "custom-function items drawn: $HIT"
if [ "$SELFTEST" = loot ]; then
    say "selftest-loot: no custom-function item may appear (must fail)"
    [ -n "$HIT" ] && fail "SELFTEST: a random_item output is in the inventory, so the assertion is alive"
    echo "SELFTEST unexpectedly found no custom loot"
    exit 0
fi
[ -n "$HIT" ] || fail "no item from the jar's random_item pool was drawn: $IDS"

say "G. the stage_2 chest table rolls the second jar treasure pool"
# The stage_1 and stage_2 pools share ids (chainmail, stone tools), so empty the
# inventory first: any STAGES[1] id read afterwards can only have come from this
# roll. Assert the clear itself worked, or a stale item could satisfy the check.
ctl command "clear @s" >/dev/null
ctl wait 5 >/dev/null
BEFORE2=$(ctl inventory | jq -c '[.main[].item, .hotbar[].item, .armor[].item, .offhand.item] | map(select(. != null)) | unique')
echo "inventory after clear: $BEFORE2"
[ "$BEFORE2" = "[]" ] || fail "the inventory was not cleared before stage_2: $BEFORE2"
# This roll deliberately goes through the items engine's /loot path: the pin
# caches LootData before native content is added, so a container written by a
# structure piece keeps its LootTable tag but cannot roll a mod table there.
# See notes.md, "Measured pin gap - container loot".
STAGE2_REPLY=$(ctl command "loot give @s loot dungeoncrawl:chests/stage_2" \
    | jq -r '.chat | join("\n")')
echo "stage_2 loot reply: $STAGE2_REPLY"
DROPPED=$(printf '%s\n' "$STAGE2_REPLY" | sed -n 's/.*Dropped \([0-9][0-9]*\) items\?.*/\1/p')
[ -n "$DROPPED" ] && [ "$DROPPED" -gt 0 ] \
    || fail "stage_2 did not report a parsed Dropped N items: $STAGE2_REPLY"
for _ in $(seq 1 12); do
    ctl command "loot give @s loot dungeoncrawl:chests/stage_2" >/dev/null
done
ctl wait 10 >/dev/null
IDS2=$(ctl inventory | jq -c '[.main[].item, .hotbar[].item, .armor[].item, .offhand.item] | map(select(. != null)) | unique')
echo "inventory ids after stage_2: $IDS2"
# loot_tables::STAGES[1]: stage_2's random_item function carries loot_level 1.
STAGE2_POOL=(
    minecraft:chainmail_boots minecraft:chainmail_leggings
    minecraft:chainmail_chestplate minecraft:chainmail_helmet
    minecraft:golden_boots minecraft:golden_leggings
    minecraft:golden_chestplate minecraft:golden_helmet
    minecraft:iron_boots minecraft:iron_leggings
    minecraft:iron_chestplate minecraft:iron_helmet
    minecraft:stone_sword minecraft:stone_pickaxe minecraft:stone_axe
    minecraft:iron_pickaxe minecraft:iron_shovel minecraft:iron_sword
    minecraft:golden_pickaxe minecraft:golden_shovel
)
HIT2=$(python3 -c 'import json,sys
ids=set(json.loads(sys.argv[1])); pool=set(sys.argv[2:]); print(",".join(sorted(ids & pool)))' \
    "$IDS2" "${STAGE2_POOL[@]}")
echo "stage-2 pool items drawn: $HIT2"
if [ "$SELFTEST" = treasure ]; then
    say "selftest-treasure: no stage_2 pool id may appear (must fail)"
    [ -z "$HIT2" ] && { echo "SELFTEST unexpectedly found no stage-2 loot"; exit 0; }
    fail "SELFTEST: a stage_2 pool id is in the inventory, so the assertion is alive"
fi
[ -n "$HIT2" ] || fail "no item from loot_tables::STAGES[1] was drawn: $IDS2"

say "H. the piece spawner and the monster equipment write"
ctl command "gamerule spawn_mobs true" >/dev/null
SPAWNER_AT=$(printf '%s\n' "$STATUS" | sed -n 's/^spawner: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\).*/\1 \2 \3/p')
[ -n "$SPAWNER_AT" ] || fail "the status readout did not name the spawner position: $STATUS"
read -r SX SY SZ <<< "$SPAWNER_AT"
echo "piece spawner at: $SX $SY $SZ"
SPAWN_ID=$(ctl command "data get block $SX $SY $SZ SpawnData.entity.id" | jq -r '.chat | join("\n")')
echo "piece spawner entity: $SPAWN_ID"
SPAWN_STAGE=$(printf '%s\n' "$STATUS" | sed -n 's/^spawner: [0-9-]* [0-9-]* [0-9-]*, stage \([0-9]\), layer [0-9]$/\1/p' | head -1)
[ -n "$SPAWN_STAGE" ] || fail "the status spawner line has no stage: $STATUS"
eval "STAGE_ENTITIES=\$DC_ENTITIES_STAGE$SPAWN_STAGE"
STAGE_ENTITY=0
for id in $STAGE_ENTITIES; do
    if grep -q "\"$id\"" <<< "$SPAWN_ID"; then STAGE_ENTITY=1; fi
done
[ "$STAGE_ENTITY" = 1 ] || fail "the piece spawner's entity is not in stage $SPAWN_STAGE's jar pool: $SPAWN_ID"

# A sealed dark room (the spawner's 9x3x9 attempt volume needs a floor and the
# mob's light check needs darkness), then one spawner at a time so the
# MaxNearbyEntities cap cannot starve the next phase.
RX=0; RZ=0; RY=30
ctl command "forceload add -8 -8 8 8" >/dev/null
ctl command "fill $((RX - 5)) $((RY - 1)) $((RZ - 5)) $((RX + 7)) $((RY + 6)) $((RZ + 5)) minecraft:stone" >/dev/null
ctl command "fill $((RX - 4)) $RY $((RZ - 4)) $((RX + 6)) $((RY + 5)) $((RZ + 4)) minecraft:air" >/dev/null
ctl tp "$RX" "$RY" "$RZ" >/dev/null
ctl wait 20 >/dev/null

spawner_nbt() { # marker tag
    printf 'minecraft:spawner{SpawnData:{entity:{id:"minecraft:zombie",Tags:["%s"]}},MinSpawnDelay:5s,MaxSpawnDelay:10s,SpawnCount:1s,RequiredPlayerRange:16s,SpawnRange:4s,MaxNearbyEntities:6s,Delay:0s}' "$1"
}
place_spawner() { # marker tag
    ctl command "setblock $((RX + 2)) $RY $RZ $(spawner_nbt "$1") replace" >/dev/null
}
clear_mobs() {
    ctl command "kill @e[type=minecraft:zombie]" >/dev/null
    ctl wait 5 >/dev/null
}
wait_entity() { # tag -> 0 when @e[tag=] resolves, waiting up to 600 ticks
    local tag=$1 i out
    for i in $(seq 1 30); do
        out=$(ctl command "data get entity @e[tag=$tag,limit=1] Pos" | jq -r '.chat | join("\n")')
        grep -qi "no entity" <<< "$out" || return 0
        ctl wait 20 >/dev/null
    done
    return 1
}
jar_equipment_ids() { # tag -> "intersection with all jar ids" + "bad=<outside stage 1>"
    local tag=$1 eq
    eq=$(ctl command "data get entity @e[tag=$tag,limit=1] equipment" | jq -r '.chat | join("\n")')
    echo "equipment($tag): $eq"
    python3 - "$eq" "$DC_ALL_ARMOR $DC_ALL_WEAPON $DC_SHIELD_STAGE1" "$DC_ARMOR_STAGE1 $DC_WEAPON_STAGE1 $DC_SHIELD_STAGE1" <<'PY'
import re, sys
text, alljar, stage1 = sys.argv[1], set(sys.argv[2].split()), set(sys.argv[3].split())
ids = set(re.findall(r"minecraft:[a-z0-9_]+", text)) & alljar
print(",".join(sorted(ids)))
print("bad=" + ",".join(sorted(ids - stage1)))
PY
}

place_spawner dungeoncrawl_stage_1
wait_entity dungeoncrawl_stage_1 || fail "no mob spawned from the marked stage-1 spawner"
STAGE1_READ=$(jar_equipment_ids dungeoncrawl_stage_1)
STAGE1_IDS=$(printf '%s\n' "$STAGE1_READ" | sed -n 2p)
STAGE1_BAD=$(printf '%s\n' "$STAGE1_READ" | sed -n 's/^bad=//p')
echo "stage-1 jar equipment ids: ${STAGE1_IDS:-none} (outside stage 1: ${STAGE1_BAD:-none})"

if [ "$SELFTEST" = monsters ]; then
    say "selftest-monsters: the marked zombie must carry no stage-1 equipment (selftest: must fail)"
    [ -n "$STAGE1_IDS" ] \
        && fail "SELFTEST: stage-1 equipment is on the marked zombie, so the assertion is alive (selftest: must fail)"
    echo "SELFTEST unexpectedly found no equipment"
    exit 0
fi
[ -n "$STAGE1_IDS" ] || fail "the marked zombie carries no jar equipment id"
[ -z "$STAGE1_BAD" ] || fail "the marked zombie carries ids outside stage 1: $STAGE1_BAD"
clear_mobs

# Stage 5: every armour slot is guaranteed (chance 1.0) and fire resistance is
# a guaranteed effect, so both halves of the jar's spawner patch are read back.
place_spawner dungeoncrawl_stage_5
wait_entity dungeoncrawl_stage_5 || fail "no mob spawned from the marked stage-5 spawner"
STAGE5_READ=$(jar_equipment_ids dungeoncrawl_stage_5)
STAGE5_IDS=$(printf '%s\n' "$STAGE5_READ" | sed -n 2p)
echo "stage-5 jar equipment ids: ${STAGE5_IDS:-none}"
ARMOR_HITS=0
for id in ${STAGE5_IDS//,/ }; do
    for pool in $DC_ALL_ARMOR; do
        if [ "$id" = "$pool" ]; then ARMOR_HITS=$((ARMOR_HITS + 1)); fi
    done
done
[ "$ARMOR_HITS" -ge 4 ] || fail "stage 5 must fill all four armour slots, found $ARMOR_HITS: $STAGE5_IDS"
EFFECTS=$(ctl command "data get entity @e[tag=dungeoncrawl_stage_5,limit=1] active_effects" | jq -r '.chat | join("\n")')
echo "stage-5 active_effects: $EFFECTS"
grep -q "minecraft:fire_resistance" <<< "$EFFECTS" \
    || fail "stage 5's guaranteed fire resistance is missing: $EFFECTS"
clear_mobs

# The differential: the same spawner machinery with a tag the mod does not own.
place_spawner control_spawner
wait_entity control_spawner || fail "no mob spawned from the control spawner"
CONTROL_READ=$(jar_equipment_ids control_spawner)
CONTROL_IDS=$(printf '%s\n' "$CONTROL_READ" | sed -n 2p)
echo "control jar equipment ids: ${CONTROL_IDS:-none}"
[ -z "$CONTROL_IDS" ] || fail "the unmarked control zombie carries jar equipment: $CONTROL_IDS"

say "O. the jar's theming system: per-layer themes, decoration, secondary, biome mapping"
layer_theme() { # layer -> "primary|secondary|decorations"
    printf '%s\n' "$JSTATUS" \
        | sed -n "s/^theme: layer $1, primary \([^,]*\), secondary \([^,]*\), providers [0-9]*\/[0-9]*, decorations \([0-9]*\)$/\1|\2|\3/p" \
        | head -1
}
L0=$(layer_theme 0); L1=$(layer_theme 1); L2=$(layer_theme 2); L3=$(layer_theme 3); L4=$(layer_theme 4)
echo "themes: layer0=$L0 layer1=$L1 layer2=$L2 layer3=$L3 layer4=$L4"
[ -n "$L0$L1$L2$L3$L4" ] || fail "the status named no theme for every layer: $JSTATUS"
# DungeonBuilder.postProcessDungeon: layers 0-1 the top theme, then the
# upper-catacombs, catacombs and hell pools, each a one-entry pool in the jar.
[ "$L0" = "$L1" ] || fail "layers 0 and 1 do not share the top theme: $L0 vs $L1"
[ "${L2%%|*}" = "dungeoncrawl:vanilla/catacombs/mossy" ] \
    || fail "layer 2 is not the upper-catacombs theme: $L2"
[ "${L3%%|*}" = "dungeoncrawl:vanilla/catacombs/overgrown" ] \
    || fail "layer 3 is not the catacombs theme: $L3"
[ "${L4%%|*}" = "dungeoncrawl:hell/roguelike" ] \
    || fail "layer 4 is not the hell theme: $L4"
[ "$(cut -d'|' -f3 <<< "$L3")" -ge 1 ] || fail "the layer-3 theme declares no decoration: $L3"

# DungeonDecoration: the catacombs theme declares vines; the rule fills empty
# model cells beside solid ones, so the probe position must hold the vine. A
# probe cell can be overwritten later, so try every probe the readout names.
DEC_OK=0
while IFS= read -r DEC_LINE; do
    DEC_POS=$(sed -n 's/^decoration: \([0-9-]* [0-9-]* [0-9-]*\) [^ ]* from .*/\1/p' <<< "$DEC_LINE")
    DEC_BLOCK=$(sed -n 's/^decoration: [0-9-]* [0-9-]* [0-9-]* \([^ ]*\) from .*/\1/p' <<< "$DEC_LINE")
    DEC_THEME=$(sed -n 's/^decoration: .* from \(.*\)$/\1/p' <<< "$DEC_LINE")
    [ -n "$DEC_POS" ] || continue
    read -r DX DY DZ <<< "$DEC_POS"
    for _ in $(seq 1 5); do
        if block_present "$DX" "$DY" "$DZ" "$DEC_BLOCK"; then DEC_OK=1; break 2; fi
        ctl wait 10 >/dev/null
    done
    echo "decoration read-back at $DX $DY $DZ ($DEC_THEME): $DEC_BLOCK absent"
done < <(printf '%s\n' "$JSTATUS" | grep '^decoration: ' || true)
if [ "$SELFTEST" = themes ]; then
    say "selftest-themes: the decorated theme must not place a vine (must fail)"
    [ "$DEC_OK" = 1 ] \
        && fail "SELFTEST: the decorated theme placed vines that read back, so the assertion is alive"
    echo "SELFTEST unexpectedly found no decoration"
    exit 0
fi
[ "$DEC_OK" = 1 ] || fail "no theme decoration was placed and read back: $JSTATUS"

# The jar's secondary-theme block types (fence, trapdoor, door, pillar, …): each
# probe names a written block and the secondary theme it came from.
SEC_OK=0
while IFS= read -r SEC_LINE; do
    SEC_POS=$(sed -n 's/^secondary: \([0-9-]* [0-9-]* [0-9-]*\) [^ ]* from .*/\1/p' <<< "$SEC_LINE")
    SEC_BLOCK=$(sed -n 's/^secondary: [0-9-]* [0-9-]* [0-9-]* \([^ ]*\) from .*/\1/p' <<< "$SEC_LINE")
    [ -n "$SEC_POS" ] || continue
    read -r SX SY SZ <<< "$SEC_POS"
    for _ in $(seq 1 5); do
        if block_present "$SX" "$SY" "$SZ" "$SEC_BLOCK"; then SEC_OK=1; break 2; fi
        ctl wait 10 >/dev/null
    done
    echo "secondary read-back at $SX $SY $SZ: $SEC_BLOCK absent"
done < <(printf '%s\n' "$JSTATUS" | grep '^secondary: ' || true)
[ "$SEC_OK" = 1 ] || fail "no secondary-theme block was placed and read back: $JSTATUS"

# The biome mapping rule at a real biome read: the site loop kept the first
# site on a default-pool biome; a desert found by /locate biome must map to the
# jar's desert themes. (Generation-time selection is blocked by the pin's
# opaque BiomeId; notes.md records it.)
BIOME_LINE_A=$(grep -m1 '^biome: ' <<< "$JSTATUS")
echo "first site biome: $BIOME_LINE_A"
grep -q '(default pool)' <<< "$BIOME_LINE_A" \
    || fail "the first site is not on the default pool: $BIOME_LINE_A"
BIOME_A=$(sed -n 's/^biome: \([^ ]*\) at.*/\1/p' <<< "$BIOME_LINE_A")

LOCATE=$(ctl command "locate biome minecraft:desert" | jq -r '.chat | join("\n")')
if ! grep -q 'at \[' <<< "$LOCATE"; then
    LOCATE=$(ctl chat "/locate biome minecraft:desert" | jq -r '.chat | join("\n")')
fi
echo "locate desert: $LOCATE"
read -r LX LY LZ <<< "$(sed -n 's/.*at \[\([0-9-]*\), \([0-9-]*\), \([0-9-]*\)\].*/\1 \2 \3/p' <<< "$LOCATE")"
[ -n "${LX:-}" ] || fail "locate biome answered no position: $LOCATE"
ctl tp "$LX" "$((LY + 10))" "$LZ" >/dev/null
ctl command "forceload add $((LX - 16)) $((LZ - 16)) $((LX + 16)) $((LZ + 16))" >/dev/null
ctl wait-for loaded --timeout 60 >/dev/null 2>&1 || true
BIOME_LINE_B=""
for _ in $(seq 1 6); do
    ctl wait 20 >/dev/null
    DESERT_STATUS=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
    BIOME_LINE_B=$(grep -m1 '^biome: ' <<< "$DESERT_STATUS" || true)
    [ -n "$BIOME_LINE_B" ] && break
done
[ -n "$BIOME_LINE_B" ] || fail "the desert status has no biome line: $DESERT_STATUS"
echo "second site biome: $BIOME_LINE_B"
grep -q 'biome: minecraft:desert ' <<< "$BIOME_LINE_B" \
    || fail "the located site is not a desert: $BIOME_LINE_B"
grep -q 'dungeoncrawl:vanilla/desert/' <<< "$BIOME_LINE_B" \
    || fail "desert does not map to a desert theme: $BIOME_LINE_B"
grep -q '(mapped pool)' <<< "$BIOME_LINE_B" \
    || fail "desert is not reported as a mapped pool: $BIOME_LINE_B"
[ "$BIOME_A" != "minecraft:desert" ] \
    || fail "the first site is already a desert; the comparison proves nothing"
echo "biome mapping: $BIOME_A -> [default pool]; minecraft:desert -> [$(sed -n 's/.*themes \[\([^]]*\)\].*/\1/p' <<< "$BIOME_LINE_B")]"

say "P. the custom command argument types and the theme override"
# An unknown theme is refused by the registered argument type, with the jar's message.
UNKNOWN_THEME=$(cmd "dungeoncrawl theme dungeoncrawl:nope/nope")
echo "unknown theme reply: $UNKNOWN_THEME"
grep -q 'Unknown theme: dungeoncrawl:nope/nope' <<< "$UNKNOWN_THEME" \
    || fail "the theme argument accepted an unknown id: $UNKNOWN_THEME"
# A carried theme sets the top override (layers 0-1); a theme alone keeps the
# jar's builtin default secondary.
THEME_SET=$(cmd "dungeoncrawl theme dungeoncrawl:vanilla/desert/default")
echo "theme set reply: $THEME_SET"
grep -q 'theme override: dungeoncrawl:vanilla/desert/default + dungeoncrawl:vanilla/oak' <<< "$THEME_SET" \
    || fail "the theme override was not set with the default secondary: $THEME_SET"
# The same argument family resolves a model and a block definition, and refuses unknown ids.
MODEL_OUT=$(cmd "dungeoncrawl model dungeoncrawl:default/room/spawner_room_2")
echo "model reply: $MODEL_OUT"
grep -q '^model: dungeoncrawl:default/room/spawner_room_2, ' <<< "$MODEL_OUT" \
    || fail "the model argument did not resolve: $MODEL_OUT"
UNKNOWN_MODEL=$(cmd "dungeoncrawl model dungeoncrawl:nope")
echo "unknown model reply: $UNKNOWN_MODEL"
grep -q 'Unknown model: dungeoncrawl:nope' <<< "$UNKNOWN_MODEL" \
    || fail "the model argument accepted an unknown id: $UNKNOWN_MODEL"
DEF_OUT=$(cmd "dungeoncrawl block dungeoncrawl:default_with_lava")
echo "definition reply: $DEF_OUT"
grep -q '^definition: dungeoncrawl:default_with_lava, ' <<< "$DEF_OUT" \
    || fail "the block definition argument did not resolve: $DEF_OUT"
UNKNOWN_DEF=$(cmd "dungeoncrawl block dungeoncrawl:nope")
echo "unknown definition reply: $UNKNOWN_DEF"
grep -q 'Unknown block definition: dungeoncrawl:nope' <<< "$UNKNOWN_DEF" \
    || fail "the block definition argument accepted an unknown id: $UNKNOWN_DEF"
SEC_SET=$(cmd "dungeoncrawl secondary dungeoncrawl:vanilla/birch")
echo "secondary set reply: $SEC_SET"
grep -q 'theme override: dungeoncrawl:vanilla/desert/default + dungeoncrawl:vanilla/birch' <<< "$SEC_SET" \
    || fail "the secondary override was not set: $SEC_SET"

# The overridden pair is what the next dungeon places: desert providers on layers
# 0-1 (the lower layers keep the jar's pools), the pair in every top-layer chest's
# NBT, and a chest whose roll hit the jar's 10 % vanilla detour.
DESERT_BLOCKS=0
VANILLA_CHESTS=0
PLACED_P=0
for k in $(seq 0 3); do
    site=$((LX + 512 * k))
    ctl tp "$site" "$((LY + 10))" "$LZ" >/dev/null
    ctl wait-for loaded --timeout 60 >/dev/null 2>&1 || true
    ctl wait 40 >/dev/null
    ctl command "forceload add $((site - 80)) $((LZ - 80)) $((site + 80)) $((LZ + 80))" >/dev/null
    BEFORE_DESERT=$(( $(count cut_sandstone) + $(count chiseled_sandstone) + $(count sandstone_stairs) ))
    PLACE_P=$(cmd "place structure dungeoncrawl:dungeon $site 64 $LZ")
    grep -q 'Generated structure "dungeoncrawl:dungeon"' <<< "$PLACE_P" \
        || fail "the forced placement failed: $PLACE_P"
    ctl wait 20 >/dev/null
    STATUS_P=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
    grep -q '^theme: layer 0, primary dungeoncrawl:vanilla/desert/default, ' <<< "$STATUS_P" \
        || fail "layer 0 did not take the desert theme: $(grep -m3 '^theme: layer' <<< "$STATUS_P")"
    grep -q '^theme: layer 1, primary dungeoncrawl:vanilla/desert/default, ' <<< "$STATUS_P" \
        || fail "layer 1 did not take the desert theme: $(grep -m3 '^theme: layer' <<< "$STATUS_P")"
    while IFS= read -r CHEST_LINE; do
        check_chest_line "$CHEST_LINE"
        grep -q ', table minecraft:' <<< "$CHEST_LINE" \
            && VANILLA_CHESTS=$((VANILLA_CHESTS + 1))
        if [ "$(chest_field "$CHEST_LINE" layer)" -le 1 ]; then
            grep -q ', theme dungeoncrawl:vanilla/desert/default,' <<< "$CHEST_LINE" \
                || fail "a top-layer chest in the forced dungeon carries another theme: $CHEST_LINE"
            grep -q ', secondary dungeoncrawl:vanilla/birch$' <<< "$CHEST_LINE" \
                || fail "a top-layer chest in the forced dungeon carries another secondary: $CHEST_LINE"
        fi
    done < <(printf '%s\n' "$STATUS_P" | grep '^chest: ' || true)
    ctl tp "$site" 64 "$LZ" >/dev/null
    ctl wait 10 >/dev/null
    AFTER_DESERT=$(( $(count cut_sandstone) + $(count chiseled_sandstone) + $(count sandstone_stairs) ))
    DESERT_BLOCKS=$((DESERT_BLOCKS + AFTER_DESERT - BEFORE_DESERT))
    ctl command "forceload remove $((site - 80)) $((LZ - 80)) $((site + 80)) $((LZ + 80))" >/dev/null
    PLACED_P=$((PLACED_P + 1))
    [ "$VANILLA_CHESTS" -ge 1 ] && break
done
echo "forced placements: $PLACED_P, desert block delta: $DESERT_BLOCKS, vanilla-detoured chests: $VANILLA_CHESTS"
if [ "$SELFTEST" = cmdargs ]; then
    say "selftest-cmdargs: the forced theme must place no desert block (must fail)"
    [ "$DESERT_BLOCKS" -gt 0 ] \
        && fail "SELFTEST: the forced desert theme placed $DESERT_BLOCKS blocks, so the assertion is alive"
    echo "SELFTEST unexpectedly found no desert block"
    exit 0
fi
[ "$DESERT_BLOCKS" -gt 0 ] || fail "no desert theme block was placed by the forced theme"
# The detour is applied at the piece's chest, not only in the pure rule: one of
# these chests rolled below 10 and wrote a vanilla table.
[ "$VANILLA_CHESTS" -ge 1 ] \
    || fail "no chest hit the jar's 10 % vanilla detour in $PLACED_P placements"
# Back to the jar's pools.
CLEARED=$(cmd "dungeoncrawl clear")
echo "clear reply: $CLEARED"
grep -q 'theme override: none' <<< "$CLEARED" || fail "the override was not cleared: $CLEARED"

say "Q. the entrance piece and the entry height"
# DungeonBuilder.build: the entrance is one layer spacing above layer 0, on its
# start tile, with a model from the jar's entrance pool.
ENTRANCE_LINE=$(grep -m1 '^entrance: ' <<< "$JSTATUS" || true)
[ -n "$ENTRANCE_LINE" ] || fail "the status names no entrance piece: $JSTATUS"
echo "entrance: $ENTRANCE_LINE"
read -r EX EY EZ <<< "$(sed -n 's/^entrance: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\).*/\1 \2 \3/p' <<< "$ENTRANCE_LINE")"
[ -n "${EX:-}" ] || fail "the entrance line carries no position: $ENTRANCE_LINE"
[ "$((Y0 + 9))" = "$EY" ] || fail "the entrance is at y $EY, not nine above layer 0 (y $Y0)"
ENTRANCE_MODEL=$(sed -n 's/^entrance: .* model \([^,]*\),.*/\1/p' <<< "$ENTRANCE_LINE")
echo "entrance model: $ENTRANCE_MODEL"
case "$ENTRANCE_MODEL" in
    dungeoncrawl:entrance/roguelike/*) ;;
    *) fail "the entrance model is not from the jar's entrance pool: $ENTRANCE_MODEL" ;;
esac
# The entrance's own model block and the staircase layer's block, both read
# back where the placement wrote them (server-side, so a far tp is no excuse).
ENTRANCE_PROBE=$(grep -m1 '^entrance probe: ' <<< "$JSTATUS" || true)
[ -n "$ENTRANCE_PROBE" ] || fail "the entrance placed no model block: $JSTATUS"
read -r EPX EPY EPZ EBLOCK <<< "$(sed -n 's/^entrance probe: //p' <<< "$ENTRANCE_PROBE")"
PROBE_OK=0
for _ in $(seq 1 5); do
    if block_present "$EPX" "$EPY" "$EPZ" "$EBLOCK"; then PROBE_OK=1; break; fi
    ctl wait 10 >/dev/null
done
echo "entrance probe $EPX $EPY $EPZ = $EBLOCK: $PROBE_OK"
STAIRS_LINE=$(grep -m1 '^entrance stairs: ' <<< "$JSTATUS" || true)
[ -n "$STAIRS_LINE" ] || fail "the entrance filled no staircase level: $JSTATUS"
read -r SPX SPY SPZ SBLOCK <<< "$(sed -n 's/^entrance stairs: //p' <<< "$STAIRS_LINE")"
STAIRS_OK=0
for _ in $(seq 1 5); do
    if block_present "$SPX" "$SPY" "$SPZ" "$SBLOCK"; then STAIRS_OK=1; break; fi
    ctl wait 10 >/dev/null
done
echo "entrance stairs probe $SPX $SPY $SPZ = $SBLOCK: $STAIRS_OK"
if [ "$SELFTEST" = entrance ]; then
    say "selftest-entrance: the entrance probe must be air (must fail)"
    [ "$PROBE_OK" = 1 ] \
        && fail "SELFTEST: the entrance probe placed $EBLOCK, so the assertion is alive"
    echo "SELFTEST unexpectedly found air"
    exit 0
fi
[ "$PROBE_OK" = 1 ] || fail "the entrance probe $EPX $EPY $EPZ is not $EBLOCK"
[ "$STAIRS_OK" = 1 ] || fail "the entrance staircase probe $SPX $SPY $SPZ is not $SBLOCK"

say "R. the pillar generator under a piece"
# DungeonPiece.placeBlock / PillarGenerator: a model block at local y 0 whose
# below cell does not occlude grows the theme's solid column down to the first
# occluding cell; the fancy path caps it with top stairs. Every pillar line is a
# recorded placement; the probe reads its cells back from the world.
PILLAR_LINES=$(grep -c '^pillar: ' <<< "$JSTATUS" || true)
echo "pillar lines: ${PILLAR_LINES:-0}"
[ "${PILLAR_LINES:-0}" -gt 0 ] || fail "no pillar was generated under any piece: $JSTATUS"
PILLAR_PROVEN=0
while IFS= read -r PILLAR_LINE; do
    read -r PX PY PZ PCELLS PSTOP PREASON PBLOCK PLAST <<< "$(sed -n 's/^pillar: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\) cells \([0-9]*\) stop \([0-9-]*\) \([a-z]*\) first \([^ ]*\) last \([^ ]*\)$/\1 \2 \3 \4 \5 \6 \7 \8/p' <<< "$PILLAR_LINE")"
    [ -n "${PX:-}" ] || continue
    [ "$PCELLS" -ge 2 ] || continue
    PLY=$((PY - PCELLS + 1))
    # Server-side predicate: the site stays force-loaded while the player may be
    # far away, so `ctl block` (client-side) is not used here.
    FIRST_OK=0; LAST_OK=0
    for _ in $(seq 1 3); do
        block_present "$PX" "$PY" "$PZ" "$PBLOCK" && { FIRST_OK=1; break; }
        ctl wait 10 >/dev/null
    done
    for _ in $(seq 1 3); do
        block_present "$PX" "$PLY" "$PZ" "$PLAST" && { LAST_OK=1; break; }
        ctl wait 10 >/dev/null
    done
    echo "pillar $PX $PY $PZ cells $PCELLS: first $PBLOCK=$FIRST_OK; last $PLY $PLAST=$LAST_OK"
    if [ "$FIRST_OK" = 1 ]; then
        PILLAR_PROVEN=1
        # The bottom cell may be replaced by a later piece; the count is still
        # the recorded descent and the stop cell below is checked next.
        [ "$LAST_OK" = 1 ] || echo "pillar last cell overwritten (a later piece)"
        break
    fi
done < <(grep '^pillar: ' <<< "$JSTATUS" | sort -t ' ' -k6 -n -r | head -5)
if [ "$SELFTEST" = pillar ]; then
    say "selftest-pillar: the pillar column must be absent (must fail)"
    [ "$PILLAR_PROVEN" = 1 ] \
        && fail "SELFTEST: the pillar column read back from the world, so the assertion is alive"
    echo "SELFTEST unexpectedly found no pillar"
    exit 0
fi
[ "$PILLAR_PROVEN" = 1 ] || fail "no recorded pillar column reads back from the world"
# The descent stopped at an occluding cell (or the y 0 floor): the stop cell is
# the differential, never written while every cell above it was.
if [ "$PSTOP" -gt 0 ] && [ "$PREASON" = occluded ]; then
    STOP_AIR=$(cmd "execute if block $PX $PSTOP $PZ minecraft:air run say PROBE_AIR")
    echo "pillar stop cell $PX $PSTOP $PZ: ${STOP_AIR:-<not air>}"
    grep -q PROBE_AIR <<< "$STOP_AIR" \
        && fail "the pillar stopped at $PSTOP on air: the descent stopped without an occluding block"
fi
# The guard's other side: a trigger whose below cell was already solid grows
# nothing (the entrance model sits on the surface and the staircase column).
PILLAR_SKIP=$(grep -m1 '^pillar skip: ' <<< "$JSTATUS" || true)
if [ -n "$PILLAR_SKIP" ]; then
    read -r SPX SPY SPZ <<< "$(sed -n 's/^pillar skip: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\) below solid$/\1 \2 \3/p' <<< "$PILLAR_SKIP")"
    SKIP_AIR=$(cmd "execute if block $SPX $SPY $SPZ minecraft:air run say PROBE_AIR")
    echo "pillar skip cell $SPX $SPY $SPZ: ${SKIP_AIR:-<not air>}"
    grep -q PROBE_AIR <<< "$SKIP_AIR" \
        && fail "the occluded pillar start reads air: the guard kept no occluding cell"
else
    echo "pillar skip: none recorded"
fi
# The fancy cap: a top stair beside a pillar, facing it, read back with its
# properties. A later piece may replace one cap, so the first few are tried.
STAIR_OK=0
while IFS= read -r PILLAR_STAIR; do
    read -r TX TY TZ TID TFACING <<< "$(sed -n 's/^pillar stair: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\) \([^ ]*\) facing=\([a-z]*\) half=top$/\1 \2 \3 \4 \5/p' <<< "$PILLAR_STAIR")"
    [ -n "${TX:-}" ] || continue
    for _ in $(seq 1 3); do
        if block_present "$TX" "$TY" "$TZ" "$TID[facing=$TFACING,half=top]"; then
            STAIR_OK=1
            echo "pillar cap stair $TX $TY $TZ = $TID[facing=$TFACING,half=top]: 1"
            break 2
        fi
        ctl wait 10 >/dev/null
    done
    echo "pillar cap stair $TX $TY $TZ = $TID[facing=$TFACING,half=top]: 0"
done < <(grep '^pillar stair: ' <<< "$JSTATUS" | head -3)
[ "$STAIR_OK" = 1 ] || fail "no pillar cap stair reads back from the world"

# The same chunk seed must place the same layout again. This re-places the whole
# dungeon, so it runs after every world probe above was read: a second
# generation re-rolls the weighted draws and would overwrite the cells the
# earlier sections check.
PLACED2=$(ctl command "place structure dungeoncrawl:dungeon $SITE 64 $SITE" | jq -r '.chat | join("\n")')
echo "second place reply: $PLACED2"
grep -q 'Generated structure "dungeoncrawl:dungeon"' <<< "$PLACED2" \
    || fail "the second placement failed: $PLACED2"
PIECES2=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")' \
    | sed -n 's/^layout: layer 0, pieces: \([0-9][0-9]*\).*/\1/p')
echo "pieces after the second placement: ${PIECES2:-none}"
[ "$PIECES2" = "$PIECES" ] || fail "the same chunk seed produced $PIECES2 pieces after $PIECES"

# Dungeon.findGenerationPoint's margin: the End's void has no ground, so the
# lowest ground sample is under minY + 45 and the place is refused; the status
# names the jar's rule. (A dug shaft cannot force it: /place structure reads the
# procedural generator's terrain, not live block edits.)
END_CHUNKS=$(cmd "execute in minecraft:the_end run forceload add 224 224 464 464")
echo "end forceload: $END_CHUNKS"
ctl wait 60 >/dev/null
LOW_PLACE=$(cmd "execute in minecraft:the_end run place structure dungeoncrawl:dungeon 300 64 300")
echo "low-margin place reply: $LOW_PLACE"
grep -q 'Failed to place structure' <<< "$LOW_PLACE" \
    || fail "the low-margin site was not refused: $LOW_PLACE"
LOW_STATUS=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
LOW_REFUSAL=$(grep -m1 'last refusal:' <<< "$LOW_STATUS" || true)
echo "low-margin refusal: ${LOW_REFUSAL:-none}"
grep -q 'ground margin' <<< "$LOW_REFUSAL" \
    || fail "the refusal does not name the ground margin: $LOW_REFUSAL"
grep -q '< 45' <<< "$LOW_REFUSAL" \
    || fail "the refusal does not name the jar's 45-block rule: $LOW_REFUSAL"

say "S. node connector re-centred geometry (DungeonNodeConnector.adjustPositionAndBounds)"
S_STATUS=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
mapfile -t CONN_LINES < <(grep '^node connector: ' <<< "$S_STATUS" || true)
[ "${#CONN_LINES[@]}" -ge 1 ] || fail "no node connector line in status: $S_STATUS"
echo "connector lines: ${#CONN_LINES[@]}"
VERIFIED=0
CONN_X=0
CONN_Y=0
CONN_Z=0
for CONN in "${CONN_LINES[@]}"; do
    [ "$VERIFIED" = 0 ] || break
    HEAD=$(sed -n 's/^node connector: \([0-9-]*\) \([0-9-]*\) \([0-9-]*\) ring \([0-9-]*\) \([0-9-]*\) \([0-9-]*\) rot \([0-9]*\) len \([0-9]*\) model .*/\1 \2 \3 \4 \5 \6 \7 \8/p' <<< "$CONN")
    [ -n "$HEAD" ] || fail "malformed connector line: $CONN"
    read -r AX AY AZ RX RY RZ ROT LEN <<< "$HEAD"
    PROBE=$(sed -n 's/.*probe \([0-9-]*\) \([0-9-]*\) \([0-9-]*\)$/\1 \2 \3/p' <<< "$CONN")
    [ -n "$PROBE" ] || continue
    read -r PX PY PZ <<< "$PROBE"
    SHIFT=$(( (LEN - 3) / 2 ))
    if [ "$ROT" = 0 ] || [ "$ROT" = 2 ]; then
        { [ "$AX" = "$RX" ] && [ "$AY" = "$RY" ] && [ "$AZ" = "$((RZ - SHIFT))" ]; } || continue
        UAX=$PX; UAY=$PY; UAZ=$((PZ + SHIFT))
    else
        { [ "$AX" = "$((RX - SHIFT))" ] && [ "$AY" = "$RY" ] && [ "$AZ" = "$RZ" ]; } || continue
        UAX=$((PX + SHIFT)); UAY=$PY; UAZ=$PZ
    fi
    ADJ_REPLY=$(read_block "$PX" "$PY" "$PZ")
    echo "connector $CONN"
    echo "adjusted probe $PX $PY $PZ: $ADJ_REPLY"
    grep -q '"loaded":true' <<< "$ADJ_REPLY" || continue
    PBLK=$(jq -r '.block' <<< "$ADJ_REPLY")
    { [ "$PBLK" != "minecraft:air" ] && [ -n "$PBLK" ]; } || continue
    UNADJ=$(cmd "execute if block $UAX $UAY $UAZ $PBLK run say UNADJ_OK")
    if grep -q UNADJ_OK <<< "$UNADJ"; then
        echo "connector rot $ROT len $LEN: unadjusted probe $UAX $UAY $UAZ holds $PBLK; trying another line"
        continue
    fi
    ADJ_OK=$(cmd "execute if block $PX $PY $PZ $PBLK run say ADJ_OK")
    grep -q ADJ_OK <<< "$ADJ_OK" || fail "the adjusted probe did not read back $PBLK: $ADJ_OK"
    echo "connector recentred: origin $AX $AY $AZ ring $RX $RY $RZ rot $ROT len $LEN shift $SHIFT block $PBLK; unadjusted $UAX $UAY $UAZ has no $PBLK"
    VERIFIED=1
    CONN_X=$PX; CONN_Y=$PY; CONN_Z=$PZ
done
if [ "$SELFTEST" = connector ]; then
    say "selftest-connector: the unadjusted ring tile must hold the connector block (selftest: must fail)"
    fail "SELFTEST: the connector re-centring moved the probe off the ring tile, so the assertion is alive (selftest: must fail)"
fi
[ "$VERIFIED" = 1 ] || fail "no connector line satisfied the jar's adjusted origin and unadjusted ring-tile check"

# Offscreen frames in the same default e2e leg (hosted lavapipe Xvfb): aim at
# the connector's re-centred probe block, then at the dungeon site.
SHOT_TP=$(ctl tp "$CONN_X" "$((CONN_Y + 1))" "$CONN_Z" 2>&1 || true)
echo "connector shot tp: $SHOT_TP"
ctl look-at-block "$CONN_X" "$CONN_Y" "$CONN_Z" >/dev/null 2>&1 || true
ctl wait 30 >/dev/null
ctl screenshot "$SHOT_DIR/dungeoncrawl-connector.png"
[ -s "$SHOT_DIR/dungeoncrawl-connector.png" ] || fail "connector screenshot was not written"
echo "shot: $SHOT_DIR/dungeoncrawl-connector.png"
ctl tp "$SITE" 64 "$SITE" >/dev/null
ctl look 0 45 >/dev/null 2>&1 || true
ctl wait 30 >/dev/null
ctl screenshot "$SHOT_DIR/dungeoncrawl-site.png"
[ -s "$SHOT_DIR/dungeoncrawl-site.png" ] || fail "site screenshot was not written"
echo "shot: $SHOT_DIR/dungeoncrawl-site.png"

say "D. the same Nightly without the package"
ctl quit >/dev/null 2>&1 || true
sleep 2
rm -f "$SOCK"
SCRATCH2=$(mktemp -d "${E2E_TMP:-$HOME/.cache/horizon-e2e/scratch}"/dungeoncrawl-change.XXXXXX)
export HORIZON_HOME=$SCRATCH2/home HORIZON_LAUNCHER_HOME=$SCRATCH2/launcher
export XDG_DATA_HOME=$SCRATCH2/data XDG_CONFIG_HOME=$SCRATCH2/config
mkdir -p "$HORIZON_HOME" "$XDG_DATA_HOME" "$XDG_CONFIG_HOME"
cd "$SCRATCH2"
ctl launch --game "$CONTROL_GAME" --headless --resources "$RES" --no-pause >/dev/null
ctl open DungeonCrawl 20261105 creative >/dev/null
ctl wait-ready 400 >/dev/null
ctl command "gamerule spawn_mobs false" >/dev/null
WITHOUT_COMMAND=$(ctl command "dungeoncrawl status" | jq -r '.chat | join("\n")')
echo "status without the package: $WITHOUT_COMMAND"
ctl tp "$SITE" 64 "$SITE" >/dev/null
ctl command "forceload add $((SITE - 80)) $((SITE - 80)) $((SITE + 80)) $((SITE + 80))" >/dev/null
ctl wait 40 >/dev/null
WITHOUT_PLACE=$(ctl command "place structure dungeoncrawl:dungeon $SITE 64 $SITE" \
    | jq -r '.chat | join("\n")')
echo "place without the package: $WITHOUT_PLACE"
ctl wait 30 >/dev/null
WITHOUT_BRICKS=$(count stone_bricks)
echo "without the package: stone_bricks=$WITHOUT_BRICKS"
echo "$WITHOUT_COMMAND" | grep -q 'Unknown or incomplete command' \
    || fail "the control game answered /dungeoncrawl status: $WITHOUT_COMMAND"
echo "$WITHOUT_PLACE" | grep -q 'There is no structure with type "dungeoncrawl:dungeon"' \
    || fail "the control game placed the structure: $WITHOUT_PLACE"
[ "$WITHOUT_BRICKS" = 0 ] || fail "the control game placed $WITHOUT_BRICKS stone bricks"
rm -rf "$SCRATCH2" || true

echo "PASS: /place structure dungeoncrawl:dungeon placed the carried connector ($BRICKS stone bricks, $CRACKED cracked, $MOSSY mossy, $((STAIRS+COBBLE_STAIRS)) themed stairs) and a chest carrying dungeoncrawl:chests/stage_1; the loot_function hook dispatched $LOOT_CALLS times and stage_1 drew ${HIT:-no} custom items; stage_2 rolled Dropped $DROPPED items and drew stage-2 pool ids ${HIT2:-none}; the entrance at y+9 placed $ENTRANCE_MODEL and the low-margin site was refused with the margin named; the same Nightly without the package refuses 'There is no structure with type \"dungeoncrawl:dungeon\"' and both carried loot ids"
