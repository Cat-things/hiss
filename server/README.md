# Local heartbeat verifier

Use Node 24.12+ and run `node server/server.mts`. The demo listens on `127.0.0.1:8787`. Run `node --test server/test.mjs` to exercise a real HTTP session on a temporary port.

1. POST `{}` to `/session`. Save the returned session id and hex key in memory. Start counting unscaled game milliseconds.
2. Every five seconds, serialize the following object as the string `data`. Replace the id and advance the sequence from 1. Use the build verification bitmask for flags. Handle negative verification errors separately.

   ```json
   {"v":1,"id":"session-id","seq":1,"ms":5000,"flags":0}
   ```

3. POST `{"data":"...","mac":"..."}` to `/heartbeat`. Compute the lowercase hex HMAC-SHA256 of the exact UTF-8 data string using the decoded session key. See the [working client](test.mjs).
4. Expect HTTP 200 and a boolean `review`. Nonzero flags set it to true. A 401 means authentication failed or the session expired after 15 seconds of inactivity. A 409 means out-of-order data. A 422 means game time exceeded 110% of elapsed server time plus one second.

This is a loopback demo. Anyone can create a session and a modified client can sign false reports. There is no account authentication, persistent ban list or authoritative gameplay simulation. For multiplayer, issue sessions through your authenticated game backend, use encrypted transport, and have the backend enforce timeouts and gameplay rules independently.
