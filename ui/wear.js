// The dressing room (wardrobe.rs): the player's skins and capes, on a figure that can be turned. The figure is drawn with a few lines of WebGL:
// boxes with the measures of Minecraft's own player. It is only drawn when something on it moves.

/** where a box begins on the picture, how big it is, and where its middle stands (feet at 0, the face looks at us) */
const LIMBS = (slim) => { const a = slim ? 3 : 4, x = slim ? 5.5 : 6; return [
  [[0, 0], [32, 0], 0.5, [8, 8, 8], [0, 28, 0]], [[16, 16], [16, 32], 0.25, [8, 12, 4], [0, 18, 0]],
  [[40, 16], [40, 32], 0.25, [a, 12, 4], [-x, 18, 0], 0.12], [[32, 48], [48, 48], 0.25, [a, 12, 4], [x, 18, 0], -0.12],
  [[0, 16], [0, 32], 0.25, [4, 12, 4], [-2, 6, 0], -0.09], [[16, 48], [0, 48], 0.25, [4, 12, 4], [2, 6, 0], 0.09]]; };
/** six sides with their part of the picture. swing: how far it is turned around its upper end */
function box([u, v], [w, h, d], [x, y, z], more, swing, sheet, out, ends = true) {
  const [X, Y, Z] = [w / 2 + more, h / 2 + more, d / 2 + more], up = h / 2, [c, s] = [Math.cos(swing), Math.sin(swing)];
  const sides = [[[u + d, v + d, w, h], [[-X, Y, Z], [X, Y, Z], [X, -Y, Z], [-X, -Y, Z]], 0.94], [[u + 2 * d + w, v + d, w, h], [[X, Y, -Z], [-X, Y, -Z], [-X, -Y, -Z], [X, -Y, -Z]], 0.94],
    [[u, v + d, d, h], [[-X, Y, -Z], [-X, Y, Z], [-X, -Y, Z], [-X, -Y, -Z]], 0.76], [[u + d + w, v + d, d, h], [[X, Y, Z], [X, Y, -Z], [X, -Y, -Z], [X, -Y, Z]], 0.76],
    [[u + d, v, w, d], [[-X, Y, -Z], [X, Y, -Z], [X, Y, Z], [-X, Y, Z]], 1], [[u + d + w, v, w, d], [[-X, -Y, -Z], [X, -Y, -Z], [X, -Y, Z], [-X, -Y, Z]], 0.6]];
  // (a cape is only cloth: without its two ends, which would float below one with fringes)
  for (const [[a, b, wide, high], at, light] of ends ? sides : sides.slice(0, 4)) {
    const spots = at.map(([px, py, pz], k) => { const q = py - up; return [x + px, y + up + q * c - pz * s, z + q * s + pz * c, (a + (k === 1 || k === 2 ? wide : 0)) / sheet[0], (b + (k > 1 ? high : 0)) / sheet[1], light]; });
    for (const k of [0, 1, 2, 0, 2, 3]) out.push(...spots[k]);
  }
}
/** the figure on a canvas: wear() changes what it has on, turn() how it stands */
function figure(canvas) {
  const gl = canvas.getContext("webgl", { antialias: true, alpha: true, premultipliedAlpha: true });
  if (!gl) return null;
  const shader = (kind, text) => { const s = gl.createShader(kind); gl.shaderSource(s, text); gl.compileShader(s); return s; }, program = gl.createProgram();
  gl.attachShader(program, shader(gl.VERTEX_SHADER, "attribute vec3 p;attribute vec3 t;uniform vec4 r;uniform vec2 s;varying vec3 v;void main(){float x=p.x*r.x+p.z*r.y,z=p.z*r.x-p.x*r.y,y=p.y-16.4;float Y=y*r.z-z*r.w,Z=z*r.z+y*r.w;float d=78.-Z;gl_Position=vec4(x*s.x,Y*s.y,(d-50.)*.02*d*.5,d);v=t;}"));
  gl.attachShader(program, shader(gl.FRAGMENT_SHADER, "precision mediump float;varying vec3 v;uniform sampler2D m;void main(){vec4 c=texture2D(m,v.xy);if(c.a<.1)discard;gl_FragColor=vec4(c.rgb*v.z,1.);}"));
  gl.linkProgram(program); gl.useProgram(program);
  gl.enable(gl.DEPTH_TEST);
  const at = (name) => gl.getUniformLocation(program, name), [r, s] = [at("r"), at("s")], parts = { skin: null, cape: null };
  const put_ = (name, picture, spots) => {
    const old = parts[name];
    if (old) { gl.deleteBuffer(old.buffer); gl.deleteTexture(old.texture); }
    if (!picture) return void (parts[name] = null);
    const buffer = gl.createBuffer(), texture = gl.createTexture();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(spots), gl.STATIC_DRAW);
    gl.bindTexture(gl.TEXTURE_2D, texture); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, picture);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.NEAREST], [gl.TEXTURE_MAG_FILTER, gl.NEAREST], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
    parts[name] = { buffer, texture, many: spots.length / 6 };
  };
  const me = { yaw: 0.5, pitch: 0.12, ready: true, draw() {
    const dots = window.devicePixelRatio || 1, w = Math.round(canvas.clientWidth * dots), h = Math.round(canvas.clientHeight * dots);
    if (!w || !h) return;
    if (canvas.width !== w || canvas.height !== h) Object.assign(canvas, { width: w, height: h });
    gl.viewport(0, 0, w, h); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    // (the whole figure fits, in a high frame and in a wide one)
    const zoom = Math.min(4.1, (5.6 * w) / h);
    gl.uniform4f(r, Math.cos(me.yaw), Math.sin(me.yaw), Math.cos(me.pitch), Math.sin(me.pitch)); gl.uniform2f(s, (zoom * h) / w, zoom);
    for (const p of [parts.skin, parts.cape]) if (p) {
      gl.bindBuffer(gl.ARRAY_BUFFER, p.buffer); gl.bindTexture(gl.TEXTURE_2D, p.texture);
      ["p", "t"].forEach((name, k) => { const a = gl.getAttribLocation(program, name); gl.enableVertexAttribArray(a); gl.vertexAttribPointer(a, 3, gl.FLOAT, false, 24, 12 * k); });
      gl.drawArrays(gl.TRIANGLES, 0, p.many);
    }
  }, wear(skin, slim, cape) {
    const spots = [], back = [];
    // (first all that is skin, then what lies over it)
    for (const layer of [0, 1]) for (const [base, over, more, size, mid, swing = 0] of LIMBS(slim)) box(layer ? over : base, size, mid, layer ? more : 0, swing, [64, 64], spots);
    put_("skin", skin, spots);
    // (a cape hangs from the shoulders with its picture to the back: made like any box, then turned round)
    box([0, 0], [10, 16, 1], [0, 16, 2.9], 0, -0.13, [64, 32], back, false);
    for (let k = 0; k < back.length; k += 6) { back[k] *= -1; back[k + 2] *= -1; }
    put_("cape", cape, back);
    me.draw();
  } };
  // (when a Mac's graphics chip lets go of it, the page is drawn anew)
  canvas.addEventListener("webglcontextlost", (e) => { e.preventDefault(); doll = dollOn = drawn = null; if (state.page === "wardrobe") show("wardrobe", true); });
  return me;
}

/** a picture, ready to draw with. Each is only read once */
const drawn_ = new Map();
const pictureOf = (src) => { if (!drawn_.has(src)) drawn_.set(src, new Promise((yes, no) => { const i = new Image(); i.onload = () => yes(i); i.onerror = () => no("I couldn't read this picture."); i.src = src; })); return drawn_.get(src); };
const canvasOf = (w, h) => { const c = Object.assign(document.createElement("canvas"), { width: w, height: h }), x = c.getContext("2d", { willReadFrequently: true }); x.imageSmoothingEnabled = false; return [c, x]; };
/** a skin as Minecraft has it now. The old ones (64 x 32) had one arm and one leg: the other side gets them mirrored */
function modern(i) {
  if (i.height * 2 !== i.width) return i;
  const [c, x] = canvasOf(64, 64), mirror = (sx, sy, w, h, dx, dy) => { x.save(); x.translate(dx + w, dy); x.scale(-1, 1); x.drawImage(i, sx, sy, w, h, 0, 0, w, h); x.restore(); };
  x.drawImage(i, 0, 0);
  for (const [from, to] of [[[0, 16], [16, 48]], [[40, 16], [32, 48]]]) for (const [a, b, w, h, d] of [[4, 0, 4, 4, 4], [8, 0, 4, 4, 8], [8, 4, 4, 12, 0], [4, 4, 4, 12, 4], [0, 4, 4, 12, 8], [12, 4, 4, 12, 12]]) mirror(from[0] + a, from[1] + b, w, h, to[0] + d, to[1] + b);
  return c;
}
/** thin arms: where they have no picture, a skin for them is empty. (the same look as other tools take. It can be wrong, so there is a switch) */
function thin(i) {
  if (i.height * 2 === i.width) return false;
  const k = i.width / 64, [, x] = canvasOf(i.width, i.height);
  x.drawImage(i, 0, 0);
  const all = [[50, 16, 2, 4], [54, 20, 2, 12], [42, 48, 2, 4], [46, 52, 2, 12]].flatMap((r) => { const d = x.getImageData(...r.map((n) => n * k)).data, dots = []; for (let n = 0; n < d.length; n += 4) dots.push([d[n], d[n + 1], d[n + 2], d[n + 3]]); return dots; });
  return all.some((d) => d[3] < 255) || all.every((d) => d[0] + d[1] + d[2] === 0) || all.every((d) => d[0] + d[1] + d[2] === 765);
}
/** head and chest from the front, for a slot */
function bust(i, slim) {
  const [c, x] = canvasOf(64, 64), k = i.width / 64, a = slim ? 3 : 4, put_ = (sx, sy, w, h, dx, dy, more = 0) => x.drawImage(i, sx * k, sy * k, w * k, h * k, (dx - more) * 4, (dy - more) * 4, (w + 2 * more) * 4, (h + 2 * more) * 4);
  for (const [body, arm, other, head, more] of [[[20, 20], [44, 20], [36, 52], [8, 8], 0], [[20, 36], [44, 36], [52, 52], [40, 8], 0.25]]) {
    put_(...body, 8, 8, 4, 8); put_(...arm, a, 8, 4 - a, 8); put_(...other, a, 8, 12, 8); put_(...head, 8, 8, 4, 0, more);
  }
  return c.toDataURL();
}
/** the side of a cape that everybody sees */
const back_ = (i) => { const [c, x] = canvasOf(40, 64); x.drawImage(i, 1, 1, 10, 16, 0, 0, 40, 64); return c.toDataURL(); };
/** any picture becomes a cape: it fills the back, and its own colour goes around the edges */
function toCape(i) {
  const [c, x] = canvasOf(64, 32);
  if (i.width === 2 * i.height && i.width >= 64) { x.drawImage(i, 0, 0, i.width, i.height, 0, 0, 64, 32); return c.toDataURL(); }
  const part = Math.min(i.width / 10, i.height / 16), [w, h] = [part * 10, part * 16], [one, y] = canvasOf(1, 1);
  y.imageSmoothingEnabled = x.imageSmoothingEnabled = true; x.imageSmoothingQuality = "high";
  y.drawImage(i, 0, 0, 1, 1);
  const [r, g, b] = y.getImageData(0, 0, 1, 1).data;
  x.fillStyle = `rgb(${r * 0.7} ${g * 0.7} ${b * 0.7})`; x.fillRect(0, 0, 22, 17); x.clearRect(0, 0, 1, 1); x.clearRect(21, 0, 1, 1);
  // (bit by bit smaller: so a big photo does not become noise)
  let [from, sx, sy, sw, sh] = [i, (i.width - w) / 2, (i.height - h) / 2, w, h];
  while (sw > 40) { const [half, z] = canvasOf(Math.ceil(sw / 2), Math.ceil(sh / 2)); z.imageSmoothingEnabled = true; z.drawImage(from, sx, sy, sw, sh, 0, 0, half.width, half.height); [from, sx, sy, sw, sh] = [half, 0, 0, half.width, half.height]; }
  x.drawImage(from, sx, sy, sw, sh, 1, 1, 10, 16);
  void one;
  return c.toDataURL();
}

/** HaveN's own capes, from one sheet (art/capes.png): the ones of the rarities and of the armors, as in the realm's Wardrobe */
const CAPES = ["common", "uncommon", "rare", "epic", "legendary", "mythic", "exotic", "divine", "celestial", "astral", "cosmic", "ethereal", "cendent", "godlike", "infinite", "leather", "copper", "golden", "chainmail", "iron", "emerald", "diamond", "netherite", "ender", "echo"];
let sheet_;
async function ourCapes() {
  sheet_ ??= pictureOf("art/capes.png").then((i) => CAPES.map((name, n) => { const [c, x] = canvasOf(64, 32); x.drawImage(i, (n % 5) * 64, Math.floor(n / 5) * 32, 64, 32, 0, 0, 64, 32); return { id: `haven${n}`, name, png: c.toDataURL() }; }));
  return sheet_;
}

/** what is in the room, and what the figure tries on: skin and cape by their names, thin arms or not */
let opening = null;
const openRoom = () => (opening ??= lookWardrobe().finally(() => (opening = null)));
async function lookWardrobe(pick) {
  const nothing = (why) => ({ failed: why, skins: [], capes: [], worn: null, kind: "none" });
  const [all, haven] = await Promise.all([ask("wardrobe").then((v) => v ?? nothing("I got no answer. Please try again.")).catch((e) => nothing(String(e))), ourCapes().catch(() => [])]);
  for (const s of all.skins) {
    const i = await pictureOf(s.png).catch(() => null);
    if (!i) { s.gone = true; continue; }
    s.slim ??= thin(i);
    s.bust = bust(modern(i), s.slim);
  }
  for (const c of [...all.capes, ...haven]) c.back ??= await pictureOf(c.png).then(back_).catch(() => null);
  all.skins = all.skins.filter((s) => !s.gone);
  state.wear = { ...all, haven };
  const first = all.skins.find((s) => s.key === (pick ?? state.trying?.key)) ?? all.skins.find((s) => s.key === all.worn) ?? all.skins[0];
  tryOn(first);
}
function tryOn(s, more = {}) {
  state.trying = s ? { key: s.key, slim: s.slim, cape: s.cape ?? null, name: s.id ? s.name : "", ...more } : null;
  if (state.page === "wardrobe") show("wardrobe", true);
}
const onFigure = () => state.wear?.skins.find((s) => s.key === state.trying?.key);
const capeOf = (id) => id && [...state.wear.capes, ...state.wear.haven].find((c) => c.id === id);
/** something of it is not saved yet */
const altered = () => { const s = onFigure(), t = state.trying; return !!s && (s.slim !== t.slim || (s.cape ?? null) !== t.cape || (!!s.id && t.name.trim() !== s.name)); };

let doll = null, dollOn = null, turning = 0;
async function fillDoll() {
  let canvas = $("doll");
  const s = onFigure(), t = state.trying;
  if (!canvas || !s) return;
  // (one canvas for as long as the launcher is open: the page is written anew at each click, and a new one each time would fill the graphics memory)
  if (dollOn && dollOn !== canvas) { dollOn.setAttribute("aria-label", canvas.getAttribute("aria-label")); canvas.replaceWith(dollOn); canvas = dollOn; }
  if (!dollOn) { dollOn = canvas; doll = figure(canvas); }
  if (!doll) return void canvas.replaceWith(Object.assign(new Image(), { src: s.bust, className: "flat", alt: "" }));
  const [skin, cape] = await Promise.all([pictureOf(s.png), t.cape ? pictureOf(capeOf(t.cape)?.png).catch(() => null) : null]);
  if (dollOn === canvas) doll.wear(modern(skin), t.slim, cape);
}
/** turns the figure to there, softly */
function turnTo(yaw) {
  cancelAnimationFrame(turning);
  if (!doll) return;
  const from = doll.yaw, way = Math.atan2(Math.sin(yaw - from), Math.cos(yaw - from)), began = performance.now();
  if (still()) { doll.yaw = yaw; return doll.draw(); }
  const step_ = (now) => { const k = Math.min(1, (now - began) / 420); doll.yaw = from + way * (1 - (1 - k) ** 3); doll.draw(); if (k < 1) turning = requestAnimationFrame(step_); };
  turning = requestAnimationFrame(step_);
}

const FROM = { yours: "your skins", imported: "imported in minecraft", minecraft: "minecraft's own" };
function wardrobe_() {
  const w = state.wear, t = state.trying;
  if (!w) { openRoom(); return panel(looking("Opening the dressing room..."), "list"); }
  if (w.failed || !w.ready) return panel(empty("twill", "First comes Minecraft", w.failed ?? "Start Minecraft once. Then you find your skins here.", btn("blue", "Go to the play page", 'data-to="home"')), "list");
  const s = onFigure(), skin = (x) => `<button class="slot ${x.key === w.worn ? "green" : ""}" data-skin="${safe(x.key)}" aria-pressed="${x.key === t?.key}" title="${safe(x.name.toLowerCase())}" aria-label="${safe(x.name.toLowerCase())}"><img src="${x.bust}" alt=""></button>`;
  const cape = (x) => `<button class="slot tall" data-cape="${x.id}" aria-pressed="${x.id === t?.cape}" title="${safe(x.name.toLowerCase())}" aria-label="${safe(x.name.toLowerCase())} cape"><img src="${x.back}" alt=""></button>`;
  const from = [...new Set(["yours", ...w.skins.map((x) => x.from)])], add = (what, word) => `<button class="slot add" data-wear="${what}" title="${word}" aria-label="${word}">${sign("plus")}</button>`;
  const part = (name, inner) => `<h2 class="row top">${safe(name.toLowerCase())}</h2><div class="picks slots">${inner}</div>`;
  const list = from.map((f) => part(FROM[f] ?? f, w.skins.filter((x) => x.from === f).map(skin).join("") + (f === "yours" ? add("skin", "add a skin") : ""))).join("");
  const capes = part("capes", `<button class="slot tall shut" data-cape="" aria-pressed="${!t?.cape}" title="no cape" aria-label="no cape">${sign("no")}</button>${[...w.capes, ...w.haven].map(cape).join("")}${add("cape", "make a cape from a picture")}`);
  const note = w.kind === "creator" ? `<p class="row soft note">right now you wear a look from the character creator. it stays safe inside of minecraft.</p>` : w.kind === "bought" ? `<p class="row soft note">right now you wear a bought skin. only minecraft can show it.</p>` : "";
  const worn = t && t.key === w.worn && !altered();
  return `<div class="dress"><div class="panel"><div class="fill stand"><canvas id="doll" tabindex="0" role="img" aria-label="${safe(s?.name.toLowerCase() ?? "")}. turn it with the arrow keys"></canvas>
      ${s?.id ? `<input class="field" id="skin-name" maxlength="24" value="${safe(t.name)}" placeholder="its name" spellcheck="false" autocomplete="off" aria-label="its name">` : `<b class="called">${safe(s?.name.toLowerCase() ?? "")}</b>`}
      <button class="arms" data-wear="arms"><span class="soft">arms</span> <span class="value">${t?.slim ? "thin" : "wide"}</span></button></div></div>
    ${panel(note + list + capes, "", { attrs: 'id="closet"' })}</div>
    <div class="foot">${btn("green", worn ? "You wear it" : "Wear it", `data-wear="on" ${worn || !s ? "disabled" : ""}`)}${altered() ? btn("blue", s.id ? "Save" : "Save as mine", 'data-wear="save"') : ""}${s?.id ? btn("darkblue", "Remove", 'data-wear="drop"') : ""}${capeOf(t?.cape) && !t.cape.startsWith("haven") ? btn("darkblue", "Remove cape", 'data-wear="dropcape"') : ""}${w.before ? btn("darkblue", "My old look", 'data-wear="back"') : ""}</div>
    <p class="under">${t?.cape ? "your cape is seen here. minecraft shows others only its own capes." : "others see your own skin only if they allow skins from everybody."}</p>`;
}
/** keeps what the figure has on as one of the player's own. Gives back its key */
async function keepLook() {
  const s = onFigure(), t = state.trying, cape = capeOf(t.cape), [c, x] = canvasOf(0, 0);
  let png = null;
  if (!s.id) { const i = modern(await pictureOf(s.png)); Object.assign(c, { width: i.width, height: i.height }); x.drawImage(i, 0, 0); png = c.toDataURL(); }
  const id = await ask("wardrobe_skin", { wish: { id: s.id ?? null, name: s.id ? t.name : s.name, slim: t.slim, png, cape: cape ? t.cape : null, cape_png: cape?.png ?? null } });
  await lookWardrobe();
  const mine = state.wear.skins.find((y) => y.id === id);
  tryOn(mine);
  return mine.key;
}
/** a picture from the Mac: a skin by its size, and anything else can be a cape. `want`: what the player asked for, none when it was dropped */
async function bringPicture(file, want) {
  const got = await ask("wardrobe_read", { file, cape: want === "cape" });
  if (!got) return;
  const i = await pictureOf(got.png), as = want !== "cape" && ((i.width === i.height && [64, 128].includes(i.width)) || (i.width === 64 && i.height === 32 && !flatCape(i)));
  if (!as && (want === "skin" || (!want && state.page !== "wardrobe"))) return tell("This is no skin. A skin is a small picture: 64 by 64 dots.");
  if (as) {
    const m = modern(i), [c, x] = canvasOf(m.width, m.height);
    x.drawImage(m, 0, 0);
    const id = await ask("wardrobe_skin", { wish: { id: null, name: got.name, slim: thin(i), png: c.toDataURL(), cape: null, cape_png: null } });
    if (state.page !== "wardrobe") show("wardrobe");
    await lookWardrobe();
    tryOn(state.wear.skins.find((s) => s.id === id));
    turnTo(0.5);
    return tell("Your skin is here. Press wear it.");
  }
  const id = await ask("wardrobe_cape", { name: got.name, png: toCape(i) });
  if (state.page !== "wardrobe") show("wardrobe");
  await lookWardrobe();
  state.trying.cape = id;
  show("wardrobe", true);
  turnTo(Math.PI + 0.5);
  tell("Your cape is made.");
}
/** 64 x 32 can be an old skin or a cape. A cape has nothing beyond its own corner */
function flatCape(i) { const [, x] = canvasOf(64, 32); x.drawImage(i, 0, 0); return x.getImageData(24, 17, 40, 15).data.every((v, k) => k % 4 !== 3 || v === 0); }
async function onWear(b) {
  const what = b.dataset.wear, oops = (e) => void tell(String(e));
  try {
    if (what === "arms") { state.trying.slim = !state.trying.slim; return show("wardrobe", true); }
    if (what === "skin" || what === "cape") return await bringPicture(null, what);
    if (what === "save") { await keepLook(); return tell("Saved. It is one of your skins now."); }
    if (what === "drop" || what === "dropcape") {
      if (!b.dataset.sure) { b.dataset.sure = 1; b.classList.add("red"); return void (b.textContent = "sure?"); }
      await ask("wardrobe_throw", { id: what === "drop" ? onFigure().id : state.trying.cape });
      if (what === "drop") state.trying = null; else state.trying.cape = null;
      await lookWardrobe();
      return tell("It lies in your Trash.");
    }
    if (what === "back") { await ask("wardrobe_wear", { key: null }); state.trying = null; await lookWardrobe(); return tell("You wear your old look again."); }
    const key = altered() ? await keepLook() : state.trying.key;
    await ask("wardrobe_wear", { key });
    await lookWardrobe(key);
    tell("Done. If Minecraft still shows the old one, pick it there once: dressing room, classic skins, HaveN wardrobe.");
  } catch (e) { oops(e); }
}

// (turned with the mouse, or with the arrow keys)
let held = null;
document.addEventListener("pointerdown", (e) => { if (e.target.id === "doll" && doll) { cancelAnimationFrame(turning); held = { x: e.clientX, y: e.clientY, yaw: doll.yaw, pitch: doll.pitch }; e.target.setPointerCapture(e.pointerId); } });
document.addEventListener("pointermove", (e) => { if (!held || !doll) return; doll.yaw = held.yaw + (e.clientX - held.x) / 90; doll.pitch = Math.max(-0.5, Math.min(0.7, held.pitch + (e.clientY - held.y) / 160)); requestAnimationFrame(doll.draw); });
for (const end of ["pointerup", "pointercancel"]) document.addEventListener(end, () => (held = null));
document.addEventListener("keydown", (e) => { if (e.target.id !== "doll" || !doll || !/^Arrow(Left|Right)$/.test(e.key)) return; e.preventDefault(); turnTo(doll.yaw + (e.key === "ArrowLeft" ? -0.6 : 0.6)); });
document.addEventListener("input", (e) => { if (e.target.id !== "skin-name" || !state.trying) return; const was = altered(); state.trying.name = e.target.value; if (was !== altered()) show("wardrobe", true); });
addEventListener("resize", () => doll && state.page === "wardrobe" && doll.draw());
