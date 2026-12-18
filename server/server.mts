import {createServer} from 'node:http'
import {randomBytes, createHmac, timingSafeEqual} from 'node:crypto'

type Session = {key: Buffer, start: number, last: number, seq: number, ms: number}
const ttl = 15000

export function listen(port = 8787) {
  const sessions = new Map<string, Session>()
  return createServer(async (req, res) => {
    function reply(status: number, body: object = {}) {
      res.writeHead(status, {'Content-Type':'application/json','Cache-Control':'no-store'})
      res.end(JSON.stringify(body))
    }
    if (req.method !== 'POST') return reply(405)
    try {
      let raw = ''
      req.setEncoding('utf8')
      for await (const chunk of req) {
        raw += chunk
        if (raw.length > 4096) return reply(413)
      }
      const now = performance.now()
      if (req.url === '/session') {
        for (const [id,s] of sessions) if (now - s.last > ttl) sessions.delete(id)
        if (sessions.size >= 1024) return reply(429)
        const id = randomBytes(16).toString('hex')
        const key = randomBytes(32)
        sessions.set(id,{key,start:now,last:now,seq:0,ms:0})
        return reply(201,{id,key:key.toString('hex')})
      }
      if (req.url !== '/heartbeat') return reply(404)
      const {data, mac} = JSON.parse(raw)
      if (typeof data !== 'string' || typeof mac !== 'string' || !/^[a-f0-9]{64}$/.test(mac)) return reply(400)
      const {v,id,seq,ms,flags} = JSON.parse(data)
      const s = sessions.get(id)
      if (!s || now - s.last > ttl) return reply(401)
      const expected = createHmac('sha256',s.key).update(data).digest()
      if (!timingSafeEqual(expected,Buffer.from(mac,'hex'))) return reply(401)
      if (v !== 1 || ![seq,ms,flags].every(Number.isSafeInteger) || flags < 0 || flags > 7) return reply(400)
      if (seq !== s.seq + 1 || ms < s.ms) return reply(409)
      if (ms > (now - s.start) * 1.1 + 1000) return reply(422,{reason:'clock'})
      Object.assign(s,{seq,ms,last:now})
      return reply(200,{review:flags !== 0})
    } catch { reply(400) }
  }).listen(port,'127.0.0.1')
}

if (import.meta.main) listen().on('listening',() => console.log('Hiss listening on http://127.0.0.1:8787'))
