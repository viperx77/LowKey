const assert=require('node:assert/strict')
const code=require('node:fs').readFileSync('src/meter.js','utf8')
const el={meter:{value:'auto'},bpm:{value:'120'},offset:{value:0},meterInfo:{}}
const plan=new Function('$','duration','chartBeats','companion',code+';return planBeats()')
const beats=Array.from({length:11},(_,k)=>k*.5)
let p=plan(k=>el[k],5,beats,{downbeats:[0,4,6,10]})
assert.deepEqual(p.bars.map(x=>x.sig),['4/4','2/4','4/4'])
assert.deepEqual(p.clicks.filter(c=>c.accent).map(c=>c.at),[0,2,3])
for(const [sig,count] of [['4/4',4],['3/4',3],['5/4',5],['7/8',7],['6/8',2],['9/8',3],['12/8',4]]){
 el.meter.value=sig
 p=plan(k=>el[k],10,null,null)
 assert.equal(p.clicks.findIndex((c,i)=>i>0&&c.accent),count)
 assert.equal(p.bars[1].base,+sig.split('/')[0]*16/+sig.split('/')[1])
 for(const t of [.003,.3,3,5.9])assert(Math.abs(p.tickTime(p.tickAt(t))-t)<1e-6)
}
const countIn=new Function(code+';return countInTiming')()
el.meter.value='auto'
p=plan(k=>el[k],5,beats,{downbeats:[0,4,6,10]})
assert.deepEqual(countIn(p,0,1),{count:4,interval:.5})
assert.deepEqual(countIn(p,2,.5),{count:2,interval:1})
assert.deepEqual(countIn(p,3,1),{count:4,interval:.5})
for(const [meter,n] of [['3/4',3],['6/8',2],['12/8',4],['5/4',5]]){
 el.meter.value=meter
 p=plan(k=>el[k],10,null,null)
 assert.deepEqual(countIn(p,1,1),{count:n,interval:.5})
}
el.meter.value='4/4'
el.offset.value=.03
p=plan(k=>el[k],10,null,null)
assert.equal(p.times[0],.03)
el.offset.value=.5
p=plan(k=>el[k],10,null,null)
assert.equal(p.times[0],-1.5)
console.log('Meter, count-in and timing tests passed')
