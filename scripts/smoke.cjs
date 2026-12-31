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
    if(full) fs.writeFileSync(path.join(temp,'LowKey.json'),JSON.stringify(cfg))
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
    page.on('response',r=>{if(r.status()>=400 && !r.url().startsWith('https://api.github.com/'))errors.push(r.url()+' '+r.status())})
    await page.goto(url)
    page.setDefaultTimeout(10000)
    if(!full) {
      await page.waitForSelector('#wizard[open]')
      assert(await page.isDisabled('#initialEngine option[value=cuda]'))
      assert(await page.isDisabled('#engine option[value=cuda]'))
      assert.equal(await page.inputValue('#engine'),'cpu')
      await page.selectOption('#initialEngine','cpu')
      await page.click('#setupNext')
      await page.selectOption('#initialView','both')
      await page.check('#initialCount')
      await page.uncheck('#initialArt')
      await page.click('#setupBack')
      await page.click('#setupNext')
      await Promise.all([page.waitForEvent('load'),page.click('#setupNext')])
      const saved=JSON.parse(fs.readFileSync(path.join(temp,'LowKey.json')))
      assert.equal(saved.practice.view,'both')
      assert(saved.practice.count_in)
      assert.equal(await page.evaluate(()=>lowkeyConfig.practice.view),'both')
    }
    assert(!await page.isVisible('#wizard'))
    await page.click('#preferencesBtn')
    await page.waitForSelector('#preferences[open]')
    const controls=await page.locator('#preferences [id^=pref-]').evaluateAll(nodes=>nodes.map(n=>n.id))
    for(const [section,items] of Object.entries(cfg)){
      for(const key of Object.keys(items)){
        if(key!=='reference_folders')assert(controls.includes('pref-'+section+'-'+key),key)
      }
    }
    const category=key=>page.click('#preferences nav [data-group='+key+']')
    await category('rocksmith')
    await page.fill('#pref-rocksmith-scan_depth','0')
    await page.click('#prefsSave')
    assert(await page.isVisible('#preferences'))
    await page.fill('#pref-rocksmith-scan_depth','12')
    await page.uncheck('#pref-rocksmith-enabled')
    await page.getByText('+ Add folder',{exact:true}).click()
    await page.locator('[aria-label="Reference folder"]').last().fill('My charts')
    await category('audio')
    await page.fill('#pref-separation-shifts','2')
    await category('files')
    await page.fill('#pref-imports-pdf_pages','33')
    await category('startup')
    await page.uncheck('#pref-startup-open_browser')
    const savePrefs=()=>Promise.all([page.waitForEvent('load'),page.click('#prefsSave')])
    await savePrefs()
    assert(!await page.isVisible('#rsPanel'))
    const prefs=JSON.parse(fs.readFileSync(path.join(temp,'LowKey.json')))
    assert.deepEqual(prefs.rocksmith.reference_folders,['References','My charts'])
    assert.equal(prefs.rocksmith.scan_depth,12)
    assert.equal(prefs.separation.shifts,2)
    assert.equal(prefs.imports.pdf_pages,33)
    assert.equal(prefs.startup.open_browser,false)
    await page.click('#preferencesBtn')
    await category('rocksmith')
    await page.click('#prefsReset')
    await savePrefs()
    await page.waitForSelector('#rsPanel')
    await page.click('#aboutBtn')
    assert.match(await page.innerText('#buildVersion'),/Version \d+\.\d+\.\d+/)
    const api='https://api.github.com/repos/viperx77/LowKey/releases/latest'
    for(const [code,tag,message] of [[200,'v99.0.0',/available/],[200,'v0.0.1',/up to date/],[404,'',/No public/],[503,'',/Could not/]]){
      await page.route(api,r=>r.fulfill({status:code,json:{tag_name:tag}}),{times:1})
      await page.click('#checkUpdate')
      await page.waitForSelector('#checkUpdate:enabled')
      assert.match(await page.innerText('#upgradeStatus'),message)
      assert.equal(await page.isVisible('#releaseLink'),code===503||tag==='v99.0.0')
    }
    await page.click('#closeAbout')
    await page.locator('#choose').waitFor()
    assert.equal(await page.locator('#engine').inputValue(),'cpu')
    await page.waitForFunction(()=>!document.querySelector('#autoArt').checked)
    assert.equal(await page.locator('#autoArt').isChecked(),false)
    if(full) {
      await page.locator('#file').setInputFiles(path.join(folder,'assets','A Minor Scale.mp3'))
      await page.locator('#score svg, #error:not(:empty)').first().waitFor({timeout:360000})
      assert.equal(await page.locator('#error').innerText(),'')
      assert.match(await page.locator('#summary').innerText(),/32 detected notes/)
      const verifyBeats=async()=>{
        const grid=await page.evaluate(()=>({
          accents:beatPlan.clicks.filter(c=>c.accent).map(c=>c.at),
          numbers:beatPlan.clicks.map(c=>c.num), bars:beatPlan.bars.length,
          bassTick:Math.round(beatPlan.tickAt(notes[0][0]))
        }))
        assert.deepEqual(grid.numbers,Array.from({length:36},(_,i)=>i%4+1))
        assert.equal(grid.bars,9)
        assert.equal(grid.bassTick,16)
        grid.accents.forEach((t,i)=>assert(Math.abs(t-2.5*i)<.045))
      }
      await verifyBeats()
      await page.click('#play')
      await page.waitForFunction(()=>Number(document.querySelector('#seek').value)>.05)
      await page.keyboard.press('w')
      await page.waitForFunction(()=>Number(document.querySelector('#seek').value)===0)
      await page.click('#back')
      await page.locator('.open').first().click()
      await page.locator('#score svg').first().waitFor()
      await verifyBeats()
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
