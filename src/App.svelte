<script>
  import { invoke } from '@tauri-apps/api/core';
  import { Tween } from 'svelte/motion';
  import { cubicOut } from 'svelte/easing';
  import { fly, fade, scale } from 'svelte/transition';
  import { flip } from 'svelte/animate';
  import PlanMap from './Map.svelte';
  import Updater from './Updater.svelte';
  import Boq from './Boq.svelte';

  const modes = [
    ['wgs2utm', 'WGS84 to UTM'], ['wgs2prs', 'WGS84 to PRS92'], ['utm2wgs', 'UTM to WGS84'],
    ['prs2wgs', 'PRS92 to WGS84'], ['utm2prs', 'UTM to PRS92'], ['prs2utm', 'PRS92 to UTM']
  ];
  const sample = `T-01: 121.0500, 14.5800
T-02: 121.0560, 14.5850
T-03: 121.0630, 14.5870
T-04: 121.0690, 14.5930
T-05: 121.0770, 14.5960`;
  const tone = { 'Suspension': '#6fe3b0', 'Tension': '#8fc4f0', 'Tension (heavy)': '#ffd166', 'Dead-end': '#ff5d73' };
  const title = [...'Line survey desk'];
  const tween = () => new Tween(0, { duration: 1400, easing: cubicOut });
  const total = tween(), longest = tween(), ruling = tween(), dev = tween();

  let mode = $state('wgs2utm');
  let text = $state(sample);
  let out = $state(null);
  let busy = $state(false);
  let err = $state('');
  let hot = $state(-1);
  let utmZone = $state(51);
  let pa = $state('121.05, 14.58');
  let pb = $state(`14°35'12"N 121°4'30"E`);
  let pr = $state(null);
  let perr = $state('');
  let note = $state('');

  let azimuth = $state(false);
  let showBoq = $state(false);
  let rowOn = $state(false);
  let half = $state(35);
  let rowPresets = $state([]);
  let corridor = $state(null);
  let presets = $state([]);
  let pname = $state('');
  const job = $derived({ mode, text, utmZone, de: 0, dn: 0, azimuth });
  const plc = $derived(rowPresets.find((p) => p.half_width === Number(half)));
  const mi = $derived(modes.findIndex(([k]) => k === mode));
  const toGeo = $derived(mode.endsWith('wgs'));
  const cols = $derived(toGeo ? ['Longitude', 'Latitude'] : ['Easting', 'Northing']);

  async function run() {
    busy = true; err = '';
    try {
      const r = await invoke('convert', { job });
      out = r; total.set(r.total); longest.set(r.longest); ruling.set(r.ruling); dev.set(r.max_dev);
      err = r.errors.join('  |  ');
    } catch (e) { err = String(e); }
    busy = false;
  }
  async function p2p() { perr = ''; try { pr = await invoke('p2p', { a: pa, b: pb, utmZone }); } catch (e) { pr = null; perr = String(e); } }
  async function save(kind) {
    try { note = 'Saved to ' + (await invoke('export_file', { kind, job })); } catch (e) { note = String(e); }
    setTimeout(() => (note = ''), 6000);
  }
  async function load(ev) {
    const f = ev.target.files[0]; if (!f) return; ev.target.value = '';
    const buf = new Uint8Array(await f.arrayBuffer());
    try { text = buf[0] === 0x50 && buf[1] === 0x4b ? await invoke('kmz_to_text', { bytes: Array.from(buf) }) : new TextDecoder().decode(buf); err = ''; run(); }
    catch (e) { err = String(e); }
  }
  $effect(() => { invoke('row_presets').then((p) => (rowPresets = p)); loadPresets(); });
  $effect(() => {
    const pts = out?.pts ?? [], w = Number(half) || 0;
    if (rowOn && pts.length > 1 && w > 0) invoke('row_corridor', { pts: pts.map((p) => [p.lat, p.lon]), halfWidth: w }).then((c) => (corridor = c));
    else corridor = null;
  });
  async function loadPresets() { try { presets = await invoke('presets_list'); } catch (e) { err = String(e); } }
  async function savePreset() { try { presets = await invoke('preset_save', { preset: { name: pname.trim(), mode, text, utmZone, de: 0, dn: 0, saved: '' } }); pname = ''; } catch (e) { err = String(e); } }
  async function delPreset(name) { presets = await invoke('preset_delete', { name }); }
  function usePreset(p) { mode = p.mode; text = p.text; utmZone = p.utmZone; run(); }
  async function copy(what) {
    try { await navigator.clipboard.writeText(await invoke('copy_text', { job, what })); note = 'Copied ' + what; } catch (e) { note = String(e); }
    setTimeout(() => (note = ''), 3000);
  }
  const f = (v, n = 2) => (v == null ? '-' : v.toLocaleString('en-US', { minimumFractionDigits: n, maximumFractionDigits: n }));
</script>

<div class="sky"><i></i><i></i><i></i></div>
<Updater />
<main>
  <header>
    <h1>{#each title as c, i}<span style="animation-delay:{i * 45}ms">{c === ' ' ? '\u00a0' : c}</span>{/each}</h1>
    <p in:fade={{ delay: 900, duration: 800 }}>Convert tower coordinates between WGS84, UTM and PRS92, then read spans, bearings and deflection angles.</p>
  </header>

  <nav class="modes" style="--i:{mi}">
    <b class="slider"></b>
    {#each modes as [k, name]}<button class:on={k === mode} onclick={() => (mode = k)}>{name}</button>{/each}
  </nav>

  <section class="grid">
    <div class="panel input" in:fly={{ x: -40, duration: 700, easing: cubicOut }}>
      <label for="pts">Tower coordinates</label>
      <textarea id="pts" bind:value={text} spellcheck="false" rows="9"></textarea>
      <div class="row">
        {#if mode.startsWith('utm')}<label class="z">UTM zone <input type="number" min="1" max="60" bind:value={utmZone} /></label>{/if}
        <label class="file">Import<input type="file" accept=".csv,.txt,.tsv,.kml,.kmz" onchange={load} /></label>
        <button class="go" class:busy onclick={run}><span>{busy ? 'Converting' : 'Convert and analyse'}</span></button>
      </div>
      {#if err}<p class="err" in:fly={{ y: 10 }}>{err}</p>{/if}
      <div class="blk">
        <div class="hd"><label for="rw">Right of way (half-width, m)</label>
          <button class="tog" class:on={rowOn} onclick={() => (rowOn = !rowOn)} aria-pressed={rowOn}><i></i></button></div>
        <div class="chips">{#each rowPresets as r (r.kv)}<button class="ghost" class:sel={Number(half) === r.half_width} onclick={() => (half = r.half_width)}>{r.kv} {r.half_width} m</button>{/each}
          <input id="rw" type="number" min="1" bind:value={half} /></div>
        {#if plc}<p class="res" in:fly={{ y: 8 }}>{plc.label}: horizontal {plc.horiz}, vertical {plc.vert}</p>{/if}
        {#if corridor?.length_m}<p class="res" in:fade>Corridor {f(corridor.length_m, 0)} m long, {f(corridor.area_ha, 2)} ha</p>{/if}
      </div>
      <div class="blk">
        <label for="pn">Saved inputs</label>
        <div class="chips"><input id="pn" placeholder="Name this input" bind:value={pname} onkeydown={(e) => e.key === 'Enter' && savePreset()} /><button class="ghost" disabled={!pname.trim()} onclick={savePreset}>Save</button></div>
        {#each presets as p (p.name)}
          <div class="pre" animate:flip={{ duration: 300 }} in:fly={{ x: -16 }} out:fade={{ duration: 150 }}>
            <span title={p.name}>{p.name}</span><em>{p.mode}</em><button class="ghost" onclick={() => usePreset(p)}>Load</button><button class="ghost" aria-label="Delete {p.name}" onclick={() => delPreset(p.name)}>x</button>
          </div>
        {:else}<p class="res">No saved inputs yet.</p>{/each}
      </div>
      <div class="p2p">
        <label for="pa">Point to point</label>
        <input id="pa" bind:value={pa} oninput={p2p} /><input aria-label="Second point" bind:value={pb} oninput={p2p} />
        <button class="ghost" onclick={p2p}>Measure</button>
        {#if pr}<p class="res" in:fly={{ y: 8 }}><strong>{f(pr.dist)} m</strong> bearing {f(pr.az1)} deg, arriving {f(pr.az2)} deg</p>{/if}
        {#if perr}<p class="err" in:fly={{ y: 8 }}>{perr}</p>{/if}
      </div>
    </div>

    <div class="panel plan" in:fly={{ x: 40, duration: 700, delay: 120, easing: cubicOut }}>
      <PlanMap pts={out?.pts ?? []} {corridor} bind:hot />
      <div class="stats">
        {#each [['Length', total.current, 'm'], ['Longest span', longest.current, 'm'], ['Ruling span', ruling.current, 'm'], ['Max deflection', dev.current, 'deg']] as [l, v, u], i}
          <div in:fly={{ y: 20, delay: 300 + i * 90 }}><strong>{f(v)}</strong><em>{u}</em><small>{l}</small></div>
        {/each}
      </div>
    </div>
  </section>

  {#if out && out.pts.length}
    <section class="panel table" in:fly={{ y: 40, duration: 600 }}>
      <div class="bar"><span>{out.pts.length} towers{#if out.dups}, {out.dups} duplicate{/if}{#if out.zone_changes}, {out.zone_changes} zone change{/if}</span>
        <span class="acts">{#if note}<em in:fade>{note}</em>{/if}
          <label class="az"><input type="checkbox" bind:checked={azimuth} /> Azimuth bearings</label></span></div>
      <div class="acts wrap" in:fade>
        {#each [['csv', 'CSV'], ['survey_csv', 'Survey CSV'], ['xlsx', 'Excel'], ['survey_xlsx', 'Survey Excel'], ['kml', 'KML'], ['schedule', 'Tower schedule']] as [k, l]}<button class="ghost" onclick={() => save(k)}>{l}</button>{/each}
        <button class="ghost strong" onclick={() => (showBoq = true)}>BOQ</button>
        {#each [['bare', 'Copy coordinates'], ['label', 'Copy with labels'], ['all', 'Copy table']] as [k, l]}<button class="ghost" onclick={() => copy(k)}>{l}</button>{/each}
      </div>
      <table>
        <thead><tr><th>Tower</th><th>{cols[0]}</th><th>{cols[1]}</th><th>Zone</th><th>Bearing</th><th>Deflection</th><th>Type</th><th>Span (m)</th><th>Cumulative (m)</th><th>Check</th></tr></thead>
        <tbody>
          {#each out.pts as p, i (p.idx)}
            <tr class:hot={hot === i} animate:flip={{ duration: 400 }} in:fly={{ x: -24, delay: i * 55, duration: 450 }}
                onmouseenter={() => (hot = i)} onmouseleave={() => (hot = -1)}>
              <td>{p.label || p.idx}</td><td>{f(p.a, toGeo ? 7 : 3)}</td><td>{f(p.b, toGeo ? 7 : 3)}</td><td>{p.zone || '-'}</td>
              <td>{f(p.bearing)}</td><td>{p.dev == null ? '-' : f(p.dev) + ' ' + p.dir}</td>
              <td><span class="chip" style="--c:{tone[p.kind]}">{p.kind}</span></td><td>{f(p.span)}</td><td>{f(p.cum)}</td><td class:warn={p.warn}>{p.warn || 'ok'}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/if}
</main>
{#if showBoq}<Boq {job} onclose={() => (showBoq = false)} />{/if}

<style>
  :global(:root) { --ink: #06192e; --deep: #0a2a4d; --line: #8fc4f0; --paper: #eaf4ff; --signal: #ff7a3d; }
  :global(body) { margin: 0; background: var(--ink); color: var(--paper); font-family: 'Bahnschrift', 'Segoe UI Variable Display', 'Avenir Next', system-ui, sans-serif; overflow-x: hidden; }
  .sky { position: fixed; inset: 0; z-index: -1; background-image: linear-gradient(#8fc4f014 1px, transparent 1px), linear-gradient(90deg, #8fc4f014 1px, transparent 1px); background-size: 44px 44px; animation: drift 14s linear infinite; }
  .sky i { position: absolute; width: 46vw; height: 46vw; border-radius: 50%; filter: blur(90px); opacity: .35; animation: float 18s ease-in-out infinite alternate; }
  .sky i:nth-child(1) { background: #15497a; left: -10vw; top: -14vw; } .sky i:nth-child(2) { background: #ff7a3d33; right: -12vw; top: 20vh; animation-delay: -6s; } .sky i:nth-child(3) { background: #0f6a8a; left: 30vw; bottom: -24vw; animation-delay: -11s; }
  main { max-width: 1240px; margin: 0 auto; padding: 36px 28px 60px; }
  h1 { font-size: clamp(2.4rem, 5vw, 4rem); font-weight: 600; letter-spacing: -.02em; margin: 0; }
  h1 span { display: inline-block; opacity: 0; animation: rise .7s cubic-bezier(.2,.9,.2,1) forwards; }
  header p { color: #b9d6f2; max-width: 56ch; line-height: 1.55; margin: 10px 0 26px; }
  .modes { position: relative; display: inline-grid; grid-template-columns: repeat(6, 1fr); padding: 5px; border: 1px solid #8fc4f044; border-radius: 14px; background: #0a2a4d99; backdrop-filter: blur(8px); margin-bottom: 22px; }
  .modes button { position: relative; z-index: 1; background: none; border: 0; color: #b9d6f2; padding: 11px 18px; font: inherit; cursor: pointer; transition: color .3s; white-space: nowrap; }
  .modes button.on { color: #06192e; font-weight: 600; }
  .slider { position: absolute; top: 5px; bottom: 5px; left: 5px; width: calc((100% - 10px) / 6); border-radius: 10px; background: linear-gradient(120deg, #eaf4ff, #8fc4f0); transform: translateX(calc(var(--i) * 100%)); transition: transform .55s cubic-bezier(.65,-.25,.25,1.25); box-shadow: 0 0 24px #8fc4f066; }
  .grid { display: grid; grid-template-columns: 380px 1fr; gap: 20px; }
  .panel { border: 1px solid #8fc4f033; border-radius: 18px; background: #0a2a4dbb; backdrop-filter: blur(10px); padding: 20px; transition: border-color .4s, box-shadow .4s; }
  .panel:hover { border-color: #8fc4f088; box-shadow: 0 0 40px #8fc4f01f; }
  label { font-size: .9rem; color: #b9d6f2; }
  textarea { width: 100%; box-sizing: border-box; margin-top: 8px; background: #05152a; color: var(--paper); border: 1px solid #8fc4f033; border-radius: 12px; padding: 12px; font: 13px/1.6 'Cascadia Mono', 'SF Mono', Consolas, monospace; resize: vertical; transition: border-color .3s, box-shadow .3s; }
  textarea:focus { outline: 0; border-color: var(--line); box-shadow: 0 0 0 4px #8fc4f01f; }
  .row { display: flex; gap: 12px; align-items: center; margin-top: 14px; } .z input { width: 56px; margin-left: 6px; background: #05152a; color: inherit; border: 1px solid #8fc4f044; border-radius: 8px; padding: 6px; }
  .go { position: relative; overflow: hidden; flex: 1; border: 0; border-radius: 12px; padding: 14px 18px; font: 600 1rem inherit; font-family: inherit; color: #1a0b02; background: linear-gradient(110deg, #ff7a3d, #ffb066); cursor: pointer; transition: transform .25s, box-shadow .25s; }
  .go::after { content: ''; position: absolute; inset: 0; background: linear-gradient(100deg, transparent 30%, #fff8 50%, transparent 70%); transform: translateX(-100%); animation: shine 3.2s ease-in-out infinite; }
  .go:hover { transform: translateY(-2px) scale(1.01); box-shadow: 0 10px 30px #ff7a3d55; } .go:active { transform: scale(.97); } .go.busy { animation: pulse 1s infinite; }
  .file { padding: 12px 14px; border: 1px solid #8fc4f055; border-radius: 12px; cursor: pointer; transition: background .3s, transform .25s; } .file:hover { background: #8fc4f01f; transform: translateY(-2px); } .file input { display: none; }
  .p2p { margin-top: 20px; display: grid; gap: 8px; } .p2p input { background: #05152a; color: inherit; border: 1px solid #8fc4f033; border-radius: 10px; padding: 9px 11px; font: 13px 'Cascadia Mono', Consolas, monospace; transition: border-color .3s, box-shadow .3s; } .p2p input:focus { outline: 0; border-color: var(--line); box-shadow: 0 0 0 4px #8fc4f01f; }
  .res { margin: 4px 0 0; color: #b9d6f2; } .res strong { color: var(--paper); font-size: 1.3rem; margin-right: 6px; }
  .ghost { background: none; border: 1px solid #8fc4f066; color: var(--paper); border-radius: 10px; padding: 8px 14px; font: inherit; cursor: pointer; transition: background .3s, transform .25s, border-color .3s; } .ghost:hover { background: #8fc4f022; border-color: var(--line); transform: translateY(-2px); }
  .bar { display: flex; justify-content: space-between; align-items: center; margin-bottom: 10px; color: #b9d6f2; } .acts { display: flex; gap: 10px; align-items: center; } .acts em { font-style: normal; color: #6fe3b0; font-size: .85rem; }
  .blk { margin-top: 18px; display: grid; gap: 8px; } .hd { display: flex; justify-content: space-between; align-items: center; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; } .chips input { flex: 1; min-width: 90px; background: #05152a; color: inherit; border: 1px solid #8fc4f033; border-radius: 10px; padding: 8px 10px; font: inherit; }
  .chips input:focus { outline: 0; border-color: var(--line); box-shadow: 0 0 0 4px #8fc4f01f; } .ghost.sel { background: #8fc4f033; border-color: var(--line); } .ghost:disabled { opacity: .4; cursor: default; } .strong { border-color: #ff7a3d; color: #ffb066; }
  .tog { width: 44px; height: 24px; border-radius: 99px; border: 1px solid #8fc4f066; background: #05152a; padding: 0; cursor: pointer; transition: background .3s, border-color .3s; } .tog i { display: block; width: 16px; height: 16px; margin: 3px; border-radius: 50%; background: #8fc4f0; transition: transform .35s cubic-bezier(.65,-.25,.25,1.25), background .3s; }
  .tog.on { background: #ff7a3d44; border-color: #ff7a3d; } .tog.on i { transform: translateX(20px); background: #ff7a3d; }
  .pre { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border-radius: 10px; background: #05152a88; } .pre span { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; } .pre em { font-style: normal; color: #8fc4f0; font-size: .75rem; }
  .acts.wrap { display: flex; flex-wrap: wrap; gap: 8px; margin-bottom: 12px; } .az { display: flex; gap: 6px; align-items: center; font-size: .85rem; } .az input { accent-color: #ff7a3d; }
  .warn { color: #ffd166; }
  .err { color: #ff9aa8; font-size: .85rem; margin: 12px 0 0; }
  .plan svg { width: 100%; height: 280px; display: block; }
  .sweep { animation: sweep 5s linear infinite; }
  .glow { fill: none; stroke: var(--signal); stroke-width: 10; opacity: .2; stroke-linejoin: round; stroke-dasharray: 1; animation: draw 2s .3s cubic-bezier(.4,0,.2,1) both; filter: blur(5px); }
  .wire { fill: none; stroke: var(--signal); stroke-width: 2.5; stroke-linejoin: round; stroke-dasharray: 1; animation: draw 2s .3s cubic-bezier(.4,0,.2,1) both; }
  .tw { cursor: pointer; } .tw text { fill: var(--paper); font-size: 12px; text-anchor: middle; opacity: .85; }
  .ring { fill: none; stroke-width: 1.5; transform-origin: center; animation: ping 2.4s ease-out infinite; } .tw.hot circle:last-of-type, .tw.hot text { opacity: 1; } .tw.hot .ring { r: 15; }
  .idle { fill: #8fc4f0; opacity: .6; text-anchor: middle; animation: breathe 3s ease-in-out infinite; }
  .stats { display: grid; grid-template-columns: repeat(4, 1fr); gap: 14px; margin-top: 8px; }
  .stats div { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px; } .stats strong { font-size: 1.5rem; font-variant-numeric: tabular-nums; } .stats em { color: #8fc4f0; font-style: normal; font-size: .8rem; } .stats small { flex-basis: 100%; color: #b9d6f2; }
  .table { margin-top: 20px; overflow-x: auto; } table { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; font-size: .9rem; }
  th { text-align: left; color: #8fc4f0; font-weight: 500; padding: 8px 12px; border-bottom: 1px solid #8fc4f033; } td { padding: 11px 12px; border-bottom: 1px solid #8fc4f012; }
  tr { transition: background .25s; } tr.hot { background: #8fc4f01f; }
  .chip { display: inline-block; padding: 3px 11px; border-radius: 999px; border: 1px solid var(--c); color: var(--c); background: color-mix(in srgb, var(--c) 14%, transparent); font-size: .8rem; }
  @keyframes drift { to { background-position: 44px 44px; } } @keyframes float { to { transform: translate(8vw, 6vh) scale(1.15); } }
  @keyframes rise { from { opacity: 0; transform: translateY(26px) rotate(4deg); filter: blur(6px); } to { opacity: 1; transform: none; filter: none; } }
  @keyframes shine { 0%, 55% { transform: translateX(-100%); } 100% { transform: translateX(100%); } }
  @keyframes pulse { 50% { box-shadow: 0 0 0 10px #ff7a3d22; } } @keyframes draw { from { stroke-dashoffset: 1; } to { stroke-dashoffset: 0; } }
  @keyframes sweep { to { transform: translateX(900px); } } @keyframes ping { 0% { transform: scale(.7); opacity: .9; } 100% { transform: scale(2); opacity: 0; } } @keyframes breathe { 50% { opacity: .25; } }
  @media (max-width: 980px) { .grid { grid-template-columns: 1fr; } .modes { grid-template-columns: repeat(3, 1fr); } .slider { display: none; } .modes button.on { background: #eaf4ff; border-radius: 10px; } }
  @media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation-duration: .01ms !important; animation-iteration-count: 1 !important; transition-duration: .01ms !important; } }
</style>
