import init, { ClackedEngine } from './pkg/clacked.js';

const CHARS = [
  { id: 0, name: 'RIVET', tag: 'Wind-Up Tin Bot', color: '#3394f5', stats: 'SPD ★★★  WT ★★★  JMP ★★★' },
  { id: 1, name: 'BIFF', tag: 'Hyper Plush Bunny', color: '#f24d9e', stats: 'SPD ★★★★ WT ★★   JMP ★★★★' },
  { id: 2, name: 'GLOOP', tag: 'Bio-Sludge Tank', color: '#59e047', stats: 'SPD ★★   WT ★★★★ JMP ★★' },
  { id: 3, name: 'TOOTS', tag: 'Prime-Time Menace', color: '#ff851f', stats: 'SPD ★★★  WT ★★★  JMP ★★★★' },
];

const MODE_NAMES = ['STAR GRAB', 'CLACK FEST', 'HOT POTATO'];

const state = {
  p1Char: 0,
  mode: 0,
  arena: 0,
  timeLimit: 90,
  starTarget: 25,
  difficulty: 1,
  inMenu: true,
  paused: false,
  muted: false,
  victoryShown: false,
};

let engine = null;

function buildCharacterUI() {
  const grid = document.getElementById('char-grid');
  grid.innerHTML = '';

  CHARS.forEach((ch) => {
    const card = document.createElement('button');
    card.className = 'char-card' + (state.p1Char === ch.id ? ' active' : '');
    card.innerHTML = `
      <div class="char-head">
        <span class="swatch" style="background:${ch.color}"></span>
        <strong>${ch.name}</strong>
      </div>
      <div class="char-tag">${ch.tag}</div>
      <div class="stat-mini">${ch.stats}</div>
    `;
    card.onclick = () => {
      state.p1Char = ch.id;
      buildCharacterUI();
    };
    grid.appendChild(card);
  });
}

function buildLineup() {
  // Slot 0 is the human; the remaining three characters are bots.
  const lineup = [state.p1Char];
  for (let i = 0; i < 4 && lineup.length < 4; i++) {
    if (!lineup.includes(i)) lineup.push(i);
  }
  return lineup;
}

function startMatch() {
  if (!engine) return;
  const lineup = buildLineup();
  engine.start_match(
    state.mode,
    state.arena,
    state.timeLimit,
    state.starTarget,
    state.difficulty,
    lineup[0],
    lineup[1],
    lineup[2],
    lineup[3]
  );
  state.inMenu = false;
  state.paused = false;
  state.victoryShown = false;

  document.getElementById('menu-overlay').classList.add('hidden');
  document.getElementById('pause-overlay').classList.add('hidden');
  document.getElementById('victory-overlay').classList.add('hidden');
  document.getElementById('hud').classList.remove('hidden');

  const strip = document.getElementById('controls-strip');
  strip.textContent =
    'Move: WASD / Arrows   •   Jump: Space   •   Attack: F / J   •   Dash Tackle: G / Shift   •   Pause: Esc';
}

function returnToMenu() {
  state.inMenu = true;
  state.paused = false;
  state.victoryShown = false;
  if (engine) {
    engine.set_paused(false);
    engine.start_attract(state.arena);
  }
  document.getElementById('hud').classList.add('hidden');
  document.getElementById('pause-overlay').classList.add('hidden');
  document.getElementById('victory-overlay').classList.add('hidden');
  document.getElementById('menu-overlay').classList.remove('hidden');
}

function togglePause() {
  if (state.inMenu || state.victoryShown || !engine) return;
  state.paused = !state.paused;
  engine.set_paused(state.paused);
  document.getElementById('pause-overlay').classList.toggle('hidden', !state.paused);
}

function updateHud(snap) {
  if (state.inMenu) return;

  document.getElementById('hud-mode-pill').textContent = MODE_NAMES[snap.mode] || 'CLACKED';
  const clockEl = document.getElementById('hud-clock');
  clockEl.textContent = snap.suddenDeath ? 'SUDDEN DEATH!' : `${snap.time.toFixed(1)}s`;

  const bombBar = document.getElementById('hud-bomb-bar');
  if (snap.mode === 2) {
    bombBar.classList.remove('hidden');
    document.getElementById('hud-bomb-time').textContent = snap.bombTimer.toFixed(1);
  } else {
    bombBar.classList.add('hidden');
  }

  const bannerEl = document.getElementById('hud-banner');
  if (snap.bannerActive && snap.banner) {
    bannerEl.textContent = snap.banner;
    bannerEl.classList.remove('hidden');
  } else {
    bannerEl.classList.add('hidden');
  }

  const board = document.getElementById('scoreboard');
  board.innerHTML = '';
  for (const p of snap.players) {
    const ch = CHARS[p.charId] || CHARS[0];
    const tag = p.human === 0 ? 'YOU' : 'BOT';
    const scoreText =
      snap.mode === 0
        ? `★ ${p.stars} / ${snap.starTarget}`
        : snap.mode === 1
        ? `KO ${p.kos} • PTS ${p.score}`
        : `SURVIVED ${p.kos}`;
    const wpn = p.ammo > 0 ? `${p.weapon} (${p.ammo})` : p.weapon;
    const pwr = p.powerup ? ` • ${p.powerup}` : '';

    const pod = document.createElement('div');
    pod.className = 'pod' + (p.alive ? '' : ' dead') + (p.hasBomb ? ' has-bomb' : '');
    pod.style.borderColor = p.hasBomb ? '#ef4444' : ch.color;
    pod.innerHTML = `
      <div class="pod-top">
        <span style="color:${ch.color}">${ch.name}</span>
        <span class="pod-tag">${tag}</span>
      </div>
      <div class="pod-score">${scoreText}</div>
      <div class="hp-track"><div class="hp-fill" style="width:${Math.max(0, p.hp)}%"></div></div>
      <div class="pod-weapon">${wpn}${pwr}</div>
    `;
    board.appendChild(pod);
  }

  if (snap.phase === 'finished' && !state.victoryShown) {
    state.victoryShown = true;
    const winPlayer = snap.players[snap.winner] || snap.players[0];
    document.getElementById('victory-title').textContent = `${winPlayer.name} WINS THE SHOW!`;
    const ranked = [...snap.players].sort((a, b) => b.score - a.score);
    const list = document.getElementById('podium-list');
    list.innerHTML = '';
    ranked.forEach((p, idx) => {
      const ch = CHARS[p.charId] || CHARS[0];
      const tag = p.human === 0 ? 'YOU' : 'BOT';
      const row = document.createElement('div');
      row.className = 'podium-row' + (idx === 0 ? ' first' : '');
      row.innerHTML = `
        <span>#${idx + 1} <span style="color:${ch.color}">${p.name}</span> (${tag})</span>
        <span>${snap.mode === 0 ? `★ ${p.stars} Stars` : `${p.score} pts`} • ${p.kos} KOs</span>
      `;
      list.appendChild(row);
    });
    document.getElementById('victory-overlay').classList.remove('hidden');
  }
}

function wireUI() {
  buildCharacterUI();

  document.querySelectorAll('#mode-list .choice-card').forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll('#mode-list .choice-card').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
      state.mode = Number(btn.dataset.mode);
    };
  });

  document.querySelectorAll('#arena-row .seg-btn').forEach((btn) => {
    btn.onclick = () => {
      document.querySelectorAll('#arena-row .seg-btn').forEach((b) => b.classList.remove('active'));
      btn.classList.add('active');
      state.arena = Number(btn.dataset.arena);
      if (state.inMenu && engine) {
        engine.start_attract(state.arena);
      }
    };
  });

  const wireSettings = (rowId, stateKey, dataKey) => {
    document.querySelectorAll(`#${rowId} .seg-btn`).forEach((btn) => {
      btn.onclick = () => {
        document.querySelectorAll(`#${rowId} .seg-btn`).forEach((b) => b.classList.remove('active'));
        btn.classList.add('active');
        state[stateKey] = Number(btn.dataset[dataKey]);
      };
    });
  };
  wireSettings('time-row', 'timeLimit', 'time');
  wireSettings('star-row', 'starTarget', 'star');
  wireSettings('difficulty-row', 'difficulty', 'difficulty');

  document.getElementById('btn-play').onclick = startMatch;
  document.getElementById('btn-resume').onclick = togglePause;
  document.getElementById('btn-restart').onclick = startMatch;
  document.getElementById('btn-quit').onclick = returnToMenu;
  document.getElementById('btn-rematch').onclick = startMatch;
  document.getElementById('btn-menu').onclick = returnToMenu;
  document.getElementById('btn-pause').onclick = togglePause;
  document.getElementById('btn-mute').onclick = () => {
    state.muted = !state.muted;
    if (engine) engine.set_muted(state.muted);
    document.getElementById('btn-mute').textContent = state.muted ? 'SFX OFF' : 'SFX ON';
  };

  window.addEventListener('keydown', (e) => {
    if (['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight', 'Space'].includes(e.code)) {
      if (!state.inMenu) e.preventDefault();
    }
    if (e.code === 'Escape' && !state.inMenu) {
      togglePause();
      return;
    }
    if (engine) {
      engine.unlock_audio();
      engine.set_key(e.code, true);
    }
  });

  window.addEventListener('keyup', (e) => {
    if (engine) engine.set_key(e.code, false);
  });

  window.addEventListener('blur', () => {
    if (engine) engine.clear_keys();
  });
}

async function main() {
  wireUI();
  await init();

  const canvas = document.getElementById('game-canvas');
  engine = new ClackedEngine('game-canvas');

  let last = performance.now();
  function frame(now) {
    const dt = Math.min(0.05, Math.max(0.001, (now - last) / 1000));
    last = now;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = Math.max(1, Math.floor(window.innerWidth * dpr));
    const h = Math.max(1, Math.floor(window.innerHeight * dpr));
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w;
      canvas.height = h;
    }

    const hudJson = engine.step_and_render(dt, w, h);
    if (!state.inMenu) {
      updateHud(JSON.parse(hudJson));
    }
    requestAnimationFrame(frame);
  }
  requestAnimationFrame(frame);
}

main().catch((err) => {
  console.error('Failed to launch CLACKED:', err);
});
