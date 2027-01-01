// Plays src-tauri/menus/haven.js with a pretended game: node docs/make/menus.cjs src-tauri/menus/haven.js
const fs=require('fs'),vm=require('vm');
const src=fs.readFileSync(process.argv[2],'utf8');
function game(opts={}){
  const on={},log=[],timers=[];let now=0,tid=0;
  const root={className:''};
  const w={document:{documentElement:root}};
  const send=(p,...under)=>{(on['core:router:changed']||[]).forEach(f=>f({history:{list:[{pathname:'/start'},...under.map(u=>({pathname:u})),{pathname:p}]}}));};
  w.window=w;
  w.setTimeout=(f,t)=>{timers.push({id:++tid,at:now+t,f});return tid;};
  w.clearTimeout=id=>{const i=timers.findIndex(t=>t.id===id);if(i>=0)timers.splice(i,1);};
  w.__commands__={vanilla_menus_invoke_action_settings:{invokeAction:{callable:a=>{log.push('open '+a);if(opts.stuck)return;setTimeout0(()=>send(opts.name||'/settings'),opts.slow||50);if(opts.two)setTimeout0(()=>send('/settings/global_resources'),90);}}}};
  const setTimeout0=(f,t)=>w.setTimeout(f,t);
  w.engine={on:(n,f)=>{(on[n]=on[n]||[]).push(f);},trigger:(n,...a)=>{
    if(n==='core:router:back'){log.push('back');setTimeout0(()=>send('/start'),30);}
    if(n.startsWith('query:subscribe/')&&!opts.deaf)setTimeout0(()=>(on['query:subscribed/'+a[0]]||[]).forEach(f=>f({settings:[{id:'json-navigation-7'}]})),40);
  }};
  vm.createContext(w);vm.runInContext(src,w);
  const run=ms=>{const end=now+ms;for(;;){timers.sort((a,b)=>a.at-b.at);if(!timers[0]||timers[0].at>end)break;const t=timers.shift();now=t.at;t.f();}now=end;};
  return {send,run,log,hidden:()=>root.className==='haven-wait'};
}
let bad=0;const ok=(n,c)=>{console.log((c?'ok    ':'WRONG ')+n);if(!c)bad++;};
const opened=g=>g.log.filter(l=>l.startsWith('open')).length;
let g=game();g.send('/start');g.send('/oreui-settings');ok('covered while it asks',g.hidden());g.run(60);ok('opens ours',g.log[0]==='open json-navigation-7');ok('still covered while it changes',g.hidden());g.run(3000);ok('open again behind ours',!g.hidden());
g.send('/oreui-settings');ok('covered on the way back',g.hidden()&&g.log[1]==='back');g.run(100);ok('back on the page before, visible',!g.hidden());
g.send('/oreui-settings');g.run(200);ok('a second time opens again',opened(g)===2);
g=game();g.send('/start');g.send('/oreui-settings');g.run(200);g.send('/oreui-settings');ok('a very quick back',g.log[1]==='back');g.run(2000);ok('... is visible',!g.hidden());
for(const wait of [200,5000]){g=game();g.send('/start');g.send('/oreui-settings');g.run(wait);g.send('/disconnected');g.run(3000);ok('thrown out after '+wait+' ms: page visible',!g.hidden());g.send('/play/worlds');g.run(10);ok('... and the next one',!g.hidden());g.send('/oreui-settings');g.run(200);ok('... and Settings open ours',opened(g)===2&&!g.log.includes('back'));}
g=game({deaf:true});g.send('/start');g.send('/oreui-settings');g.run(2600);ok('the game does not answer: its own page',!g.hidden()&&!g.log.length);
g=game({stuck:true});g.send('/start');g.send('/oreui-settings');g.run(2700);ok('the game does not go: its own page',!g.hidden());g.send('/oreui-settings/gamma');g.send('/oreui-settings/accessibility');g.run(3000);ok('... where one can look around',!g.hidden()&&opened(g)===1);g.send('/start');g.run(10);g.send('/oreui-settings');g.run(200);ok('... and tries again next time',opened(g)===2);
g=game({slow:6000});g.send('/start');g.send('/oreui-settings');g.run(3000);ok('a slow Mac: first its own page',!g.hidden());g.run(4000);ok('... then ours',opened(g)===1);g.send('/oreui-settings');ok('... and Back leads past the page',g.log[1]==='back');g.run(2000);ok('... visible',!g.hidden());
g=game({slow:1000});g.send('/start');g.send('/oreui-settings');g.run(100);g.send('/start');ok('Escape before ours came: visible',!g.hidden());g.run(2000);g.send('/start');ok('... also when ours came all the same',!g.hidden());g.send('/oreui-settings');g.run(200);ok('... and the next time works',opened(g)===2);
g=game();g.send('/start');g.send('/oreui-settings/storage');g.run(3000);g.send('/oreui-settings/accessibility');g.run(3000);ok('another settings address is left alone',!g.hidden()&&!g.log.length);
g.send('/settings');g.send('/oreui-settings');g.run(3000);ok('opened by hand: Back shows the page it came from',!g.hidden()&&!g.log.length);
g=game({two:true});g.send('/start');g.send('/oreui-settings');g.run(3000);g.send('/oreui-settings');ok('two addresses on the way: Back leads past the page',g.log[1]==='back');
g=game({name:'/something-new'});g.send('/start');g.send('/oreui-settings');g.run(3000);ok('a name we do not know: open again',!g.hidden());g.send('/oreui-settings');ok('... Back leads past the page',g.log[1]==='back');
g=game();g.send('/oreui-settings');g.run(200);ok('the first page of a document',opened(g)===1);
g=game();g.send('/start');g.send('/oreui-settings');g.run(3000);g.send('/pack-settings','/oreui-settings','/settings');ok('a page over ours: visible',!g.hidden());g.send('/settings','/oreui-settings');g.send('/oreui-settings');ok('... and Back twice leads past the page',g.log[1]==='back');
process.exit(bad?1:0);
