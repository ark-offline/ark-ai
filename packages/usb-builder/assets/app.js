(function () {
  'use strict';

  let currentStep = 1;
  let presets = [];
  let selectedPreset = 'survival';
  let volumes = [];
  let pollTimer = null;

  const stepPills = document.querySelectorAll('.step-pill');
  const stepPanes = [1, 2, 3, 4].map(function (n) { return document.getElementById('step-' + n); });
  const prevBtn = document.getElementById('prev-btn');
  const nextBtn = document.getElementById('next-btn');
  const stepCounter = document.getElementById('step-counter');

  const presetGrid = document.getElementById('preset-grid');
  const presetDetail = document.getElementById('preset-detail');
  const docsInput = document.getElementById('docs-input');
  const mapsInput = document.getElementById('maps-input');
  const zimInput = document.getElementById('zim-input');
  const modelInput = document.getElementById('model-input');
  const engineInput = document.getElementById('engine-input');
  const backendSelect = document.getElementById('backend-select');
  const launcherInput = document.getElementById('launcher-input');

  const volumesGrid = document.getElementById('volumes-grid');
  const refreshVolumesBtn = document.getElementById('refresh-volumes-btn');
  const destInput = document.getElementById('dest-input');

  const summaryBar = document.getElementById('summary-bar');
  const startBuildBtn = document.getElementById('start-build-btn');
  const closeDoneBtn = document.getElementById('close-done-btn');
  const shutdownTopBtn = document.getElementById('shutdown-top-btn');
  const errorBanner = document.getElementById('error-banner');
  const successBanner = document.getElementById('success-banner');
  const progressStepsEl = document.getElementById('progress-steps');
  const buildLogsEl = document.getElementById('build-logs');

  function esc(str) {
    return String(str || '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function parseLines(text) {
    return String(text || '')
      .split(/\r?\n/)
      .map(function (line) { return line.trim(); })
      .filter(Boolean);
  }

  function goToStep(step) {
    currentStep = Math.max(1, Math.min(4, step));
    stepPills.forEach(function (btn) {
      btn.classList.toggle('active', Number(btn.getAttribute('data-step')) === currentStep);
    });
    stepPanes.forEach(function (pane, idx) {
      pane.classList.toggle('active', idx + 1 === currentStep);
    });
    prevBtn.disabled = currentStep === 1;
    nextBtn.classList.toggle('hidden', currentStep === 4);
    stepCounter.textContent = 'Paso ' + currentStep + ' de 4';
    if (currentStep === 4) {
      renderSummary();
    }
  }

  function renderPresets() {
    presetGrid.innerHTML = '';
    presets.forEach(function (p) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'preset-card' + (p.slug === selectedPreset ? ' selected' : '');
      btn.innerHTML =
        '<span class="preset-slug">' + esc(p.slug) + '</span>' +
        '<span class="preset-title">' + esc(p.title) + '</span>' +
        '<span class="preset-size">' + esc(p.recommended_usb_size) + '</span>';
      btn.addEventListener('click', function () {
        selectedPreset = p.slug;
        renderPresets();
      });
      presetGrid.appendChild(btn);
    });

    const active = presets.find(function (x) { return x.slug === selectedPreset; });
    if (active) {
      presetDetail.innerHTML =
        '<div class="detail-row"><strong>Persona base: </strong><span>' + esc(active.default_persona) + '</span></div>' +
        '<div class="detail-row"><strong>Docs sugeridos: </strong><span>' + esc((active.docs || []).join(' · ')) + '</span></div>' +
        '<div class="detail-row"><strong>Modelos sugeridos: </strong><span>' + esc((active.models || []).join(' · ')) + '</span></div>' +
        '<div class="detail-row"><strong>Mapas PMTiles: </strong><span>' + esc((active.maps || []).join(' · ')) + '</span></div>' +
        '<div class="detail-row"><strong>Enciclopedias ZIM: </strong><span>' + esc((active.zims || []).join(' · ')) + '</span></div>';
    }
  }

  function renderVolumes() {
    volumesGrid.innerHTML = '';
    if (!volumes.length) {
      volumesGrid.innerHTML = '<div class="card">No se detectaron unidades extraíbles automáticamente. Ingresá una ruta manual abajo.</div>';
      return;
    }

    const currentDest = destInput.value.trim();
    volumes.forEach(function (vol) {
      const sep = vol.path.endsWith('\\') || vol.path.endsWith('/') ? '' : '/';
      const suggested = vol.path + sep + 'ark-ai';
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'volume-card' + (currentDest === suggested ? ' selected' : '');
      btn.innerHTML =
        '<span class="volume-badge' + (vol.is_system ? ' sys' : '') + '">' +
        (vol.is_system ? 'Sistema' : 'Unidad detectada') + '</span>' +
        '<strong>' + esc(vol.label) + '</strong>' +
        '<span><code>' + esc(suggested) + '</code></span>';
      btn.addEventListener('click', function () {
        destInput.value = suggested;
        renderVolumes();
      });
      volumesGrid.appendChild(btn);
    });
  }

  function renderSummary() {
    const docsCount = parseLines(docsInput.value).length;
    const mapsCount = parseLines(mapsInput.value).length;
    const zimCount = parseLines(zimInput.value).length;
    const dest = destInput.value.trim() || '(sin definir)';
    summaryBar.innerHTML =
      '<div class="summary-item"><strong>Perfil:</strong><code>' + esc(selectedPreset) + '</code></div>' +
      '<div class="summary-item"><strong>Docs:</strong>' + docsCount + '</div>' +
      '<div class="summary-item"><strong>Mapas:</strong>' + mapsCount + '</div>' +
      '<div class="summary-item"><strong>ZIM:</strong>' + zimCount + '</div>' +
      '<div class="summary-item"><strong>Destino:</strong><code>' + esc(dest) + '</code></div>';
  }

  function renderJob(snap) {
    if (!snap) return;
    progressStepsEl.innerHTML = '';
    (snap.steps || []).forEach(function (s) {
      const row = document.createElement('div');
      row.className = 'prog-row';
      row.innerHTML =
        '<span>' + esc(s.label) + '</span>' +
        '<span class="prog-status ' + esc(s.status) + '">' + esc(s.detail || s.status) + '</span>';
      progressStepsEl.appendChild(row);
    });

    buildLogsEl.textContent = (snap.logs && snap.logs.length)
      ? snap.logs.join('\n')
      : 'Esperando inicio...';

    if (snap.state === 'running') {
      startBuildBtn.disabled = true;
      errorBanner.classList.add('hidden');
      successBanner.classList.add('hidden');
      closeDoneBtn.classList.add('hidden');
    } else if (snap.state === 'done') {
      startBuildBtn.disabled = false;
      errorBanner.classList.add('hidden');
      successBanner.textContent =
        'USB creado y verificado: ' + (snap.verified_files || 0) +
        ' archivo(s) íntegros en CHECKSUMS.sha256 (' + (snap.checksums_path || '') + ').';
      successBanner.classList.remove('hidden');
      closeDoneBtn.classList.remove('hidden');
      stopPolling();
    } else if (snap.state === 'error') {
      startBuildBtn.disabled = false;
      successBanner.classList.add('hidden');
      errorBanner.textContent = snap.error || 'Ocurrió un error al construir la unidad USB.';
      errorBanner.classList.remove('hidden');
      stopPolling();
    }
  }

  function stopPolling() {
    if (pollTimer !== null) {
      clearInterval(pollTimer);
      pollTimer = null;
    }
  }

  async function pollJob() {
    try {
      const res = await fetch('/api/wizard/job');
      if (res.ok) {
        renderJob(await res.json());
      }
    } catch (_) {
      stopPolling();
    }
  }

  async function loadPresets() {
    const res = await fetch('/api/wizard/presets');
    if (!res.ok) return;
    const data = await res.json();
    presets = Array.isArray(data.presets) ? data.presets : [];
    renderPresets();
  }

  async function loadVolumes() {
    const res = await fetch('/api/wizard/volumes');
    if (!res.ok) return;
    const data = await res.json();
    volumes = Array.isArray(data.volumes) ? data.volumes : [];
    if (!launcherInput.value.trim() && data.default_launcher_path) {
      launcherInput.value = data.default_launcher_path;
    }
    renderVolumes();
  }

  async function startBuild() {
    errorBanner.classList.add('hidden');
    successBanner.classList.add('hidden');

    const payload = {
      preset: selectedPreset,
      dest_dir: destInput.value.trim(),
      launcher_path: launcherInput.value.trim() || null,
      docs_paths: parseLines(docsInput.value),
      maps_paths: parseLines(mapsInput.value),
      zim_paths: parseLines(zimInput.value),
      model_path: modelInput.value.trim() || null,
      engine_path: engineInput.value.trim() || null,
      engine_backend: backendSelect.value
    };

    if (!payload.dest_dir) {
      errorBanner.textContent = 'Indicá primero una unidad o carpeta destino en el paso 3.';
      errorBanner.classList.remove('hidden');
      return;
    }

    startBuildBtn.disabled = true;
    try {
      const res = await fetch('/api/wizard/build', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(payload)
      });
      const data = await res.json().catch(function () { return {}; });
      if (!res.ok) {
        startBuildBtn.disabled = false;
        errorBanner.textContent = data.error || ('Error HTTP ' + res.status);
        errorBanner.classList.remove('hidden');
        return;
      }
      renderJob(data);
      stopPolling();
      pollTimer = setInterval(pollJob, 400);
    } catch (err) {
      startBuildBtn.disabled = false;
      errorBanner.textContent = 'Error de conexión local: ' + err.message;
      errorBanner.classList.remove('hidden');
    }
  }

  async function shutdownWizard() {
    stopPolling();
    try {
      await fetch('/api/wizard/shutdown', { method: 'POST' });
    } catch (_) {
      // Cerrado esperado
    }
    document.body.innerHTML =
      '<div style="min-height:100vh;display:flex;align-items:center;justify-content:center;color:#a1a1aa;font-family:system-ui,sans-serif;text-align:center;padding:24px;">' +
      '<div><h2 style="color:#f4f4f5;margin:0 0 6px;">Asistente cerrado</h2><p style="margin:0;">Podés cerrar esta pestaña del navegador.</p></div></div>';
  }

  // Permitir drag-and-drop de archivos como referencia rápida en textareas
  [docsInput, mapsInput, zimInput].forEach(function (el) {
    el.addEventListener('dragover', function (ev) { ev.preventDefault(); });
    el.addEventListener('drop', function (ev) {
      if (!ev.dataTransfer || !ev.dataTransfer.files || !ev.dataTransfer.files.length) return;
      ev.preventDefault();
      const existing = parseLines(el.value);
      Array.from(ev.dataTransfer.files).forEach(function (f) {
        const entry = f.path || f.name;
        if (entry && existing.indexOf(entry) === -1) existing.push(entry);
      });
      el.value = existing.join('\n');
    });
  });

  stepPills.forEach(function (btn) {
    btn.addEventListener('click', function () {
      goToStep(Number(btn.getAttribute('data-step')));
    });
  });
  prevBtn.addEventListener('click', function () { goToStep(currentStep - 1); });
  nextBtn.addEventListener('click', function () { goToStep(currentStep + 1); });
  refreshVolumesBtn.addEventListener('click', loadVolumes);
  startBuildBtn.addEventListener('click', startBuild);
  closeDoneBtn.addEventListener('click', shutdownWizard);
  shutdownTopBtn.addEventListener('click', shutdownWizard);

  loadPresets();
  loadVolumes();
  pollJob();
})();
