// The home page's 3D scene: free providers feed one shared pool of tokens,
// and each user draws a fair share from it. Plain canvas 2D with a small
// perspective projection, so there is no library and nothing to download.
(() => {
  "use strict";
  const stage = document.querySelector("[data-stage]");
  const canvas = stage && stage.querySelector("canvas");
  const ctx = canvas && canvas.getContext("2d");
  if (!ctx) return;

  const motion = matchMedia("(prefers-reduced-motion: reduce)");
  const TAU = Math.PI * 2;
  let W = 0, H = 0, dpr = 1, cx = 0, cy = 0, R = 100;
  let accent = [0, 113, 227], ink = [29, 29, 31], dark = false;
  let anchors = [];
  let points = [];
  let tokens = [];
  let rotY = 0.6, rotX = -0.32, tiltX = 0, tiltY = 0, aimX = 0, aimY = 0;
  let running = false, visible = true, raf = 0, last = 0;

  const rgb = (value, fallback) => {
    const v = value.trim();
    const m = v.match(/^#([0-9a-f]{6})$/i);
    if (m) { const n = parseInt(m[1], 16); return [n >> 16, (n >> 8) & 255, n & 255]; }
    const r = v.match(/\d+(\.\d+)?/g);
    return r && r.length >= 3 ? r.slice(0, 3).map(Number) : fallback;
  };
  const rgba = (c, a) => `rgba(${c[0]},${c[1]},${c[2]},${a})`;

  // Evenly spread points on a sphere (a Fibonacci lattice): the pool.
  const buildSphere = (n) => {
    points = [];
    const g = Math.PI * (3 - Math.sqrt(5));
    for (let i = 0; i < n; i++) {
      const y = 1 - (i / (n - 1)) * 2, r = Math.sqrt(1 - y * y), t = g * i;
      points.push([Math.cos(t) * r, y, Math.sin(t) * r, Math.random()]);
    }
  };

  const readColors = () => {
    const cs = getComputedStyle(stage);
    accent = rgb(cs.getPropertyValue("--accent"), accent);
    ink = rgb(cs.getPropertyValue("--tx"), ink);
    dark = matchMedia("(prefers-color-scheme: dark)").matches;
  };

  // Where each provider and user dot sits, relative to the canvas.
  const readAnchors = () => {
    const box = canvas.getBoundingClientRect();
    anchors = [...stage.querySelectorAll("[data-node]")].map((node, i) => {
      const dot = node.querySelector("i").getBoundingClientRect();
      return {
        x: dot.left + dot.width / 2 - box.left, y: dot.top + dot.height / 2 - box.top,
        out: node.dataset.node === "out", full: node.hasAttribute("data-full"), i,
      };
    });
  };

  const resize = () => {
    const box = canvas.getBoundingClientRect();
    if (!box.width || !box.height) return;
    dpr = Math.min(2, window.devicePixelRatio || 1);
    W = box.width; H = box.height;
    canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const core = stage.querySelector(".stage-core").getBoundingClientRect();
    cx = W / 2; cy = core.top - box.top - Math.min(W, H) * 0.02;
    const narrow = W < 640;
    R = narrow ? Math.min(W * 0.27, 108) : Math.min(H * 0.27, W * 0.15, 150);
    cy = narrow ? H / 2 : H / 2 - 8;
    buildSphere(narrow ? 520 : 900);
    readColors();
    readAnchors();
    if (!running) frame(performance.now(), true);
  };

  // Rotate a point by the scene's angles and project it with perspective.
  const project = (x, y, z) => {
    const sy = Math.sin(rotY + tiltY), cyR = Math.cos(rotY + tiltY);
    const sx = Math.sin(rotX + tiltX), cxR = Math.cos(rotX + tiltX);
    let X = x * cyR - z * sy, Z = x * sy + z * cyR;
    let Y = y * cxR - Z * sx; Z = y * sx + Z * cxR;
    const f = 3.2 / (3.2 + Z);
    return [cx + X * R * f, cy + Y * R * f, Z, f];
  };

  // A token travels from a provider into the pool, or from the pool to a user.
  const spawn = (a) => {
    tokens.push({ a, t: 0, speed: 0.0042 + Math.random() * 0.0034, bend: (Math.random() - 0.5) * 0.5 });
  };

  const path = (a, t) => {
    const toward = Math.atan2(a.y - cy, a.x - cx);
    const ex = cx + Math.cos(toward) * R * 0.92, ey = cy + Math.sin(toward) * R * 0.92;
    const [sx, sy, txp, typ] = a.out ? [ex, ey, a.x, a.y] : [a.x, a.y, ex, ey];
    const mx = (sx + txp) / 2, my = (sy + typ) / 2;
    const nx = -(typ - sy), ny = txp - sx, len = Math.hypot(nx, ny) || 1;
    const k = a.i % 2 ? 0.16 : -0.16;
    const qx = mx + (nx / len) * Math.hypot(txp - sx, typ - sy) * k;
    const qy = my + (ny / len) * Math.hypot(txp - sx, typ - sy) * k;
    const u = 1 - t;
    return [u * u * sx + 2 * u * t * qx + t * t * txp, u * u * sy + 2 * u * t * qy + t * t * typ, sx, sy, qx, qy, txp, typ];
  };

  const drawWires = () => {
    ctx.lineWidth = 1;
    for (const a of anchors) {
      const [, , sx, sy, qx, qy, ex, ey] = path(a, 0);
      ctx.beginPath(); ctx.moveTo(sx, sy); ctx.quadraticCurveTo(qx, qy, ex, ey);
      if (a.full) { ctx.setLineDash([3, 4]); ctx.strokeStyle = rgba(ink, dark ? 0.18 : 0.16); }
      else { ctx.setLineDash([]); ctx.strokeStyle = rgba(a.out ? accent : ink, a.out ? 0.32 : (dark ? 0.2 : 0.14)); }
      ctx.stroke();
    }
    ctx.setLineDash([]);
  };

  const drawRing = (tiltRad, alpha, t) => {
    // A thin orbit around the pool, drawn in 3D so it passes behind and in front.
    const steps = 120;
    let prev = null;
    for (let i = 0; i <= steps; i++) {
      const a = (i / steps) * TAU;
      const x = Math.cos(a) * 1.32, z = Math.sin(a) * 1.32;
      const y = Math.sin(a) * Math.sin(tiltRad) * 1.32 * 0.25;
      const p = project(x, y, z);
      if (prev) {
        ctx.strokeStyle = rgba(accent, alpha * (p[2] < 0 ? 1 : 0.35));
        ctx.beginPath(); ctx.moveTo(prev[0], prev[1]); ctx.lineTo(p[0], p[1]); ctx.stroke();
      }
      prev = p;
    }
    // Three tokens riding the orbit.
    for (let k = 0; k < 3; k++) {
      const a = t * 0.00035 + (k * TAU) / 3;
      const p = project(Math.cos(a) * 1.32, Math.sin(a) * Math.sin(tiltRad) * 1.32 * 0.25, Math.sin(a) * 1.32);
      const s = 2.6 * p[3];
      ctx.fillStyle = rgba(accent, p[2] < 0 ? 1 : 0.45);
      ctx.beginPath(); ctx.arc(p[0], p[1], s, 0, TAU); ctx.fill();
    }
  };

  const drawSphere = (t) => {
    // Soft body behind the points, so the pool reads as a solid object.
    const glow = ctx.createRadialGradient(cx - R * 0.35, cy - R * 0.4, R * 0.1, cx, cy, R * 1.25);
    glow.addColorStop(0, rgba(accent, dark ? 0.22 : 0.12));
    glow.addColorStop(0.6, rgba(accent, dark ? 0.08 : 0.04));
    glow.addColorStop(1, rgba(accent, 0));
    ctx.fillStyle = glow; ctx.beginPath(); ctx.arc(cx, cy, R * 1.25, 0, TAU); ctx.fill();

    const shown = [];
    for (const p of points) {
      // Points breathe a little, like tokens being added and taken.
      const pulse = 1 + Math.sin(t * 0.0012 + p[3] * TAU) * 0.018;
      shown.push(project(p[0] * pulse, p[1] * pulse, p[2] * pulse));
    }
    shown.sort((a, b) => b[2] - a[2]);
    for (const [x, y, z, f] of shown) {
      const front = (1 - z) / 2;
      ctx.fillStyle = rgba(accent, 0.12 + front * 0.78);
      const s = (0.7 + front * 1.25) * f;
      ctx.beginPath(); ctx.arc(x, y, s, 0, TAU); ctx.fill();
    }
  };

  const drawTokens = () => {
    for (const k of tokens) {
      const [x, y] = path(k.a, k.t);
      const fade = Math.min(1, k.t * 6, (1 - k.t) * 6);
      const c = k.a.out ? accent : (dark ? [235, 235, 240] : ink);
      ctx.fillStyle = rgba(c, 0.12 * fade);
      ctx.beginPath(); ctx.arc(x, y, 5.5, 0, TAU); ctx.fill();
      ctx.fillStyle = rgba(c, 0.95 * fade);
      ctx.beginPath(); ctx.arc(x, y, 2.2, 0, TAU); ctx.fill();
    }
  };

  const drawAnchors = () => {
    for (const a of anchors) {
      ctx.fillStyle = a.full ? rgba(ink, 0.25) : rgba(a.out ? accent : ink, a.out ? 1 : 0.6);
      ctx.beginPath(); ctx.arc(a.x, a.y, 3, 0, TAU); ctx.fill();
    }
  };

  const frame = (now, still) => {
    const dt = Math.min(48, now - (last || now)); last = now;
    if (!still) {
      rotY += dt * 0.00016;
      tiltX += (aimY - tiltX) * 0.06; tiltY += (aimX - tiltY) * 0.06;
      for (const a of anchors) if (!a.full && Math.random() < dt * 0.0022) spawn(a);
      for (const k of tokens) k.t += k.speed * dt * 0.06;
      tokens = tokens.filter((k) => k.t < 1);
    } else if (!tokens.length) {
      // A still picture: place a few tokens along each live wire.
      for (const a of anchors) if (!a.full) for (const t of [0.22, 0.55, 0.82]) tokens.push({ a, t, speed: 0, bend: 0 });
    }
    ctx.clearRect(0, 0, W, H);
    drawWires();
    drawRing(0.5, 0.35, now);
    drawSphere(still ? 0 : now);
    drawTokens();
    drawAnchors();
    if (!still && running) raf = requestAnimationFrame((n) => frame(n, false));
  };

  const start = () => {
    if (running || motion.matches || !visible || document.hidden) return;
    running = true; last = 0; tokens = []; raf = requestAnimationFrame((n) => frame(n, false));
  };
  const stop = () => { running = false; cancelAnimationFrame(raf); };
  const refresh = () => { stop(); resize(); start(); if (!running) { tokens = []; frame(performance.now(), true); } };

  stage.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    const b = stage.getBoundingClientRect();
    aimX = ((e.clientX - b.left) / b.width - 0.5) * 0.7;
    aimY = ((e.clientY - b.top) / b.height - 0.5) * 0.35;
  });
  stage.addEventListener("pointerleave", () => { aimX = 0; aimY = 0; });

  new IntersectionObserver(([e]) => { visible = e.isIntersecting; visible ? start() : stop(); }).observe(stage);
  document.addEventListener("visibilitychange", () => (document.hidden ? stop() : start()));
  motion.addEventListener("change", refresh);
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => { readColors(); if (!running) frame(performance.now(), true); });
  document.addEventListener("tf:lang", () => requestAnimationFrame(refresh));
  let timer = 0;
  addEventListener("resize", () => { clearTimeout(timer); timer = setTimeout(refresh, 120); });

  stage.classList.add("is-live");
  resize();
  start();
})();
