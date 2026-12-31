// Run only a staged build or a freshly extracted package. Never open a user's library.
const { chromium } = require('playwright-core')
const { spawn } = require('node:child_process')
const { once } = require('node:events')
const fs = require('node:fs')
const path = require('node:path')
const assert = require('node:assert/strict')
const folder = path.resolve(process.argv[2])
const full = process.argv.includes('--import')
const temp = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'LowKey smoke '))
async function run() {
  const errors = []
  let browser, proc, timeout
  try {
    for (const f of ['LowKey.exe','DirectML.dll','LowKey.example.json','htdemucs.onnx']) {
      if (full || f.endsWith('.dll') || f.endsWith('.exe'))
        fs.copyFileSync(path.join(folder,f),path.join(temp,f))
    }
    const cfg = JSON.parse(fs.readFileSync(path.join(full ? temp : path.resolve(__dirname,'..'),'LowKey.example.json')))
    cfg.imports.find_album_art = false
    cfg.separation.engine = 'cpu'
    cfg.separation.threads = 2
    fs.writeFileSync(path.join(temp,'LowKey.json'),JSON.stringify(cfg))
    proc = spawn(path.join(temp,'LowKey.exe'),['--test'],{windowsHide:true,cwd:temp})
    proc.stderr.on('data',chunk=>{ if(/error|failed/i.test(chunk.toString())) console.error(chunk.toString().slice(-500)) })
    const url = await new Promise((resolve,reject)=>{
      timeout = setTimeout(()=>reject(Error('Startup timed out')),30000)
      let output = ''
      proc.on('error',reject)
      proc.on('exit',code=>reject(Error('Exited during startup: '+code)))
      proc.stdout.on('data',bytes=>{
        output += bytes.toString()
        const match = output.match(/http:\/\/127\.0\.0\.1:\d+(?=\s)/)
        if(match){clearTimeout(timeout);resolve(match[0])}
      })
    })
    browser = await chromium.launch({channel:'chrome', headless:true,args:['--mute-audio']})
    const page = await browser.newPage()
    page.on('pageerror',e=>errors.push(e.message))
    page.on('response',r=>{if(r.status()>=400)errors.push(r.url()+' '+r.status())})
    await page.goto(url)
    await page.locator('#choose').waitFor()
    assert.equal(await page.locator('#engine').inputValue(),'cpu')
    assert.equal(await page.locator('#autoArt').isChecked(),false)
    if(full) {
      await page.locator('#file').setInputFiles(path.join(folder,'assets','A Minor Scale.mp3'))
      await page.locator('#score svg, #error:not(:empty)').first().waitFor({timeout:360000})
      assert.equal(await page.locator('#error').innerText(),'')
      assert.match(await page.locator('#summary').innerText(),/32 detected notes/)
      await page.click('#play')
      await page.waitForFunction(()=>Number(document.querySelector('#seek').value)>.05)
      await page.keyboard.press('w')
      await page.waitForFunction(()=>Number(document.querySelector('#seek').value)===0)
      await page.click('#back')
      await page.locator('.open').first().click()
      await page.locator('#score svg').first().waitFor()
    }
    assert.deepEqual(errors,[])
    console.log(full?'Packaged MP3 import, playback and reopen passed':'LowKey launch and browser smoke test passed')
  } finally {
    clearTimeout(timeout)
    if(proc?.pid && proc.exitCode===null) {
      const stopped=once(proc,'exit')
      proc.kill()
      await stopped
    }
    await browser?.close()
    fs.rmSync(temp,{recursive:true,force:true,maxRetries:3})
  }
}
run().catch(e=>{console.error(e);process.exitCode=1})
