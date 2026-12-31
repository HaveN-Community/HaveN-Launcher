// HaveN's own loading screen, over Minecraft until the world is there (src/cover.rs). It stands alone in cover.html, and as a second layer
// over the menu in index.html#over: there it only fades in and out. While it runs only see-through and size change: everything else would
// cost the game work at the very moment it has the most to do.
function loading(box) {
  const VIEWS = ["friends", "island", "dock", "market", "farm", "chests", "auction", "evening"];
  box.innerHTML = `<div class="views"></div><div class="bar top"></div><div class="bar low"></div><img class="title" src="art/title.png" alt="HaveN Clash">
    <div class="foot2"><div class="name2"></div><div class="xp" role="progressbar" aria-valuemin="0" aria-valuemax="100"><i></i></div><div class="says2" aria-live="polite"></div><div class="tip2"></div></div><button class="off2" id="cover-off">show minecraft now</button>`;
  const at = (c) => box.querySelector(c), bar = at(".xp i");
  let far = 0, turn = 0, tips = null, view = +(localStorage.view ?? 0), last = null, creep;
  const go = () => { bar.style.transform = `scaleX(${far / 100})`; bar.parentElement.setAttribute("aria-valuenow", Math.round(far)); };
  async function views(mine) {
    for (; mine === turn; view++) {
      const img = new Image();
      img.src = `art/view_${VIEWS[view % VIEWS.length]}.jpg`;
      // (unpacked before it is shown: otherwise the change stutters)
      if (await img.decode().then(() => mine === turn, () => false)) {
        const old = last;
        at(".views").append((last = img));
        // (the first one is simply there: the whole layer fades in)
        if (old) requestAnimationFrame(() => requestAnimationFrame(() => img.classList.add("on"))); else img.className = "on";
        setTimeout(() => old?.remove(), 1500);
      }
      await wait(6500);
    }
  }
  async function hints(mine) {
    tips ??= (await (await fetch("content/tips.json")).json()).tips;
    for (let k = Math.floor(Math.random() * tips.length); mine === turn; k++) { at(".tip2").innerHTML = words(tips[k % tips.length]); await wait(5000); }
  }
  const it = {
    /** from the start again, for the next world */
    start() {
      if (creep) return;
      turn += 1;
      far = 0;
      bar.style.transition = "none"; go(); void bar.offsetWidth; bar.style.transition = "";
      // (between two signs of the game it creeps on a little, so that nobody thinks it stands still)
      creep = setInterval(() => { if (far < 96) { far += (96 - far) * 0.02; go(); } }, 1000);
      views(turn);
      hints(turn);
    },
    stop() { clearInterval(creep); creep = null; turn += 1; },
    told(now) {
      if (!now) return;
      at(".name2").innerHTML = now.name ? (/^haven clash$/i.test(now.name) ? tinted("HaveN clash", "brand") : safe(small(now.name))) : "";
      at(".says2").textContent = small(now.says ?? "");
      far = Math.max(far, now.far ?? 0);
      go();
    },
    full() { far = 100; go(); },
  };
  return it;
}
