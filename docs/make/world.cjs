// Plays src-tauri/menus/world.js ("Jump back in") with a pretended game: node docs/make/world.cjs src-tauri/menus/world.js
const fs=require('fs'),vm=require('vm');
const src=fs.readFileSync(process.argv[2],'utf8');
const NOW={major:1,minor:26,patch:71,revision:1},OLD={major:1,minor:26,patch:60,revision:0};
// opts: world (what the game knows about it; null: nothing), late (ms until it knows), deaf (no commands), page (the page asked for the commands itself), until, go: false (no world wanted)
function game(opts={}){
  const on={},log=[],timers=[];let now=1000,tid=0;
  const root={className:'',style:{opacity:''}},w={document:{documentElement:root}};w.window=w;
  let path='';
  const emit=(n,a)=>(on[n]||[]).forEach(f=>f(a));
  const send=(p,...under)=>{path=p;emit('core:router:changed',{history:{list:[{pathname:'/'},...under.map(u=>({pathname:u})),{pathname:p}]}});};
  w.Date={now:()=>now};
  w.setTimeout=(f,t)=>{timers.push({id:++tid,at:now+t,f});return tid;};
  w.clearTimeout=id=>{const i=timers.findIndex(t=>t.id===id);if(i>=0)timers.splice(i,1);};
  const facet={clearStartLocalWorldResult(){log.push('clear');},startLocalWorld(id){if(this!==facet)throw Error('this');log.push('start '+id);if(opts.falls)throw Error('falls');}};
  const give=()=>emit('facet:updated:vanilla.worldStartup',facet);
  w.engine={on:(n,f)=>{(on[n]=on[n]||[]).push(f);},trigger:(n,...a)=>{
    if(n==='core:router:replace'){log.push('to '+a[0]);if(!opts.stuck)w.setTimeout(()=>send(a[0]),20);}
    if(n==='facet:request'&&!opts.deaf)w.setTimeout(give,30);
    if(n==='query:subscribe/vanilla.menus.localWorldQuery'){
      if(a[1]!=='aB+c=')throw Error('another world');
      w.setTimeout(()=>emit('query:subscribed/'+a[0],opts.late?undefined:opts.world),25);
      if(opts.late)w.setTimeout(()=>emit('query:updated/'+a[0],opts.world),opts.late);
    }
  }};
  if(opts.again)w.haven_again={id:'aB+c=',game:[1,26,71,1]};w.haven_walked=false;
  if(opts.go!==false)w.haven_world={id:'aB+c=',until:opts.until??300000,game:[1,26,71,1]};
  vm.createContext(w);vm.runInContext(src,w);
  const run=ms=>{const end=now+ms;for(;;){timers.sort((a,b)=>a.at-b.at);if(!timers[0]||timers[0].at>end)break;const t=timers.shift();now=t.at;t.f();}now=end;};
  return {w,send,run,give,log,hidden:()=>root.style.opacity==='0',starts:()=>log.filter(l=>l.startsWith('start')).length,at:()=>path};
}
let bad=0;const ok=(n,c)=>{console.log((c?'ok    ':'WRONG ')+n);if(!c)bad++;};
const fine={id:'aB+c=',gameVersion:NOW,allContentOwned:true,isExperimental:true,cloudSyncState:4};
let g=game({world:fine});g.send('/');g.run(5000);ok('on the title it does nothing',!g.log.length&&!g.hidden());
g.send('/play/servers');ok('from the servers to the worlds, without a picture of them',g.hidden()&&g.log[0]==='to /play/all');g.run(25);ok('... the worlds are visible',!g.hidden());g.run(200);ok('opens the world',g.log.join()==='to /play/all,clear,start aB+c=');
g.run(20000);g.give();g.send('/play/servers');g.send('/play/all');g.run(20000);ok('only once',g.starts()===1&&!g.hidden());
g=game({world:fine});g.send('/play/all');g.give();g.run(200);ok('the page had the commands first',g.starts()===1);
g=game({world:fine});g.send('/play');g.run(200);ok('the short address',g.starts()===1);
g=game({world:fine,late:6000});g.send('/play/servers');g.run(3000);ok('a slow list: waits',g.starts()===0&&!g.hidden());g.run(5000);ok('... and opens it then',g.starts()===1);
g=game({world:fine,late:20000});g.send('/play/servers');g.run(30000);ok('too slow: the player chooses',g.starts()===0&&!g.hidden());
g=game({world:null});g.send('/play/servers');g.run(30000);ok('a world that is gone: the player chooses',g.starts()===0&&!g.hidden());
g=game({world:fine,deaf:true});g.send('/play/servers');g.run(30000);ok('no commands: the player chooses',g.starts()===0&&!g.hidden());
g=game({world:fine,stuck:true});g.send('/play/servers');g.run(5000);ok('the page does not change: it is visible again',g.starts()===0&&!g.hidden());
g=game({world:fine,late:3000});g.send('/play/servers');g.run(500);g.send('/');g.run(9000);g.send('/play/all');g.run(9000);ok('the player went back: nothing opens by itself any more',g.starts()===0&&!g.hidden());
g=game({world:fine,late:3000});g.send('/play/servers');g.run(500);g.send('/play/realms');g.run(9000);ok('the player looks at the realms: left alone',g.starts()===0&&g.at()==='/play/realms');
for(const [what,more,opens] of [['an old world with experiments',{gameVersion:OLD},0],['an old world without',{gameVersion:OLD,isExperimental:false},1],['a very old world',{gameVersion:{major:1,minor:16,patch:0,revision:0},isExperimental:false},0],['packs that are not owned',{allContentOwned:false},0],['a newer copy in the cloud',{cloudSyncState:3},0],['only in the cloud',{requiresCloudSync:true},0],['a game that says less',{gameVersion:undefined,isExperimental:undefined,cloudSyncState:undefined},0],['in step with the cloud',{cloudSyncState:0},1]]){g=game({world:{...fine,...more}});g.send('/play/servers');g.run(20000);ok(what+(opens?': opens':': Minecraft asks first'),g.starts()===opens&&!g.hidden());}
g=game({world:fine,falls:true});g.send('/play/servers');g.run(20000);ok('a command that fails: the page is there',g.starts()===1&&!g.hidden());
for(const o of [{go:false},{until:500}]){g=game({world:fine,...o});g.send('/play/servers');g.run(20000);ok(o.go===false?'no world wanted: nothing':'long after the start: nothing',!g.log.length&&!g.hidden());}
// the main menu's button with the world's name: it leads to the servers
g=game({world:fine,go:false,again:true});g.send('/');g.run(50);g.send('/play/servers');g.run(300);ok('the button in the main menu opens the world',g.starts()===1);
g.send('/');g.run(9000);g.send('/play/servers');g.run(300);ok('... and once more after the way back',g.starts()===2);
g=game({world:fine,go:false,again:true});g.send('/');g.send('/play/all');g.run(500);g.send('/play/servers');g.run(9000);ok('from the worlds to the servers: left alone',g.starts()===0&&g.at()==='/play/servers'&&!g.hidden());
g=game({world:fine,go:false,again:true});g.send('/inbox');g.w.haven_walked=true;g.send('/play/servers');g.run(9000);ok('through our side to the servers: left alone',g.starts()===0&&g.at()==='/play/servers');
g=game({world:{...fine,gameVersion:OLD},go:false,again:true});g.send('/');g.send('/play/servers');g.run(20000);ok('the button and an old world: Minecraft asks first',g.starts()===0&&g.at()==='/play/all'&&!g.hidden());
g=game({world:fine,again:true});g.send('/');g.send('/play/servers');g.run(300);g.send('/');g.run(5000);g.send('/play/all');g.run(5000);ok('the start into a world, then the title: opens once',g.starts()===1);
for(const over of ['/friends-drawer','/settings','/inbox','/profile']){g=game({world:fine,go:false,again:true});g.send('/');g.w.haven_walked=true;g.send('/play/servers');g.run(300);g.w.haven_walked=true;g.send(over,'/play/servers');g.run(300);g.send('/play/servers');g.run(9000);ok('back from '+over+' to the servers: no world opens',g.starts()===0&&g.at()==='/play/servers');}
g.send('/');g.run(300);g.send('/play/servers');g.run(300);ok('... and the button in the main menu still opens it',g.starts()===1);
process.exit(bad?1:0);
