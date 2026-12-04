<script>
  import { check } from '@tauri-apps/plugin-updater';
  import { relaunch } from '@tauri-apps/plugin-process';
  import { getVersion } from '@tauri-apps/api/app';
  import { fly, fade } from 'svelte/transition';
  import { Tween } from 'svelte/motion';
  import { cubicOut } from 'svelte/easing';

  let phase = $state('idle');
  let version = $state('');
  let latest = $state.raw(null);
  let msg = $state('');
  let total = $state(0);
  let got = 0;
  const pct = new Tween(0, { duration: 350, easing: cubicOut });

  $effect(() => {
    getVersion().then((v) => (version = v)).catch(() => {});
    const t = setTimeout(() => look(true), 3500);
    return () => clearTimeout(t);
  });

  async function look(quiet = false) {
    phase = 'checking'; msg = '';
    try {
      const u = await check();
      if (u) { latest = u; phase = 'available'; return; }
      phase = 'current'; if (!quiet) msg = 'You are on the latest version.';
      setTimeout(() => { if (phase === 'current') { phase = 'idle'; msg = ''; } }, 4000);
    } catch (e) { phase = 'idle'; if (!quiet) msg = 'Update check failed: ' + e; }
  }

  async function install() {
    phase = 'downloading'; got = 0; total = 0; pct.set(0, { duration: 0 }); msg = '';
    try {
      await latest.downloadAndInstall((ev) => {
        if (ev.event === 'Started') total = ev.data.contentLength ?? 0;
        else if (ev.event === 'Progress') { got += ev.data.chunkLength; if (total) pct.set((got / total) * 100); }
        else if (ev.event === 'Finished') pct.set(100);
      });
      phase = 'ready'; await relaunch();
    } catch (e) { phase = 'available'; msg = 'Update failed: ' + e; }
  }
</script>

<div class="chip">
  {#if version}<span>Version {version}</span>{/if}
  <button class="ghost" disabled={phase === 'checking' || phase === 'downloading'} onclick={() => look(false)}>
    {phase === 'checking' ? 'Checking' : 'Check for updates'}
  </button>
  {#if msg && phase !== 'available'}<em transition:fade>{msg}</em>{/if}
</div>

{#if phase === 'available' || phase === 'downloading' || phase === 'ready'}
  <aside class="card" in:fly={{ y: 40, duration: 600, easing: cubicOut }} out:fly={{ y: 30, duration: 300 }}>
    <h3>Version {latest.version} is available</h3>
    {#if latest.body}<p class="notes">{latest.body}</p>{/if}
    {#if phase === 'available'}
      <div class="acts">
        <button class="go" onclick={install}><span>Install and restart</span></button>
        <button class="ghost" onclick={() => (phase = 'idle')}>Later</button>
      </div>
    {:else}
      <div class="track"><i style="width:{pct.current}%"></i></div>
      <small>{phase === 'ready' ? 'Restarting' : total ? Math.round(pct.current) + '% downloaded' : 'Downloading'}</small>
    {/if}
    {#if msg}<p class="err">{msg}</p>{/if}
  </aside>
{/if}

<style>
  .chip { position: fixed; top: 14px; right: 18px; z-index: 5; display: flex; align-items: center; gap: 10px; color: #b9d6f2; font-size: .85rem; }
  .ghost { background: #0a2a4dcc; border: 1px solid #8fc4f066; color: #eaf4ff; border-radius: 10px; padding: 7px 13px; font: inherit; cursor: pointer; backdrop-filter: blur(8px); transition: background .3s, transform .25s, border-color .3s; }
  .ghost:hover:not(:disabled) { background: #8fc4f022; border-color: #8fc4f0; transform: translateY(-2px); } .ghost:disabled { opacity: .6; animation: breathe 1.2s ease-in-out infinite; }
  em { font-style: normal; color: #ffd166; }
  .card { position: fixed; right: 22px; bottom: 22px; z-index: 6; width: 340px; padding: 20px; border-radius: 18px; border: 1px solid #8fc4f088; background: #0a2a4def; backdrop-filter: blur(14px); box-shadow: 0 20px 60px #000a, 0 0 40px #8fc4f01f; color: #eaf4ff; }
  h3 { margin: 0 0 8px; font-weight: 600; } .notes { color: #b9d6f2; font-size: .88rem; line-height: 1.5; max-height: 120px; overflow: auto; white-space: pre-wrap; margin: 0 0 14px; }
  .acts { display: flex; gap: 10px; } .go { position: relative; overflow: hidden; flex: 1; border: 0; border-radius: 12px; padding: 12px 16px; font: 600 .95rem inherit; font-family: inherit; color: #1a0b02; background: linear-gradient(110deg, #ff7a3d, #ffb066); cursor: pointer; transition: transform .25s, box-shadow .25s; }
  .go::after { content: ''; position: absolute; inset: 0; background: linear-gradient(100deg, transparent 30%, #fff8 50%, transparent 70%); transform: translateX(-100%); animation: shine 3s ease-in-out infinite; } .go:hover { transform: translateY(-2px); box-shadow: 0 10px 30px #ff7a3d55; }
  .track { height: 8px; border-radius: 99px; background: #05152a; overflow: hidden; } .track i { display: block; height: 100%; border-radius: 99px; background: linear-gradient(90deg, #ff7a3d, #ffb066, #ff7a3d); background-size: 200% 100%; animation: flow 1.2s linear infinite; }
  small { display: block; margin-top: 8px; color: #b9d6f2; } .err { color: #ff9aa8; font-size: .85rem; margin: 10px 0 0; }
  @keyframes shine { 0%, 55% { transform: translateX(-100%); } 100% { transform: translateX(100%); } } @keyframes flow { to { background-position: -200% 0; } } @keyframes breathe { 50% { opacity: .3; } }
  @media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation-duration: .01ms !important; transition-duration: .01ms !important; } }
</style>
