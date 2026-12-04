<script>
  import L from 'leaflet';
  import 'leaflet/dist/leaflet.css';

  let { pts = [], hot = $bindable(-1), corridor = null } = $props();
  const tone = { 'Suspension': '#6fe3b0', 'Tension': '#8fc4f0', 'Tension (heavy)': '#ffd166', 'Dead-end': '#ff5d73' };
  let el;
  let map = $state.raw(null);
  let grp, markers = [], rowLayer = null;

  $effect(() => {
    const m = L.map(el, { zoomSnap: 0.25 }).setView([12.5, 122], 6);
    const osm = L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', { maxZoom: 19, className: 'osm', attribution: '&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors' }).addTo(m);
    const sat = L.tileLayer('https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}', { maxZoom: 19, attribution: 'Tiles &copy; Esri' });
    L.control.layers({ Streets: osm, Satellite: sat }).addTo(m);
    L.control.scale({ imperial: false }).addTo(m);
    grp = L.layerGroup().addTo(m);
    const t = setTimeout(() => m.invalidateSize(), 900);
    map = m;
    return () => { clearTimeout(t); m.remove(); };
  });

  $effect(() => { if (map) draw(pts); });
  $effect(() => {
    if (!map) return;
    rowLayer?.remove(); rowLayer = null;
    if (corridor?.ring.length) rowLayer = L.polygon(corridor.ring, { color: '#ffd166', weight: 1.5, fillColor: '#ffd166', fillOpacity: 0.12, dashArray: '4 4', interactive: false, className: 'row' }).addTo(map);
  });
  $effect(() => { markers.forEach((mk, i) => mk.setRadius(i === hot ? 12 : 7)); });

  function draw(p) {
    grp.clearLayers(); markers = [];
    if (!p.length) return;
    const ll = p.map((q) => [q.lat, q.lon]);
    if (p.length > 1) { const l = L.polyline(ll, { color: '#ff7a3d', weight: 3.5, className: 'wire' }).addTo(grp); l.getElement()?.setAttribute('pathLength', '1'); }
    p.forEach((q, i) => {
      const mk = L.circleMarker(ll[i], { radius: 7, color: '#eaf4ff', weight: 2, fillColor: tone[q.kind], fillOpacity: 1, className: 'tower' }).addTo(grp);
      const t = document.createElement('span'); t.textContent = (q.label || q.idx) + '  ' + q.kind; // textContent: file labels are never parsed as HTML
      mk.bindTooltip(t, { direction: 'top', offset: [0, -8] });
      mk.on('mouseover', () => (hot = i)); mk.on('mouseout', () => (hot = -1));
      markers.push(mk);
    });
    map.flyToBounds(L.latLngBounds(ll).pad(0.35), { duration: 1.6, maxZoom: 17 });
  }
</script>

<div class="map" bind:this={el}></div>

<style>
  .map { height: 330px; border-radius: 12px; overflow: hidden; border: 1px solid #8fc4f033; background: #05152a; }
  :global(.osm) { filter: invert(1) hue-rotate(200deg) saturate(.55) brightness(.85) contrast(.95); }
  :global(.wire) { stroke-dasharray: 1; animation: mdraw 2.2s .5s cubic-bezier(.4,0,.2,1) both; filter: drop-shadow(0 0 6px #ff7a3d); }
  :global(.tower) { animation: mpulse 2.4s ease-in-out infinite; transition: r .25s; }
  :global(.leaflet-tooltip) { background: #0a2a4d; color: #eaf4ff; border: 1px solid #8fc4f066; border-radius: 8px; box-shadow: 0 6px 24px #0008; }
  :global(.leaflet-tooltip-top::before) { border-top-color: #0a2a4d; }
  :global(.leaflet-control-layers), :global(.leaflet-bar a) { background: #0a2a4de6; color: #eaf4ff; border-color: #8fc4f044; }
  :global(.row) { animation: rowin 1s ease-out both; }
  @keyframes rowin { from { fill-opacity: 0; stroke-opacity: 0; } }
  @keyframes mdraw { from { stroke-dashoffset: 1; } to { stroke-dashoffset: 0; } }
  @keyframes mpulse { 50% { stroke-width: 5; stroke-opacity: .55; } }
</style>
