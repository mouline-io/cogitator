// Run with Playwright Core and Chromium. See README.md.
const {chromium}=require('playwright-core')
const assert=require('node:assert/strict')
const {pathToFileURL}=require('node:url')
const path=require('node:path')
async function check(){
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM})
 try{
  for(const [width,height] of [[1360,900],[390,844]]){
   const p=await browser.newPage({viewport:{width,height}})
   const errors=[]
   p.on('pageerror',e=>errors.push(e))
   p.setDefaultTimeout(3000)
   await p.goto(pathToFileURL(path.resolve('docs/features/sessions/mockup.html')).href)
   const fits=async()=>assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
   await fits()
   if(process.env.SHOTS) await p.screenshot({path:path.join(process.env.SHOTS,'cog-'+width+'.png'),fullPage:true})
   if(width<781) await p.selectOption('#picker','search-index')
   else {
    await p.locator('#roster button').nth(1).focus()
    await p.keyboard.press('Enter')
   }
   assert.equal(await p.innerText('#name'),'search-index')
   await p.click('#attach')
   await p.keyboard.type('run tests')
   await p.keyboard.press('Enter')
   assert.match(await p.innerText('#log'),/Simulated test run passed/)
   await p.keyboard.press('Control+b')
   await p.keyboard.press('d')
   assert.equal(await p.textContent('#state'),'Preview')
   await p.click('#new')
   await p.keyboard.type('parser-fix')
   await p.keyboard.press('Enter')
   assert.match(await p.innerText('#err'),/in use/)
   await p.fill('[name=name]','a'.repeat(32))
   await p.keyboard.press('Enter')
   await p.locator('#log').getByText(/ready in/).waitFor()
   await fits()
   await p.click('#stop')
   await p.keyboard.press('Escape')
   assert.equal(await p.innerText('#count'),'4')
   for(let i=0;i<4;i++){await p.click('#stop');await p.click('#yes')}
   assert(await p.isVisible('#empty'))
   await p.click('#reset')
   await p.click('#memory')
   assert(await p.isVisible('#report'))
   await fits()
   assert.deepEqual(errors,[])
   console.log(width,'passed')
   await p.close()
  }
 }finally{await browser.close()}
}
check().catch(e=>{console.error(e);process.exitCode=1})
