# IPC protocol v1

The Manager and `xierusd` exchange one UTF-8 JSON object per Unix-socket connection, terminated by `\n`. Requests and responses are limited to 16 KiB.

## Request

```json
{
  "version": 1,
  "request_id": "random-client-id",
  "command": "allow_uid",
  "uid": 10234,
  "auth": "64 hexadecimal characters",
  "params": {}
}
```

Required fields are `version` and `command`. `request_id`, `uid`, `auth`, and `params` are command-dependent or have safe defaults. Unknown fields are ignored so clients may add optional metadata without breaking v1 daemons.

## Response

```json
{
  "version": 1,
  "request_id": "random-client-id",
  "success": true,
  "code": 0,
  "message": "UID 10234 allowed",
  "data": {
    "uid": 10234,
    "decision": "allow"
  }
}
```

`data` is command-specific and may be omitted for an empty result.

## Commands

| Command | UID | Mutation | Result |
| --- | ---: | ---: | --- |
| `ping` | no | no | daemon version |
| `version` | no | no | daemon, kernel, protocol, ABI versions |
| `status` | no | no | active state and policy counters |
| `list` | no | no | persisted policy records |
| `check_uid` | yes | no | effective kernel decision |
| `allow_uid` | yes | yes | Allow policy |
| `deny_uid` | yes | yes | Deny policy |
| `revoke_uid` | yes | yes | Ask/default policy |
| `logs` | no | no | up to 500 recent audit events |
| `clear_logs` | no | yes | clears log, then records the clear event |

## Error codes

| Range | Meaning |
| --- | --- |
| `0` | success |
| `1001`–`1006` | malformed/version/command/UID/auth/rate errors |
| `2001` | kernel interface error |
| `3001` | persistent storage or audit error |
| `9000` | unexpected internal error |

Authentication failure messages are intentionally generic. Detailed reasons stay in daemon diagnostics rather than being returned to an untrusted peer.

