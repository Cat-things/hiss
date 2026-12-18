# Run the heartbeat demo

The [Node server](https://github.com/Cat-things/hiss/tree/main/server) compares reported game time with its own clock. Run it locally with Node 24.12 or newer. The game adapters do not start a connection automatically.

## Try two requests

From the repository root run `node server/server.mts`. Leave it running. Save the example below as `client.mjs` outside your signed game directory and run `node client.mjs` in another terminal.

```js
import {createHmac} from 'node:crypto'

async function post(route, payload) {
  return fetch('http://127.0.0.1:8787/' + route, {
    method: 'POST',
    headers: {'Content-Type': 'application/json'},
    body: JSON.stringify(payload)
  })
}

const session = await post('session', {})
if (!session.ok) throw new Error('Session failed: ' + session.status)
const {id, key} = await session.json()
const data = JSON.stringify({v: 1, id, seq: 1, ms: 0, flags: 0})
const mac = createHmac('sha256', Buffer.from(key, 'hex'))
  .update(data).digest('hex')
const first = await post('heartbeat', {data, mac})
console.log(first.status, await first.json())
const replay = await post('heartbeat', {data, mac})
console.log(replay.status)
```

Expect HTTP 200 with `review: false`, then 409 because sequence 1 was already accepted. Stop the demo with Ctrl+C. To run the automated test on a temporary port, use `node --test server/test.mjs`.

## Send repeated heartbeats

Create one session per run. Every five seconds, send the next integer sequence starting at 1, cumulative unscaled game milliseconds since session start and [build flags](Checks.md) from 0 to 7. Handle negative verification errors separately. Sign the exact UTF-8 string stored in `data`. Decode the session key from hex before computing the HMAC. Never send your build-signing key.

| HTTP | Meaning and response |
| --- | --- |
| 201 | Session created. Keep the id and key in memory. |
| 200 | Accepted. A nonzero flag sets `review` to true. |
| 400 | Check JSON, field types, protocol version and lowercase MAC format. |
| 401 | Unknown session, invalid MAC or inactivity over 15 seconds. |
| 404 / 405 | Check the path and use POST. |
| 409 | Sequence out of order or elapsed time decreased. |
| 413 | Request exceeds the demo's 4096-character limit. |
| 422 | Reported time exceeded 1.10 times server elapsed time plus 1000 ms. |
| 429 | The demo has reached 1024 active sessions. |

## Multiplayer boundary

This loopback demo allows anonymous sessions. A client possessing the session key can authenticate false data. An idle session is rejected on a later request. The demo does not disconnect a player who stops sending reports.

In your game backend, bind sessions to authenticated players, require encrypted transport, enforce missed-heartbeat deadlines and validate game actions against authoritative state. For example, check a reward against a server-recorded level completion and reject duplicate claims independently of client flags.

---

[Guide home](Home.md) · [Troubleshooting](Troubleshooting.md)
