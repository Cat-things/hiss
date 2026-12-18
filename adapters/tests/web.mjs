import {verifyAssets} from '../turbowarp/hiss.mjs'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {mkdtempSync,mkdtempDisposableSync,writeFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join,resolve} from 'node:path'
using temp = mkdtempDisposableSync(join(tmpdir(),'hiss-'))
const cwd = temp.path
const run = (...args) => execFileSync(resolve('target/release/hiss'+(process.platform==='win32'?'.exe':'')),args,{cwd})
run('keygen')
const game = mkdtempSync(join(cwd,'game'))
writeFileSync(join(game,'project.json'),'{}')
run('sign',game)
const manifest = JSON.parse(readFileSync(join(game,'hiss-manifest.json')))
const key = readFileSync(join(cwd,'hiss.key.pub'),'utf8')
const check = () => verifyAssets(manifest,key,path => readFileSync(join(game,path)))
assert.deepEqual(await check(),[])
writeFileSync(join(game,'project.json'),'[]')
assert.deepEqual(await check(),['project.json'])
manifest.files = []
await assert.rejects(check)
