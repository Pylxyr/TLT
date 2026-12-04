<script>
  import { invoke } from '@tauri-apps/api/core';
  import { fly, fade, scale } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';

  let { job, onclose } = $props();
  let f = $state({ project: 'Untitled Project', voltage: '69kV', height: '22', custom: '', unit: 'm', conductor: 'linnet', ground: 'ohgw', circuit: 'single', mount: 'db', sde: 0, withCost: false, manual: false, ckm: '' });
  let busy = $state(false), msg = $state(''), ok = $state(false);
  const sdeOn = $derived(f.circuit === 'single' && f.mount !== 'ss' && f.ground !== 'opgw');

  function poleHeight() {
    if (f.height === 'both') return '22m / 27.5m';
    if (f.height !== 'custom') return `${f.height}m`;
    const v = parseFloat(f.custom);
    if (!(v > 0)) throw new Error('Enter a valid custom pole height.');
    return f.unit === 'ft' ? `${(v * 0.3048).toFixed(2)}m (${v}ft)` : `${v}m`;
  }

  async function go() {
    busy = true; msg = ''; ok = false;
    try {
      const boq = { project: f.project.trim() || 'Untitled Project', voltage: f.voltage.trim() || '69kV', poleHeight: poleHeight(), conductor: f.conductor,
        ground: f.ground, circuit: f.circuit, mount: f.mount, sde: sdeOn ? Number(f.sde) || 0 : 0, withCost: f.withCost, ckm: f.manual ? Number(f.ckm) || 0 : null };
      msg = 'Saved to ' + (await invoke('boq_file', { job, boq })); ok = true;
    } catch (e) { msg = e?.message ?? String(e); }
    busy = false;
  }
</script>

<div class="veil" transition:fade={{ duration: 250 }} onclick={onclose} role="presentation"></div>
<div class="modal" transition:scale={{ start: 0.92, duration: 350, easing: cubicOut }} role="dialog" aria-label="Bill of quantities">
  <h2>Bill of quantities</h2>
  <div class="grid">
    <label>Project<input bind:value={f.project} /></label>
    <label>Voltage<input bind:value={f.voltage} /></label>
    <label>Pole height
      <select bind:value={f.height}><option value="22">22 m</option><option value="27.5">27.5 m</option><option value="both">Both (22 m and 27.5 m)</option><option value="custom">Custom</option></select>
    </label>
    {#if f.height === 'custom'}<label in:fly={{ y: -8 }}>Custom height<span class="two"><input type="number" bind:value={f.custom} /><select bind:value={f.unit}><option>m</option><option>ft</option></select></span></label>{/if}
    <label>Conductor<select bind:value={f.conductor}><option value="linnet">336.4 MCM ACSR "Linnet"</option><option value="condor">795 MCM ACSR "Condor"</option></select></label>
    <label>Ground wire<select bind:value={f.ground}><option value="ohgw">OHGW, 7/16" High Grade Steel</option><option value="opgw">OPGW, 24 Fiber</option></select></label>
    <label>Circuit<select bind:value={f.circuit}><option value="single">Single circuit</option><option value="double">Double circuit</option></select></label>
    <label>Mounting<select bind:value={f.mount}><option value="db">Direct buried</option><option value="ss">Self-support</option><option value="both">Both</option></select></label>
    {#if sdeOn}<label in:fly={{ y: -8 }}>Single deadend poles (SDE)<input type="number" min="0" bind:value={f.sde} /></label>{/if}
    <label>Circuit length<select bind:value={f.manual}><option value={false}>From cumulative span</option><option value={true}>Enter manually (km)</option></select></label>
    {#if f.manual}<label in:fly={{ y: -8 }}>Length (km)<input type="number" step="0.001" bind:value={f.ckm} /></label>{/if}
  </div>
  <label class="check"><input type="checkbox" bind:checked={f.withCost} /> Include unit cost and total cost columns (fill them in Excel)</label>
  {#if msg}<p class="msg" class:ok in:fly={{ y: 8 }}>{msg}</p>{/if}
  <div class="acts"><button class="go" class:busy onclick={go}><span>{busy ? 'Generating' : 'Generate BOQ Excel'}</span></button><button class="ghost" onclick={onclose}>Close</button></div>
</div>

<style>
  .veil { position: fixed; inset: 0; z-index: 20; background: #020b16b3; backdrop-filter: blur(6px); }
  .modal { position: fixed; z-index: 21; left: 50%; top: 50%; translate: -50% -50%; width: min(640px, 92vw); max-height: 90vh; overflow: auto; padding: 26px; border-radius: 20px; border: 1px solid #8fc4f088; background: #0a2a4df2; color: #eaf4ff; box-shadow: 0 30px 90px #000b, 0 0 60px #8fc4f01f; }
  h2 { margin: 0 0 16px; font-weight: 600; }
  .grid { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; margin-bottom: 14px; }
  label { display: grid; gap: 6px; font-size: .85rem; color: #b9d6f2; } .two { display: flex; gap: 8px; } .two input { flex: 1; }
  input, select { background: #05152a; color: #eaf4ff; border: 1px solid #8fc4f044; border-radius: 10px; padding: 9px 10px; font: inherit; transition: border-color .3s, box-shadow .3s; }
  input:focus, select:focus { outline: 0; border-color: #8fc4f0; box-shadow: 0 0 0 4px #8fc4f01f; }
  .check { display: flex; align-items: center; gap: 10px; margin: 6px 0 16px; } .check input { width: 18px; height: 18px; accent-color: #ff7a3d; }
  .msg { margin: 0 0 14px; color: #ff9aa8; font-size: .88rem; word-break: break-all; } .msg.ok { color: #6fe3b0; }
  .acts { display: flex; gap: 12px; }
  .go { position: relative; overflow: hidden; flex: 1; border: 0; border-radius: 12px; padding: 13px 18px; font: 600 1rem inherit; font-family: inherit; color: #1a0b02; background: linear-gradient(110deg, #ff7a3d, #ffb066); cursor: pointer; transition: transform .25s, box-shadow .25s; }
  .go::after { content: ''; position: absolute; inset: 0; background: linear-gradient(100deg, transparent 30%, #fff8 50%, transparent 70%); transform: translateX(-100%); animation: shine 3.2s ease-in-out infinite; }
  .go:hover { transform: translateY(-2px); box-shadow: 0 10px 30px #ff7a3d55; } .go.busy { animation: pulse 1s infinite; }
  .ghost { background: none; border: 1px solid #8fc4f066; color: #eaf4ff; border-radius: 12px; padding: 0 20px; font: inherit; cursor: pointer; transition: background .3s, transform .25s; } .ghost:hover { background: #8fc4f022; transform: translateY(-2px); }
  @keyframes shine { 0%, 55% { transform: translateX(-100%); } 100% { transform: translateX(100%); } } @keyframes pulse { 50% { box-shadow: 0 0 0 10px #ff7a3d22; } }
  @media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation-duration: .01ms !important; transition-duration: .01ms !important; } }
</style>
