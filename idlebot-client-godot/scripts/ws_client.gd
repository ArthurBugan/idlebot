extends Node
## Low-level WebSocket client for the `idlebot-godot-bridge`.
##
## The bridge protocol is JSON over WebSocket: every message is an object
## with a `type` field (snake_case). This node wraps the raw socket, parses
## the JSON, and emits typed signals so callers never touch the wire format.
##
## Uses the standard Godot 4.x `WebSocketPeer` (polled every frame).
##
## Client -> bridge: connect, login, update_profile, move, heartbeat,
## plant, harvest, clean, claim_idle, teleport.
## Bridge -> client: connected, error, row, reducer, teleport.

signal socket_connected()
signal connected(identity: String)
signal error(message: String)
signal row(table: String, op: String, data: Variant)
signal reducer(name: String, ok: bool, message: String)
signal teleported(q: int, r: int)

const DEFAULT_URL := "ws://127.0.0.1:9400"
const URL_ENV_HINT := "BRIDGE_WS_ADDR"

var ws: WebSocketPeer = null
var _json := JSON.new()
var _pending_url := ""   # set when open() is called before the socket exists

func _init(url: String = "") -> void:
	if url != "":
		_pending_url = url

## Open a WebSocket connection to the bridge. Returns false on immediate
## failure (only if the URL is malformed; real connect errors surface
## later via the `error` signal).
func open(url: String = DEFAULT_URL) -> bool:
	if ws != null:
		return true
	ws = WebSocketPeer.new()
	var err := ws.connect_to_url(url)
	if err != OK:
		push_error("failed to connect to " + url + " (error " + str(err) + ")")
		ws = null
		return false
	return true

## Is the underlying socket connected? (Not necessarily to the bridge; see
## the `connected` signal for the bridge-level round-trip.)
func get_is_connected() -> bool:
	return ws != null and ws.get_ready_state() == WebSocketPeer.STATE_OPEN

## Send a JSON object to the bridge. Returns true if the frame was queued.
func send_message(dict: Dictionary) -> bool:
	if ws == null or ws.get_ready_state() != WebSocketPeer.STATE_OPEN:
		return false
	var err := ws.send_text(_json.stringify(dict))
	return err == 0

func _process(_delta: float) -> void:
	if ws == null:
		return
	ws.poll()
	var state := ws.get_ready_state()
	if state == WebSocketPeer.STATE_OPEN:
		while ws.get_available_packet_count() > 0:
			var packet := ws.get_packet()
			if not ws.was_string_packet():
				push_warning("bridge sent a binary frame; ignoring")
				continue
			_handle_text(packet.get_string_from_utf8())
	elif state == WebSocketPeer.STATE_CLOSED:
		var code := ws.get_close_code()
		var reason := ws.get_close_reason()
		emit_signal("error", "websocket closed (" + str(code) + "): " + reason)
		ws = null

func _handle_text(text: String) -> void:
	var parse_err := _json.parse(text)
	if parse_err != OK:
		push_warning("bridge sent bad JSON (error " + str(parse_err) + "): " + text.substr(0, 80))
		return
	var parsed: Variant = _json.data
	if not (parsed is Dictionary):
		push_warning("bridge sent non-JSON data")
		return
	var msg: Dictionary = parsed
	match msg.get("type", ""):
		"connected":
			emit_signal("connected", msg.get("identity", ""))
		"error":
			emit_signal("error", msg.get("message", ""))
		"row":
			emit_signal("row", msg.get("table", ""), msg.get("op", ""), msg.get("data", null))
		"raw_row":
			emit_signal("row", msg.get("table", ""), msg.get("op", ""), msg.get("data", {}))
		"reducer":
			emit_signal("reducer", msg.get("name", ""), msg.get("ok", false), msg.get("message", ""))
		"teleport":
			emit_signal("teleported", int(msg.get("q", 0)), int(msg.get("r", 0)))
		_:
			push_warning("unknown bridge message type: " + str(msg.get("type", "")))
