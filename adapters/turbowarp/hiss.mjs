const utf8 = new TextEncoder()
function bytes(hex, length) {
  if (typeof hex !== 'string' || hex.length !== length * 2 || /[^a-f0-9]/i.test(hex))
    throw new Error('Invalid hex')
  return Uint8Array.from(hex.match(/../g), pair => parseInt(pair,16))
}

export async function verifyAssets(manifest, publicKey, readAsset) {
  if (manifest.version !== 1) throw new Error('Unsupported manifest')
  const files = manifest.files.map(({path,size,sha256}) => ({path,size,sha256}))
  const body = utf8.encode(JSON.stringify({version:1,files}))
  const key = await crypto.subtle.importKey('raw',bytes(publicKey.trim(),32),'Ed25519',false,['verify'])
  if (!await crypto.subtle.verify('Ed25519',key,bytes(manifest.signature,64),body))
    throw new Error('Invalid signature')
  const changed = []
  for (const {path,size,sha256} of files) {
    const data = await readAsset(path)
    if (!data || data.byteLength !== size) {
      changed.push(path)
      continue
    }
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256',data))
    if (!bytes(sha256,32).every((b,i) => digest[i] === b)) changed.push(path)
  }
  return changed
}

export function register(Scratch, changed) {
  const clean = changed.length === 0
  Scratch.extensions.register({
    getInfo: () => ({id:'hiss', name:'Hiss', blocks:[
      {opcode:'intact',blockType:Scratch.BlockType.BOOLEAN,text:'signed assets intact?'}
    ]}),
    intact: () => clean
  })
}
