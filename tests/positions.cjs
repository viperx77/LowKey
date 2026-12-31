// Run with node tests/positions.cjs from the LowKey folder.
const assert=require('node:assert/strict')
const code=require('node:fs').readFileSync('src/practice.js','utf8')
const {arrange,positions,tuning}=new Function(code+';return {arrange,positions,tuning}')()
const match={matches:new Map()}
const notes=Array.from({length:40},(_,i)=>[i*.2,i*.2+.15,28+i])
for(const mode of ['auto','low','fretted','fifth']){
 const {score,finger}=arrange(notes,match,mode,false,null,null)
 assert.equal(score,notes)
 finger.forEach(([s,f],i)=>assert.equal(tuning[s]+f,notes[i][2]))
}
const repeated=[[0,.2,38],[.2,.4,38]]
assert.deepEqual(positions(repeated,match.matches,'low'),[[1,0],[1,0]])
assert.deepEqual(positions(repeated,match.matches,'fretted'),[[2,5],[2,5]])
const guide=[{start:0,end:.2,positions:[[1,12]],maxFret:12}]
const guided=arrange(repeated,match,'auto',false,null,guide)
assert.deepEqual(guided.score,[[0,.2,50],[.2,.4,38]])
assert.deepEqual(guided.finger[0],[1,12])
assert.equal(repeated[0][2],38)
const chart=[[0,.3,31,3,5]]
assert.deepEqual(arrange(chart,match,'original',true,[0,0,0,-2]).finger,[[3,5]])
assert.deepEqual(arrange(chart,match,'auto',true,[0,0,0,-2]).finger,[[3,5]])
