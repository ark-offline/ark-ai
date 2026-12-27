(function () {
  'use strict';

  const I18N = {
    en: {
      'doc.title': 'Ark USB Builder · Local Wizard',
      'brand.sub': 'Local wizard · 0 % external network',
      'common.closeWizard': 'Close wizard',
      'common.back': 'Back',
      'common.next': 'Next',
      'step.1': 'Profile',
      'step.2': 'Content',
      'step.3': 'USB Target',
      'step.4': 'Build',
      'step.counter': 'Step {cur} of 4',
      's1.title': 'Choose your Ark USB profile',
      's1.lead': 'Each profile scaffolds a clean directory layout and suggests models, manuals, maps, and encyclopedias with zero automatic downloads.',
      's1.persona': 'Default persona: ',
      's1.docs': 'Suggested docs: ',
      's1.models': 'Suggested models: ',
      's1.maps': 'PMTiles maps: ',
      's1.zims': 'ZIM encyclopedias: ',
      's2.title': 'Add your local content',
      's2.lead': 'Enter local file or folder paths (one per line). You can also drop files onto each box as a quick reference.',
      's2.docs': 'Documents to index (.pdf, .md, .txt)',
      's2.maps': 'Offline maps (.pmtiles optional)',
      's2.zim': 'Encyclopedias (.zim optional)',
      's2.model': 'Quantized model (.gguf optional)',
      's2.engine': 'Local engine (llama-server optional)',
      's2.backend': 'Engine backend',
      's2.launcher': 'launcher binary (auto-detected if next to builder)',
      's3.title': 'Select target USB drive',
      's3.lead': 'Pick a mounted drive in 1 click or enter a folder path manually.',
      's3.rescan': 'Rescan',
      's3.destLabel': 'Exact output path',
      's3.noVolumes': 'No removable drives were detected automatically. Enter a manual path below.',
      's3.systemBadge': 'System',
      's3.driveBadge': 'Detected drive',
      's4.title': 'Build and verify',
      's4.lead': 'Runs init -> copy content -> pack -> verify in the background and generates CHECKSUMS.sha256.',
      's4.create': 'Create Ark USB',
      's4.logHead': 'Live build log',
      's4.waiting': 'Waiting to start...',
      's4.sumProfile': 'Profile:',
      's4.sumDocs': 'Docs:',
      's4.sumMaps': 'Maps:',
      's4.sumZim': 'ZIM:',
      's4.sumDest': 'Target:',
      's4.unset': '(unset)',
      's4.needDest': 'Select a target drive or folder in step 3 first.',
      's4.doneMsg': 'USB created and verified: {count} file(s) intact in CHECKSUMS.sha256 ({path}).',
      's4.errGeneric': 'An error occurred while building the USB drive.',
      'closed.title': 'Wizard closed',
      'closed.sub': 'You can close this browser tab now.'
    },
    es: {
      'doc.title': 'Ark USB Builder · Asistente Local',
      'brand.sub': 'Asistente local · 0 % red externa',
      'common.closeWizard': 'Cerrar asistente',
      'common.back': 'Atrás',
      'common.next': 'Siguiente',
      'step.1': 'Perfil',
      'step.2': 'Contenido',
      'step.3': 'Destino USB',
      'step.4': 'Construir',
      'step.counter': 'Paso {cur} de 4',
      's1.title': 'Elegí el perfil de tu unidad Ark',
      's1.lead': 'Cada perfil prepara una estructura limpia y recomienda modelos, documentos, mapas y enciclopedias sin descargas automáticas.',
      's1.persona': 'Persona base: ',
      's1.docs': 'Docs sugeridos: ',
      's1.models': 'Modelos sugeridos: ',
      's1.maps': 'Mapas PMTiles: ',
      's1.zims': 'Enciclopedias ZIM: ',
      's2.title': 'Agregá tu contenido local',
      's2.lead': 'Indicá rutas locales de archivos o carpetas (una por línea). También podés soltar archivos sobre cada campo para agregar su nombre como referencia rápida.',
      's2.docs': 'Documentos para indexar (.pdf, .md, .txt)',
      's2.maps': 'Mapas offline (.pmtiles opcional)',
      's2.zim': 'Enciclopedias (.zim opcional)',
      's2.model': 'Modelo cuantizado (.gguf opcional)',
      's2.engine': 'Motor local (llama-server opcional)',
      's2.backend': 'Backend del motor',
      's2.launcher': 'Binario launcher (autodetectado si está junto al builder)',
      's3.title': 'Seleccioná la unidad USB destino',
      's3.lead': 'Elegí una unidad montada en 1 clic o escribí una carpeta manual.',
      's3.rescan': 'Reescanear',
      's3.destLabel': 'Ruta de salida exacta',
      's3.noVolumes': 'No se detectaron unidades extraíbles automáticamente. Ingresá una ruta manual abajo.',
      's3.systemBadge': 'Sistema',
      's3.driveBadge': 'Unidad detectada',
      's4.title': 'Construir y verificar',
      's4.lead': 'Se ejecutará init -> copia de contenido -> pack -> verify en segundo plano generando CHECKSUMS.sha256.',
      's4.create': 'Crear USB Ark',
      's4.logHead': 'Registro en tiempo real',
      's4.waiting': 'Esperando inicio...',
      's4.sumProfile': 'Perfil:',
      's4.sumDocs': 'Docs:',
      's4.sumMaps': 'Mapas:',
      's4.sumZim': 'ZIM:',
      's4.sumDest': 'Destino:',
      's4.unset': '(sin definir)',
      's4.needDest': 'Indicá primero una unidad o carpeta destino en el paso 3.',
      's4.doneMsg': 'USB creado y verificado: {count} archivo(s) íntegros en CHECKSUMS.sha256 ({path}).',
      's4.errGeneric': 'Ocurrió un error al construir la unidad USB.',
      'closed.title': 'Asistente cerrado',
      'closed.sub': 'Podés cerrar esta pestaña del navegador.'
    }
  };

  let currentLang = 'en';
  let currentStep = 1;
  let presets = [];
  let selectedPreset = 'survival';
  let volumes = [];
  let pollTimer = null;

  const brandSub = document.getElementById('brand-sub');
  const langEnBtn = document.getElementById('lang-en-btn');
  const langEsBtn = document.getElementById('lang-es-btn');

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

  function t(key, vars) {
    const dict = I18N[currentLang] || I18N.en;
    let out = dict[key] !== undefined ? dict[key] : (I18N.en[key] || key);
    if (vars) {
      Object.keys(vars).forEach(function (k) {
        out = out.replace('{' + k + '}', String(vars[k]));
      });
    }
    return out;
  }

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

  function applyLang(lang) {
    currentLang = lang === 'es' ? 'es' : 'en';
    document.documentElement.lang = currentLang;
    document.title = t('doc.title');
    brandSub.textContent = t('brand.sub');
    shutdownTopBtn.textContent = t('common.closeWizard');
    langEnBtn.classList.toggle('active', currentLang === 'en');
    langEsBtn.classList.toggle('active', currentLang === 'es');

    document.querySelectorAll('[data-i18n]').forEach(function (el) {
      const k = el.getAttribute('data-i18n');
      if (k) el.textContent = t(k);
    });
    stepCounter.textContent = t('step.counter', { cur: currentStep });
    renderPresets();
    renderVolumes();
    renderSummary();
    if (buildLogsEl.textContent === 'Waiting to start...' || buildLogsEl.textContent === 'Esperando inicio...') {
      buildLogsEl.textContent = t('s4.waiting');
    }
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
    stepCounter.textContent = t('step.counter', { cur: currentStep });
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
        '<div class="detail-row"><strong>' + esc(t('s1.persona')) + '</strong><span>' + esc(active.default_persona) + '</span></div>' +
        '<div class="detail-row"><strong>' + esc(t('s1.docs')) + '</strong><span>' + esc((active.docs || []).join(' · ')) + '</span></div>' +
        '<div class="detail-row"><strong>' + esc(t('s1.models')) + '</strong><span>' + esc((active.models || []).join(' · ')) + '</span></div>' +
        '<div class="detail-row"><strong>' + esc(t('s1.maps')) + '</strong><span>' + esc((active.maps || []).join(' · ')) + '</span></div>' +
        '<div class="detail-row"><strong>' + esc(t('s1.zims')) + '</strong><span>' + esc((active.zims || []).join(' · ')) + '</span></div>';
    }
  }

  function renderVolumes() {
    volumesGrid.innerHTML = '';
    if (!volumes.length) {
      volumesGrid.innerHTML = '<div class="card">' + esc(t('s3.noVolumes')) + '</div>';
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
        esc(vol.is_system ? t('s3.systemBadge') : t('s3.driveBadge')) + '</span>' +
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
    const dest = destInput.value.trim() || t('s4.unset');
    summaryBar.innerHTML =
      '<div class="summary-item"><strong>' + esc(t('s4.sumProfile')) + '</strong><code>' + esc(selectedPreset) + '</code></div>' +
      '<div class="summary-item"><strong>' + esc(t('s4.sumDocs')) + '</strong>' + docsCount + '</div>' +
      '<div class="summary-item"><strong>' + esc(t('s4.sumMaps')) + '</strong>' + mapsCount + '</div>' +
      '<div class="summary-item"><strong>' + esc(t('s4.sumZim')) + '</strong>' + zimCount + '</div>' +
      '<div class="summary-item"><strong>' + esc(t('s4.sumDest')) + '</strong><code>' + esc(dest) + '</code></div>';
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
      : t('s4.waiting');

    if (snap.state === 'running') {
      startBuildBtn.disabled = true;
      errorBanner.classList.add('hidden');
      successBanner.classList.add('hidden');
      closeDoneBtn.classList.add('hidden');
    } else if (snap.state === 'done') {
      startBuildBtn.disabled = false;
      errorBanner.classList.add('hidden');
      successBanner.textContent = t('s4.doneMsg', {
        count: snap.verified_files || 0,
        path: snap.checksums_path || ''
      });
      successBanner.classList.remove('hidden');
      closeDoneBtn.classList.remove('hidden');
      stopPolling();
    } else if (snap.state === 'error') {
      startBuildBtn.disabled = false;
      successBanner.classList.add('hidden');
      errorBanner.textContent = snap.error || t('s4.errGeneric');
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
      errorBanner.textContent = t('s4.needDest');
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
        errorBanner.textContent = data.error || ('HTTP ' + res.status);
        errorBanner.classList.remove('hidden');
        return;
      }
      renderJob(data);
      stopPolling();
      pollTimer = setInterval(pollJob, 400);
    } catch (err) {
      startBuildBtn.disabled = false;
      errorBanner.textContent = err.message;
      errorBanner.classList.remove('hidden');
    }
  }

  async function shutdownWizard() {
    stopPolling();
    try {
      await fetch('/api/wizard/shutdown', { method: 'POST' });
    } catch (_) {
      // Expected on shutdown
    }
    document.body.innerHTML =
      '<div style="min-height:100vh;display:flex;align-items:center;justify-content:center;color:#a1a1aa;font-family:system-ui,sans-serif;text-align:center;padding:24px;">' +
      '<div><h2 style="color:#f4f4f5;margin:0 0 6px;">' + esc(t('closed.title')) + '</h2><p style="margin:0;">' + esc(t('closed.sub')) + '</p></div></div>';
  }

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

  langEnBtn.addEventListener('click', function () { applyLang('en'); });
  langEsBtn.addEventListener('click', function () { applyLang('es'); });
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

  applyLang('en');
  loadPresets();
  loadVolumes();
  pollJob();
})();
