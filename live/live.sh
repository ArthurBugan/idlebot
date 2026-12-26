#!/bin/zsh
set -e
REPO=${0:A:h:h}
L=${IDLEBOT_LIVE_DIR:-$HOME/Documents/idlebot-live}
PORT=${IDLEBOT_LIVE_PORT:-3200}
URL=http://127.0.0.1:$PORT
CFG=$L/cli.toml
WASM=$REPO/target/wasm32-unknown-unknown/release/idlecore_server.wasm
mkdir -p $L && chmod 700 $L

st() { spacetime --config-path $CFG "$@"; }
login() { [ -s $CFG ] || spacetime --config-path $CFG login --server-issued-login $URL >/dev/null 2>&1; }
up() { curl -s -m 2 $URL/v1/ping >/dev/null; }
build() { (cd $REPO && cargo build --release -q -p idlecore-server --target wasm32-unknown-unknown $@ </dev/null); }
publish() { st publish -s $URL -b $WASM --yes=all nestfeed 2>&1 | grep -v UNSTABLE | tail -2; }

case $1 in
  start)
    if up; then echo "Servidor da live já está ligado em $URL"; exit 0; fi
    nohup spacetime start --listen-addr 0.0.0.0:$PORT --data-dir $L/stdb > $L/server.log 2>&1 &
    echo $! > $L/server.pid
    for i in {1..30}; do up && break; sleep 0.5; done
    up || { echo "O servidor não subiu; veja $L/server.log"; exit 1; }
    login
    echo "Servidor da live ligado em $URL (dados em $L/stdb)"
    IP=$(ipconfig getifaddr en0 2>/dev/null || ipconfig getifaddr en1 2>/dev/null)
    [ -n "$IP" ] && echo "No Windows, use o servidor http://$IP:$PORT";;
  ip)
    echo "http://$(ipconfig getifaddr en0 2>/dev/null || ipconfig getifaddr en1 2>/dev/null):$PORT";;
  stop)
    [ -f $L/server.pid ] && kill $(cat $L/server.pid) && rm $L/server.pid && echo "Servidor da live desligado";;
  publish)
    login; build; publish;;
  restore)
    login
    DUMP=${2:-$(ls -t $L/dumps/*.json.gz | head -1)}
    echo "Restaurando $DUMP"
    build --features restore; publish
    python3 $REPO/tools/backup.py restore $DUMP --server $URL --config $CFG --skip auth_key,steam_session
    build; publish;;
  dump)
    python3 $REPO/tools/backup.py dump --server nestfeed --out $L/dumps;;
  bridge)
    shift
    cd $REPO/live
    ID=$(bun bridge.ts --server $URL --identity)
    st sql -s $URL nestfeed "INSERT INTO live_bridge (identity) VALUES ('$ID')" >/dev/null 2>&1 || true
    exec bun bridge.ts --server $URL "$@";;
  game)
    cd $REPO
    IDLEBOT_SERVER=$URL IDLEBOT_LIVE=1 exec cargo run --profile fast -q -p idlecore-client --bin idlecore-client;;
  windows)
    W=x86_64-pc-windows-gnu
    OUT=$REPO/dist/idlebot-live
    cd $REPO
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc CXX_x86_64_pc_windows_gnu=x86_64-w64-mingw32-g++ AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar \
      CARGO_TARGET_DIR=$REPO/target/windows cargo build --release -q -p idlecore-client --bin idlecore-client --target $W || exit 1
    rm -rf $OUT && mkdir -p $OUT
    cp $REPO/target/windows/$W/release/idlecore-client.exe $OUT/idlebot-live.exe
    rsync -a --exclude '*.import' $REPO/crates/idlecore-client/assets/ $OUT/assets/
    cd $REPO/live
    bun install --silent
    bun build --compile --minify --target=bun-windows-x64 bridge.ts --outfile $OUT/idlebot-live-bridge.exe
    (cd $REPO/dist && rm -f idlebot-live-windows.zip && zip -qr idlebot-live-windows.zip idlebot-live)
    echo "Pacote do Windows em dist/idlebot-live-windows.zip (pasta dist/idlebot-live)";;
  sql)
    st sql -s $URL nestfeed "$2" 2>&1 | grep -v UNSTABLE;;
  logs)
    st logs -s $URL nestfeed 2>&1 | tail -${2:-40};;
  *)
    echo "Use: live.sh start | stop | publish | restore [dump] | dump | bridge --host <personagem> (--user <canal> | --fake) | ip | game | windows | sql \"...\" | logs";;
esac
