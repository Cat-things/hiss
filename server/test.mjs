import test from 'node:test'
import assert from 'node:assert/strict'
import {createHmac} from 'node:crypto'
import {listen} from './server.mts'

test('heartbeat authentication, sequence and game time', async t => {
  const app = listen(0)
  t.after(() => app.close())
  await new Promise(resolve => app.once('listening',resolve))
  const post = (route,body) => fetch('http://127.0.0.1:'+app.address().port+'/'+route,{method:'POST',body:JSON.stringify(body)})
  const {id,key} = await (await post('session',{})).json()
  const send = (seq,ms,secret=key) => {
    const data = JSON.stringify({v:1,id,seq,ms,flags:0})
    const mac = createHmac('sha256',Buffer.from(secret,'hex')).update(data).digest('hex')
    return post('heartbeat',{data,mac})
  }
  assert.equal((await send(1,0,'00')).status,401)
  assert.equal((await send(1,0)).status,200)
  assert.equal((await send(1,0)).status,409)
  assert.equal((await send(2,60000)).status,422)
})
