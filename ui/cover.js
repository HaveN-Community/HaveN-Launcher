// HaveN's own loading screen, over Minecraft until the world is there (src/cover.rs). Only see-through and size change while it runs:
// everything else would cost the game work at the very moment it has the most to do.
const $ = (id) => document.getElementById(id);
$("box").innerHTML = loadBox("", "", "");
let far = 32;
function told(now) {
  if (!now) return;
  $("name").innerHTML = now.name ? (/^haven clash$/i.test(now.name) ? tinted("HaveN clash", "brand") : safe(small(now.name))) : "";
  $("says").textContent = small(now.says ?? "");
  far = Math.max(far, now.far ?? 0);
  go();
}
const go = () => { $("bar").style.transform = `scaleX(${far / 100})`; $("bar").parentElement.setAttribute("aria-valuenow", Math.round(far)); };
/** between two signs of the game it creeps on a little, so that nobody thinks it stands still. (a short step, and then a rest: a bar
 *  that never stops moving has the Mac put the whole screen together anew all the time, and Minecraft needs that time for itself) */
setInterval(() => { if (far < 96) { far += (96 - far) * 0.05; go(); } }, 2500);

async function views() {
  let last = null;
  for (let k = +(localStorage.view ?? 0); ; k++) {
    const img = document.createElement("div");
    img.innerHTML = scene(k);
    // (unpacked before it is shown: otherwise the change stutters)
    if (await Promise.all([...img.querySelectorAll("img")].map((i) => i.decode())).then(() => true, () => false)) {
      // (the first one stands there at once: nothing fades while the game starts)
      const now = img.firstElementChild;
      if (!last) Object.assign(now.style, { transition: "none", opacity: 1 });
      $("views").append(now);
      requestAnimationFrame(() => requestAnimationFrame(() => now.classList.add("on")));
      const old = last;
      last = now;
      setTimeout(() => old?.remove(), 1500);
    }
    await wait(12000);
  }
}
async function tips() {
  const all = (await (await fetch("content/tips.json")).json()).tips;
  for (let k = Math.floor(Math.random() * all.length); ; k++) { $("tip").innerHTML = words(all[k % all.length]); await wait(5000); }
}
hear("cover", told);
hear("lift", () => { far = 100; go(); document.body.classList.add("gone"); });
$("off").addEventListener("click", () => ask("cover_off"));
ask("cover_now").then(told);
views();
tips();
