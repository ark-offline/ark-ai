(function () {
  'use strict';

  const CONVERSATIONS_KEY = 'ark_ai_conversations_v2';
  const MAX_CONVERSATIONS = 40;
  const MAX_IMAGE_DATA_URL_BYTES = 5 * 1024 * 1024;
  const MAX_SESSION_DOC_BYTES = 25 * 1024 * 1024;
  const ALLOWED_PROFILES = ['strict_rag', 'code_engineer', 'field_medical', 'free_technical'];

  let conversations = [];
  let activeConversationId = null;
  let activeMessages = []; // { role, content, sources, imageDataUrl, isError }
  let activeAbortController = null;
  let pendingImageDataUrl = null;
  let pendingImageName = '';
  let sessionDocs = [];
  let currentIdeAgent = 'cline';
  let currentView = 'chat';
  let userSelectedView = false;
  let initialStatusChecked = false;
  let kiwixLoaded = false;
  let lastStatusData = null;
  let lastTelemetryData = null;
  let lastLanData = null;

  const appShell = document.getElementById('app-shell');
  const sidebarBackdrop = document.getElementById('sidebar-backdrop');
  const sidebarToggleBtn = document.getElementById('sidebar-toggle-btn');
  const newChatBtn = document.getElementById('new-chat-btn');
  const clearHistoryBtn = document.getElementById('clear-history-btn');
  const historyListEl = document.getElementById('history-list');

  const segChatBtn = document.getElementById('seg-chat');
  const segSearchBtn = document.getElementById('seg-search');
  const segKiwixBtn = document.getElementById('seg-kiwix');

  const viewChat = document.getElementById('view-chat');
  const viewSearch = document.getElementById('view-search');
  const viewKiwix = document.getElementById('view-kiwix');

  const modelPicker = document.getElementById('model-picker');
  const modelPickerBtn = document.getElementById('model-picker-btn');
  const modelPickerName = document.getElementById('model-picker-name');
  const modelPickerEngine = document.getElementById('model-picker-engine');
  const modelDropdown = document.getElementById('model-dropdown');

  const openAgentsBtn = document.getElementById('open-agents-btn');
  const exportMdBtn = document.getElementById('export-md-btn');
  const lanShareBtn = document.getElementById('lan-share-btn');

  const hwStatusPill = document.getElementById('hw-status-pill');
  const hwStatusDot = document.getElementById('hw-status-dot');
  const hwStatusLabel = document.getElementById('hw-status-label');

  const chatScroll = document.getElementById('chat-scroll');
  const statusBanner = document.getElementById('status-banner');
  const welcomeState = document.getElementById('welcome-state');
  const messagesEl = document.getElementById('messages');

  const chatForm = document.getElementById('chat-form');
  const promptInput = document.getElementById('prompt-input');
  const attachDocBtn = document.getElementById('attach-doc-btn');
  const sessionDocInput = document.getElementById('session-doc-input');
  const sessionDocsBar = document.getElementById('session-docs-bar');
  const sessionDocsChips = document.getElementById('session-docs-chips');
  const clearSessionDocsBtn = document.getElementById('clear-session-docs-btn');
  const attachImageBtn = document.getElementById('attach-image-btn');
  const imageFileInput = document.getElementById('image-file-input');
  const imagePreviewBar = document.getElementById('image-preview-bar');
  const imagePreviewThumb = document.getElementById('image-preview-thumb');
  const imagePreviewName = document.getElementById('image-preview-name');
  const removeImageBtn = document.getElementById('remove-image-btn');
  const promptProfileSelect = document.getElementById('prompt-profile-select');
  const useRagCheckbox = document.getElementById('use-rag-checkbox');
  const sendBtn = document.getElementById('send-btn');
  const stopBtn = document.getElementById('stop-btn');

  const searchForm = document.getElementById('search-form');
  const searchInput = document.getElementById('search-input');
  const searchModeSelect = document.getElementById('search-mode');
  const searchLimitSelect = document.getElementById('search-limit');
  const searchBtn = document.getElementById('search-btn');
  const searchResultsEl = document.getElementById('search-results');

  const kiwixIframe = document.getElementById('kiwix-iframe');
  const kiwixFilesLabel = document.getElementById('kiwix-files-label');
  const kiwixReloadBtn = document.getElementById('kiwix-reload-btn');

  const systemModal = document.getElementById('system-modal');
  const systemModalClose = document.getElementById('system-modal-close');
  const systemRefreshBtn = document.getElementById('system-refresh-btn');
  const openLanFromSysBtn = document.getElementById('open-lan-from-sys-btn');
  const sysDiagnosticNote = document.getElementById('sys-diagnostic-note');
  const runBenchmarkBtn = document.getElementById('run-benchmark-btn');
  const benchUsbSpeedEl = document.getElementById('bench-usb-speed');
  const benchUsbDetailEl = document.getElementById('bench-usb-detail');
  const benchRagLatencyEl = document.getElementById('bench-rag-latency');
  const benchRagDetailEl = document.getElementById('bench-rag-detail');
  const agentsPanelEl = document.getElementById('agents-panel');
  const ideBaseUrlEl = document.getElementById('ide-base-url');
  const copyBaseUrlBtn = document.getElementById('copy-base-url-btn');
  const ideSnippetTitleEl = document.getElementById('ide-snippet-title');
  const ideSnippetCodeEl = document.getElementById('ide-snippet-code');
  const copyIdeSnippetBtn = document.getElementById('copy-ide-snippet-btn');

  const lanModal = document.getElementById('lan-modal');
  const lanModalClose = document.getElementById('lan-modal-close');
  const lanQrContainer = document.getElementById('lan-qr-container');
  const lanUrlText = document.getElementById('lan-url-text');
  const lanPinText = document.getElementById('lan-pin-text');
  const lanPinNote = document.getElementById('lan-pin-note');

  const pinOverlay = document.getElementById('pin-auth-overlay');
  const pinAuthForm = document.getElementById('pin-auth-form');
  const pinInput = document.getElementById('pin-input');
  const pinSubmitBtn = document.getElementById('pin-submit-btn');
  const pinErrorMsg = document.getElementById('pin-error-msg');

  function escapeHtml(text) {
    return String(text)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function isMobileViewport() {
    return window.matchMedia('(max-width: 820px)').matches;
  }

  function closeMobileSidebar() {
    appShell.classList.remove('mobile-sidebar-open');
    sidebarBackdrop.classList.add('hidden');
  }

  function toggleSidebar() {
    if (isMobileViewport()) {
      const opening = !appShell.classList.contains('mobile-sidebar-open');
      appShell.classList.toggle('mobile-sidebar-open', opening);
      sidebarBackdrop.classList.toggle('hidden', !opening);
    } else {
      appShell.classList.toggle('sidebar-collapsed');
    }
  }

  function switchView(viewName, isManual) {
    if (isManual) {
      userSelectedView = true;
    }
    currentView = viewName;

    [
      { btn: segChatBtn, pane: viewChat, name: 'chat' },
      { btn: segSearchBtn, pane: viewSearch, name: 'search' },
      { btn: segKiwixBtn, pane: viewKiwix, name: 'kiwix' }
    ].forEach(function (item) {
      const active = item.name === viewName;
      item.btn.classList.toggle('active', active);
      item.btn.setAttribute('aria-selected', active ? 'true' : 'false');
      item.pane.classList.toggle('active', active);
    });

    if (viewName === 'kiwix' && !kiwixLoaded) {
      kiwixIframe.src = '/api/kiwix/';
      kiwixLoaded = true;
    }
    if (viewName === 'search') {
      setTimeout(function () { searchInput.focus(); }, 40);
    }
    if (isMobileViewport()) {
      closeMobileSidebar();
    }
    updateExportButtonVisibility();
  }

  function isSessionSource(src) {
    const rel = String(src.rel_path || '');
    const cite = String(src.citation || '');
    return rel.indexOf('session/') === 0 || cite.indexOf('[Sesión]') === 0;
  }

  function buildDocUrl(src) {
    const rel = String(src.rel_path || '');
    const pageNum = typeof src.page_number === 'number' && src.page_number > 0 ? src.page_number : 1;
    const isPdf = rel.toLowerCase().endsWith('.pdf');
    if (rel.indexOf('session/') === 0) {
      const nameOnly = rel.slice('session/'.length);
      return '/api/session/docs/' + encodeURIComponent(nameOnly) + (isPdf ? ('#page=' + pageNum) : '');
    }
    const encodedPath = rel
      .split('/')
      .filter(Boolean)
      .map(encodeURIComponent)
      .join('/');
    return '/api/docs/' + encodedPath + (isPdf ? ('#page=' + pageNum) : '');
  }

  function copyToClipboard(text, buttonEl) {
    const finish = function (ok) {
      if (!buttonEl) return;
      const prev = buttonEl.textContent;
      buttonEl.textContent = ok ? 'Copiado' : 'Error';
      setTimeout(function () { buttonEl.textContent = prev; }, 1400);
    };

    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(
        function () { finish(true); },
        function () { finish(fallbackCopy(text)); }
      );
    } else {
      finish(fallbackCopy(text));
    }
  }

  function fallbackCopy(text) {
    try {
      const ta = document.createElement('textarea');
      ta.value = text;
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand('copy');
      document.body.removeChild(ta);
      return ok;
    } catch (_) {
      return false;
    }
  }

  // Renderizador Markdown ligero 100 % offline y seguro contra XSS
  function renderInlineMarkdown(raw) {
    const codeTokens = [];
    const withPlaceholders = String(raw).replace(/`([^`\n]+)`/g, function (_, code) {
      const idx = codeTokens.length;
      codeTokens.push('<code class="inline-code">' + escapeHtml(code) + '</code>');
      return '\u0000CODE' + idx + '\u0000';
    });

    let html = escapeHtml(withPlaceholders);
    html = html.replace(/\*\*([^*\n]+)\*\*/g, '<strong>$1</strong>');
    html = html.replace(/\*([^*\n]+)\*/g, '<em>$1</em>');
    html = html.replace(/\u0000CODE(\d+)\u0000/g, function (_, i) {
      return codeTokens[Number(i)] || '';
    });
    return html;
  }

  function renderMarkdownBlocks(rawText) {
    const lines = String(rawText || '').replace(/\r\n/g, '\n').split('\n');
    const out = [];
    let i = 0;

    while (i < lines.length) {
      const line = lines[i];

      // Bloque de código cercado
      const fenceMatch = line.match(/^```([A-Za-z0-9_+-]*)\s*$/);
      if (fenceMatch) {
        const lang = fenceMatch[1] || 'texto';
        const codeLines = [];
        i++;
        while (i < lines.length && !/^```\s*$/.test(lines[i])) {
          codeLines.push(lines[i]);
          i++;
        }
        if (i < lines.length) i++;
        const rawCode = codeLines.join('\n');
        out.push(
          '<div class="code-block">' +
            '<div class="code-block-header">' +
              '<span>' + escapeHtml(lang) + '</span>' +
              '<button type="button" class="code-copy-btn">Copiar</button>' +
            '</div>' +
            '<pre><code>' + escapeHtml(rawCode) + '</code></pre>' +
          '</div>'
        );
        continue;
      }

      if (!line.trim()) {
        i++;
        continue;
      }

      // Encabezados
      const hMatch = line.match(/^(#{1,3})\s+(.+)$/);
      if (hMatch) {
        const lvl = hMatch[1].length;
        out.push('<h' + lvl + '>' + renderInlineMarkdown(hMatch[2]) + '</h' + lvl + '>');
        i++;
        continue;
      }

      // Cita
      if (/^>\s?/.test(line)) {
        const qLines = [];
        while (i < lines.length && /^>\s?/.test(lines[i])) {
          qLines.push(lines[i].replace(/^>\s?/, ''));
          i++;
        }
        out.push('<blockquote>' + qLines.map(renderInlineMarkdown).join('<br>') + '</blockquote>');
        continue;
      }

      // Tabla Markdown
      if (
        line.indexOf('|') !== -1 &&
        i + 1 < lines.length &&
        /^\s*\|?[\s:-]+\|[\s|:-]*$/.test(lines[i + 1])
      ) {
        const parseRow = function (rowStr) {
          let trimmed = rowStr.trim();
          if (trimmed.startsWith('|')) trimmed = trimmed.slice(1);
          if (trimmed.endsWith('|')) trimmed = trimmed.slice(0, -1);
          return trimmed.split('|').map(function (c) { return c.trim(); });
        };
        const headers = parseRow(line);
        i += 2;
        const rows = [];
        while (i < lines.length && lines[i].indexOf('|') !== -1 && lines[i].trim() !== '') {
          rows.push(parseRow(lines[i]));
          i++;
        }
        let tableHtml = '<div class="md-table-wrap"><table><thead><tr>';
        headers.forEach(function (h) { tableHtml += '<th>' + renderInlineMarkdown(h) + '</th>'; });
        tableHtml += '</tr></thead><tbody>';
        rows.forEach(function (r) {
          tableHtml += '<tr>';
          headers.forEach(function (_, idx) {
            tableHtml += '<td>' + renderInlineMarkdown(r[idx] || '') + '</td>';
          });
          tableHtml += '</tr>';
        });
        tableHtml += '</tbody></table></div>';
        out.push(tableHtml);
        continue;
      }

      // Lista desordenada
      if (/^\s*[-*]\s+/.test(line)) {
        const items = [];
        while (i < lines.length && /^\s*[-*]\s+/.test(lines[i])) {
          items.push('<li>' + renderInlineMarkdown(lines[i].replace(/^\s*[-*]\s+/, '')) + '</li>');
          i++;
        }
        out.push('<ul>' + items.join('') + '</ul>');
        continue;
      }

      // Lista ordenada
      if (/^\s*\d+\.\s+/.test(line)) {
        const items = [];
        while (i < lines.length && /^\s*\d+\.\s+/.test(lines[i])) {
          items.push('<li>' + renderInlineMarkdown(lines[i].replace(/^\s*\d+\.\s+/, '')) + '</li>');
          i++;
        }
        out.push('<ol>' + items.join('') + '</ol>');
        continue;
      }

      // Párrafo
      const pLines = [];
      while (
        i < lines.length &&
        lines[i].trim() !== '' &&
        !/^```/.test(lines[i]) &&
        !/^#{1,3}\s+/.test(lines[i]) &&
        !/^>\s?/.test(lines[i]) &&
        !/^\s*[-*]\s+/.test(lines[i]) &&
        !/^\s*\d+\.\s+/.test(lines[i])
      ) {
        pLines.push(lines[i]);
        i++;
      }
      out.push('<p>' + pLines.map(renderInlineMarkdown).join('<br>') + '</p>');
    }

    return out.join('');
  }

  function renderMarkdownInto(container, rawText) {
    container.innerHTML = renderMarkdownBlocks(rawText);
    const copyBtns = container.querySelectorAll('.code-copy-btn');
    copyBtns.forEach(function (btn) {
      btn.addEventListener('click', function () {
        const block = btn.closest('.code-block');
        const codeEl = block ? block.querySelector('pre code') : null;
        if (codeEl) {
          copyToClipboard(codeEl.textContent || '', btn);
        }
      });
    });
  }

  // Historial de conversaciones (localStorage)
  function loadConversationsFromStorage() {
    try {
      const raw = window.localStorage.getItem(CONVERSATIONS_KEY);
      if (!raw) return;
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed)) {
        conversations = parsed.filter(function (c) {
          return c && typeof c.id === 'string' && Array.isArray(c.messages);
        });
      }
    } catch (_) {
      conversations = [];
    }
  }

  function saveConversationsToStorage() {
    try {
      const serializable = conversations.slice(0, MAX_CONVERSATIONS).map(function (c) {
        return {
          id: c.id,
          title: c.title,
          updatedAt: c.updatedAt,
          profile: c.profile,
          useRag: c.useRag,
          messages: c.messages.map(function (m) {
            return {
              role: m.role,
              content: m.content,
              sources: m.sources || null,
              hasImage: Boolean(m.imageDataUrl || m.hasImage),
              isError: Boolean(m.isError)
            };
          })
        };
      });
      window.localStorage.setItem(CONVERSATIONS_KEY, JSON.stringify(serializable));
    } catch (_) {
      // Silencioso en entornos con cuota restringida o incógnito
    }
  }

  function upsertCurrentConversation() {
    if (activeMessages.length === 0) return;

    const firstUserMsg = activeMessages.find(function (m) { return m.role === 'user'; });
    const rawTitle = firstUserMsg ? firstUserMsg.content : 'Nueva consulta';
    const title = rawTitle.replace(/\s+/g, ' ').trim().slice(0, 48) || 'Consulta local';

    if (!activeConversationId) {
      activeConversationId = 'conv_' + Date.now() + '_' + Math.random().toString(36).slice(2, 7);
    }

    const existingIdx = conversations.findIndex(function (c) { return c.id === activeConversationId; });
    const record = {
      id: activeConversationId,
      title: title,
      updatedAt: Date.now(),
      profile: promptProfileSelect.value,
      useRag: useRagCheckbox.checked,
      messages: activeMessages.slice()
    };

    if (existingIdx !== -1) {
      conversations.splice(existingIdx, 1);
    }
    conversations.unshift(record);
    if (conversations.length > MAX_CONVERSATIONS) {
      conversations.length = MAX_CONVERSATIONS;
    }

    saveConversationsToStorage();
    renderHistorySidebar();
    updateExportButtonVisibility();
  }

  function renderHistorySidebar() {
    historyListEl.innerHTML = '';
    clearHistoryBtn.classList.toggle('hidden', conversations.length === 0);

    if (conversations.length === 0) {
      historyListEl.innerHTML = '<div class="history-empty">Sin conversaciones guardadas</div>';
      return;
    }

    conversations.forEach(function (conv) {
      const row = document.createElement('div');
      row.className = 'history-item' + (conv.id === activeConversationId ? ' active' : '');

      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'history-item-btn';
      btn.textContent = conv.title;
      btn.title = conv.title;
      btn.addEventListener('click', function () {
        loadConversation(conv.id);
      });

      const delBtn = document.createElement('button');
      delBtn.type = 'button';
      delBtn.className = 'history-del-btn';
      delBtn.textContent = '×';
      delBtn.title = 'Eliminar conversación';
      delBtn.addEventListener('click', function (ev) {
        ev.stopPropagation();
        deleteConversation(conv.id);
      });

      row.appendChild(btn);
      row.appendChild(delBtn);
      historyListEl.appendChild(row);
    });
  }

  function loadConversation(convId) {
    const found = conversations.find(function (c) { return c.id === convId; });
    if (!found) return;
    if (activeAbortController) {
      activeAbortController.abort();
    }

    activeConversationId = found.id;
    activeMessages = found.messages.map(function (m) {
      return {
        role: m.role,
        content: m.content,
        sources: m.sources || null,
        imageDataUrl: m.imageDataUrl || null,
        hasImage: Boolean(m.hasImage),
        isError: Boolean(m.isError)
      };
    });

    if (ALLOWED_PROFILES.indexOf(found.profile) !== -1) {
      promptProfileSelect.value = found.profile;
    }
    if (typeof found.useRag === 'boolean') {
      useRagCheckbox.checked = found.useRag;
    }

    renderConversationMessages();
    renderHistorySidebar();
    switchView('chat', true);
  }

  function deleteConversation(convId) {
    conversations = conversations.filter(function (c) { return c.id !== convId; });
    saveConversationsToStorage();
    if (activeConversationId === convId) {
      startNewConversation();
    } else {
      renderHistorySidebar();
    }
  }

  function startNewConversation() {
    if (activeAbortController) {
      activeAbortController.abort();
    }
    activeConversationId = null;
    activeMessages = [];
    clearPendingImage();
    renderConversationMessages();
    renderHistorySidebar();
    updateExportButtonVisibility();
    switchView('chat', true);
    setTimeout(function () { promptInput.focus(); }, 30);
  }

  function updateExportButtonVisibility() {
    const show = currentView === 'chat' && activeMessages.length > 0;
    exportMdBtn.classList.toggle('hidden', !show);
  }

  function renderCitationsRow(container, sources) {
    container.innerHTML = '';
    if (!Array.isArray(sources) || sources.length === 0) {
      container.classList.add('hidden');
      return;
    }
    container.classList.remove('hidden');

    const seen = {};
    sources.forEach(function (src) {
      const key = (src.rel_path || src.filename) + '#' + (src.page_number || 1);
      if (seen[key]) return;
      seen[key] = true;

      const fromSession = isSessionSource(src);
      const link = document.createElement('a');
      link.className = 'citation-chip' + (fromSession ? ' session-source' : '');
      link.href = buildDocUrl(src);
      link.target = '_blank';
      link.rel = 'noopener';
      const pageLabel = src.page_number ? (' · p. ' + src.page_number) : '';
      const prefix = fromSession ? '[Sesión] ' : '';
      link.textContent = prefix + (src.filename || src.rel_path || 'documento') + pageLabel;
      link.title = src.citation || src.rel_path || '';
      container.appendChild(link);
    });
  }

  function createAssistantMessageDom(initialState) {
    const row = document.createElement('div');
    row.className = 'msg-row assistant';

    const head = document.createElement('div');
    head.className = 'msg-assistant-head';
    head.textContent = 'Ark';

    const statusChip = document.createElement('button');
    statusChip.type = 'button';
    statusChip.className = 'msg-thinking hidden';

    const bodyEl = document.createElement('div');
    bodyEl.className = 'markdown-body';

    const citationsEl = document.createElement('div');
    citationsEl.className = 'citations-row hidden';

    statusChip.addEventListener('click', function () {
      if (!citationsEl.classList.contains('hidden')) {
        citationsEl.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      }
    });

    row.appendChild(head);
    row.appendChild(statusChip);
    row.appendChild(bodyEl);
    row.appendChild(citationsEl);

    if (initialState && initialState.isError) {
      bodyEl.className = 'msg-error-box';
      bodyEl.textContent = initialState.content || '';
    } else if (initialState && initialState.content) {
      renderMarkdownInto(bodyEl, initialState.content);
    }

    if (initialState && Array.isArray(initialState.sources) && initialState.sources.length > 0) {
      renderCitationsRow(citationsEl, initialState.sources);
      statusChip.classList.remove('hidden');
      statusChip.textContent = initialState.sources.length + ' fragmentos consultados';
    }

    return { row: row, statusChip: statusChip, bodyEl: bodyEl, citationsEl: citationsEl };
  }

  function renderConversationMessages() {
    const hasMessages = activeMessages.length > 0;
    welcomeState.classList.toggle('hidden', hasMessages);
    messagesEl.classList.toggle('hidden', !hasMessages);
    messagesEl.innerHTML = '';

    if (!hasMessages) return;

    activeMessages.forEach(function (msg) {
      if (msg.role === 'user') {
        const row = document.createElement('div');
        row.className = 'msg-row user';
        const pill = document.createElement('div');
        pill.className = 'msg-user-pill';
        pill.textContent = msg.content;
        if (msg.imageDataUrl && msg.imageDataUrl.indexOf('data:image/') === 0) {
          const img = document.createElement('img');
          img.className = 'msg-user-thumb';
          img.src = msg.imageDataUrl;
          img.alt = 'Imagen adjunta';
          pill.appendChild(img);
        }
        row.appendChild(pill);
        messagesEl.appendChild(row);
      } else {
        const dom = createAssistantMessageDom(msg);
        messagesEl.appendChild(dom.row);
      }
    });

    chatScroll.scrollTop = chatScroll.scrollHeight;
  }

  // Composer & Image attachment
  function autoResizeTextarea() {
    promptInput.style.height = 'auto';
    const nextHeight = Math.min(promptInput.scrollHeight, 180);
    promptInput.style.height = Math.max(26, nextHeight) + 'px';
  }

  function clearPendingImage() {
    pendingImageDataUrl = null;
    pendingImageName = '';
    imageFileInput.value = '';
    imagePreviewThumb.removeAttribute('src');
    imagePreviewName.textContent = '';
    imagePreviewBar.classList.add('hidden');
  }

  function setStreamingUi(streaming) {
    sendBtn.classList.toggle('hidden', streaming);
    stopBtn.classList.toggle('hidden', !streaming);
    sendBtn.disabled = streaming;
  }

  function parseSseBlock(blockText) {
    let eventName = 'message';
    const dataLines = [];
    const lines = blockText.split(/\r?\n/);
    for (let i = 0; i < lines.length; i++) {
      const line = lines[i];
      if (line.indexOf('event:') === 0) {
        eventName = line.slice(6).trim();
      } else if (line.indexOf('data:') === 0) {
        dataLines.push(line.slice(5).trim());
      }
    }
    if (dataLines.length === 0) return null;
    return { event: eventName, data: dataLines.join('\n') };
  }

  async function sendChatPrompt(text, imageDataUrl) {
    const cleanText = (text || '').trim();
    const effectiveText = cleanText || 'Analizá esta imagen.';

    welcomeState.classList.add('hidden');
    messagesEl.classList.remove('hidden');

    const userMsg = {
      role: 'user',
      content: effectiveText,
      imageDataUrl: imageDataUrl || null,
      hasImage: Boolean(imageDataUrl)
    };
    activeMessages.push(userMsg);

    const userRow = document.createElement('div');
    userRow.className = 'msg-row user';
    const userPill = document.createElement('div');
    userPill.className = 'msg-user-pill';
    userPill.textContent = effectiveText;
    if (imageDataUrl) {
      const img = document.createElement('img');
      img.className = 'msg-user-thumb';
      img.src = imageDataUrl;
      img.alt = 'Imagen adjunta';
      userPill.appendChild(img);
    }
    userRow.appendChild(userPill);
    messagesEl.appendChild(userRow);

    const assistantDom = createAssistantMessageDom(null);
    assistantDom.statusChip.classList.remove('hidden');
    assistantDom.statusChip.innerHTML = '<span class="msg-thinking-dot"></span><span>Consultando entorno local...</span>';
    messagesEl.appendChild(assistantDom.row);
    chatScroll.scrollTop = chatScroll.scrollHeight;

    activeAbortController = new AbortController();
    setStreamingUi(true);

    let accumulated = '';
    let capturedSources = null;
    let receivedAnyToken = false;
    let streamFailed = false;
    let renderScheduled = false;

    function scheduleMarkdownRender() {
      if (renderScheduled) return;
      renderScheduled = true;
      window.requestAnimationFrame(function () {
        renderScheduled = false;
        renderMarkdownInto(assistantDom.bodyEl, accumulated);
        chatScroll.scrollTop = chatScroll.scrollHeight;
      });
    }

    function handleSseEvent(evt) {
      if (!evt) return;
      let payload = {};
      try {
        payload = JSON.parse(evt.data);
      } catch (_) {
        return;
      }

      if (evt.event === 'queue') {
        if (!receivedAnyToken) {
          const pos = typeof payload.position === 'number' ? payload.position : 1;
          assistantDom.statusChip.innerHTML =
            '<span class="msg-thinking-dot"></span><span>En cola de inferencia (#' + pos + ')...</span>';
        }
      } else if (evt.event === 'sources') {
        if (Array.isArray(payload) && payload.length > 0) {
          capturedSources = payload;
          renderCitationsRow(assistantDom.citationsEl, payload);
          assistantDom.statusChip.innerHTML =
            '<span class="msg-thinking-dot"></span><span>Consultando ' + payload.length + ' fragmentos...</span>';
        }
      } else if (evt.event === 'token') {
        if (typeof payload.content === 'string') {
          if (!receivedAnyToken) {
            receivedAnyToken = true;
            if (capturedSources && capturedSources.length > 0) {
              assistantDom.statusChip.textContent = capturedSources.length + ' fragmentos consultados';
            } else {
              assistantDom.statusChip.classList.add('hidden');
            }
          }
          accumulated += payload.content;
          scheduleMarkdownRender();
        }
      } else if (evt.event === 'done') {
        if (!lastTelemetryData) lastTelemetryData = {};
        if (typeof payload.tok_per_sec === 'number') {
          lastTelemetryData.tok_per_sec = payload.tok_per_sec;
        }
        if (typeof payload.ttft_ms === 'number') {
          lastTelemetryData.ttft_ms = payload.ttft_ms;
        }
        renderSystemModalTelemetry();
      } else if (evt.event === 'error') {
        streamFailed = true;
        const errMsg = payload.error || 'Error reportado por el motor local.';
        assistantDom.statusChip.classList.add('hidden');
        assistantDom.bodyEl.className = 'msg-error-box';
        assistantDom.bodyEl.textContent = errMsg;
        activeMessages.push({
          role: 'assistant',
          content: errMsg,
          sources: capturedSources,
          isError: true
        });
        upsertCurrentConversation();
      }
    }

    const historyPayload = activeMessages
      .filter(function (m) { return !m.isError; })
      .map(function (m) { return { role: m.role, content: m.content }; });

    try {
      const res = await fetch('/api/chat/stream', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          messages: historyPayload,
          use_rag: useRagCheckbox.checked,
          prompt_profile: promptProfileSelect.value,
          image_data_url: imageDataUrl || null
        }),
        signal: activeAbortController.signal
      });

      if (res.status === 401) {
        activeMessages.pop();
        renderConversationMessages();
        showPinOverlay('Ingresá el PIN para consultar desde la red local.');
        return;
      }

      if (!res.ok || !res.body) {
        const errPayload = await res.json().catch(function () { return {}; });
        const msg = errPayload.error || ('Error HTTP ' + res.status + ' al conectar con el motor.');
        assistantDom.statusChip.classList.add('hidden');
        assistantDom.bodyEl.className = 'msg-error-box';
        assistantDom.bodyEl.textContent = msg;
        activeMessages.push({ role: 'assistant', content: msg, isError: true });
        upsertCurrentConversation();
        return;
      }

      const reader = res.body.getReader();
      const decoder = new TextDecoder('utf-8');
      let buffer = '';

      while (true) {
        const step = await reader.read();
        if (step.done) {
          buffer += decoder.decode();
          break;
        }
        buffer += decoder.decode(step.value, { stream: true });

        let sepIdx;
        while ((sepIdx = buffer.search(/\r?\n\r?\n/)) !== -1) {
          const rawBlock = buffer.slice(0, sepIdx);
          buffer = buffer.slice(sepIdx).replace(/^\r?\n\r?\n/, '');
          handleSseEvent(parseSseBlock(rawBlock));
        }
      }

      if (buffer.trim().length > 0) {
        handleSseEvent(parseSseBlock(buffer));
      }

      if (!streamFailed) {
        if (accumulated.length > 0) {
          renderMarkdownInto(assistantDom.bodyEl, accumulated);
          if (capturedSources && capturedSources.length > 0) {
            assistantDom.statusChip.classList.remove('hidden');
            assistantDom.statusChip.textContent = capturedSources.length + ' fragmentos consultados';
          } else {
            assistantDom.statusChip.classList.add('hidden');
          }
          activeMessages.push({
            role: 'assistant',
            content: accumulated,
            sources: capturedSources
          });
        } else {
          assistantDom.statusChip.classList.add('hidden');
          assistantDom.bodyEl.textContent = 'Sin respuesta del motor local.';
        }
        upsertCurrentConversation();
      }
    } catch (err) {
      assistantDom.statusChip.classList.add('hidden');
      if (err && err.name === 'AbortError') {
        if (accumulated.length > 0) {
          accumulated += '\n\n*[Generación detenida]*';
          renderMarkdownInto(assistantDom.bodyEl, accumulated);
          activeMessages.push({
            role: 'assistant',
            content: accumulated,
            sources: capturedSources
          });
          upsertCurrentConversation();
        } else {
          assistantDom.row.remove();
          if (activeMessages.length === 1) {
            activeMessages.pop();
            renderConversationMessages();
          }
        }
      } else {
        const msg = 'Error de comunicación local: ' + err.message;
        assistantDom.bodyEl.className = 'msg-error-box';
        assistantDom.bodyEl.textContent = msg;
        activeMessages.push({ role: 'assistant', content: msg, isError: true });
        upsertCurrentConversation();
      }
    } finally {
      activeAbortController = null;
      setStreamingUi(false);
      chatScroll.scrollTop = chatScroll.scrollHeight;
      loadTelemetry();
    }
  }

  // Búsqueda Documental Zero-AI
  function highlightSearchSnippet(text, query) {
    const terms = String(query || '')
      .trim()
      .split(/\s+/)
      .filter(function (t) { return t.length >= 2; })
      .slice(0, 8);
    if (terms.length === 0) return escapeHtml(text);

    const escapedTerms = terms.map(function (t) {
      return t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    });
    const re = new RegExp('(' + escapedTerms.join('|') + ')', 'gi');
    const parts = String(text).split(re);
    return parts
      .map(function (part, idx) {
        return idx % 2 === 1 ? ('<mark>' + escapeHtml(part) + '</mark>') : escapeHtml(part);
      })
      .join('');
  }

  async function runDocumentSearch(query, limit, mode) {
    const activeMode = mode === 'fts' ? 'fts' : 'hybrid';
    searchBtn.disabled = true;
    searchResultsEl.innerHTML = '<div class="search-empty">Buscando en la biblioteca local...</div>';

    try {
      const params = new URLSearchParams({
        q: query,
        limit: String(limit),
        mode: activeMode
      });
      const res = await fetch('/api/search?' + params.toString());
      if (res.status === 401) {
        showPinOverlay('Ingresá el PIN para consultar la biblioteca en red local.');
        return;
      }
      const payload = await res.json().catch(function () { return {}; });

      if (!res.ok) {
        const msg = payload.error || ('Error HTTP ' + res.status + ' al consultar /api/search.');
        searchResultsEl.innerHTML = '<div class="msg-error-box">' + escapeHtml(msg) + '</div>';
        return;
      }

      const results = payload.results || [];
      if (results.length === 0) {
        searchResultsEl.innerHTML =
          '<div class="search-empty">Sin coincidencias para <strong>' + escapeHtml(query) + '</strong>.</div>';
        return;
      }

      searchResultsEl.innerHTML = '';
      results.forEach(function (item) {
        const card = document.createElement('article');
        card.className = 'result-card';

        const top = document.createElement('div');
        top.className = 'result-top';

        const fromSession = isSessionSource(item);
        const citeLink = document.createElement('a');
        citeLink.className = 'citation-chip' + (fromSession ? ' session-source' : '');
        citeLink.href = buildDocUrl(item);
        citeLink.target = '_blank';
        citeLink.rel = 'noopener';
        const prefix = fromSession ? '[Sesión] ' : '';
        citeLink.textContent =
          prefix + (item.filename || item.rel_path) + (item.page_number ? (' · p. ' + item.page_number) : '');

        const meta = document.createElement('span');
        meta.className = 'result-meta';
        const scoreStr = activeMode === 'hybrid'
          ? ('RRF ' + (typeof item.score === 'number' ? item.score.toFixed(4) : '0.0000'))
          : ('BM25 ' + (typeof item.score === 'number' ? item.score.toFixed(2) : '0.00'));
        meta.textContent = (item.rel_path || '') + ' · ' + scoreStr;

        top.appendChild(citeLink);
        top.appendChild(meta);

        const snippet = document.createElement('div');
        snippet.className = 'result-snippet';
        snippet.innerHTML = highlightSearchSnippet(item.content || '', query);

        card.appendChild(top);
        card.appendChild(snippet);
        searchResultsEl.appendChild(card);
      });
    } catch (err) {
      searchResultsEl.innerHTML = '<div class="msg-error-box">' + escapeHtml(err.message) + '</div>';
    } finally {
      searchBtn.disabled = false;
    }
  }

  // Modelos, Estado y Telemetría
  function compatBadgeInfo(compat) {
    if (compat === 'Optimal') return { cls: 'pill-badge ok', label: 'Óptimo' };
    if (compat === 'Partial') return { cls: 'pill-badge warn', label: 'Parcial' };
    return { cls: 'pill-badge err', label: 'Incompatible' };
  }

  async function loadModels() {
    try {
      const res = await fetch('/api/models');
      if (res.status === 401) {
        showPinOverlay();
        return;
      }
      if (!res.ok) throw new Error('HTTP ' + res.status);

      const data = await res.json();
      const models = data.models || [];
      const activeFilename = data.active_model;

      const activeEval = models.find(function (m) { return m.entry && m.entry.filename === activeFilename; });
      if (activeEval) {
        modelPickerName.textContent = activeEval.entry.display_name || activeFilename;
        modelPickerEngine.textContent = activeEval.engine || activeEval.entry.engine || 'llama-cpp';
        modelPickerEngine.classList.remove('hidden');
      } else if (models.length > 0) {
        modelPickerName.textContent = 'Modelo no iniciado';
        modelPickerEngine.classList.add('hidden');
      } else {
        modelPickerName.textContent = 'Sin modelos (.gguf)';
        modelPickerEngine.classList.add('hidden');
      }

      modelDropdown.innerHTML = '';
      if (models.length === 0) {
        modelDropdown.innerHTML =
          '<div class="model-dropdown-empty">No se detectaron archivos <code>*.gguf</code> en <code>models/</code>. Podés usar Búsqueda Documental sin IA.</div>';
        return;
      }

      models.forEach(function (evalItem) {
        const entry = evalItem.entry;
        const plan = evalItem.plan;
        const isActive = activeFilename === entry.filename;
        const isIncompatible = evalItem.compatibility === 'Incompatible';
        const engineName = evalItem.engine || entry.engine || 'llama-cpp';
        const engineMissing = evalItem.engine_available === false;
        const compat = compatBadgeInfo(evalItem.compatibility);

        const opt = document.createElement('button');
        opt.type = 'button';
        opt.className = 'model-option' + (isActive ? ' active' : '');
        opt.setAttribute('role', 'option');
        opt.setAttribute('aria-selected', isActive ? 'true' : 'false');
        if (isIncompatible || engineMissing) {
          opt.disabled = true;
        }

        const top = document.createElement('div');
        top.className = 'model-option-top';

        const title = document.createElement('span');
        title.className = 'model-option-title';
        title.textContent = entry.display_name || entry.filename;

        const badges = document.createElement('div');
        badges.className = 'model-option-badges';

        const engBadge = document.createElement('span');
        engBadge.className = 'pill-badge' + (engineMissing ? ' warn' : '');
        engBadge.textContent = engineName + (engineMissing ? ' · sin binario' : '');
        badges.appendChild(engBadge);

        const cBadge = document.createElement('span');
        cBadge.className = compat.cls;
        cBadge.textContent = compat.label;
        badges.appendChild(cBadge);

        top.appendChild(title);
        top.appendChild(badges);

        const sub = document.createElement('div');
        sub.className = 'model-option-sub';
        sub.textContent = engineMissing
          ? ('Falta binario de ' + engineName + ' en engines/')
          : (entry.size_mb + ' MB · ' + plan.backend + ' · -ngl ' + plan.gpu_layers + ' · -c ' + plan.context_size);

        opt.appendChild(top);
        opt.appendChild(sub);

        if (!isIncompatible && !engineMissing && !isActive) {
          opt.addEventListener('click', function () {
            modelDropdown.classList.add('hidden');
            modelPickerBtn.setAttribute('aria-expanded', 'false');
            switchActiveModel(entry.filename);
          });
        }

        modelDropdown.appendChild(opt);
      });
    } catch (_) {
      modelPickerName.textContent = 'Catálogo no disponible';
    }
  }

  async function switchActiveModel(filename) {
    if (activeAbortController) {
      activeAbortController.abort();
    }
    modelPickerName.textContent = 'Cambiando modelo...';

    try {
      const res = await fetch('/api/models/switch', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ filename: filename })
      });
      if (res.status === 401) {
        showPinOverlay('Sesión LAN requerida para cambiar de modelo.');
        return;
      }
      const payload = await res.json().catch(function () { return {}; });
      if (!res.ok) {
        showStatusBanner('err', payload.error || ('No se pudo cambiar el modelo (HTTP ' + res.status + ').'), false);
      }
    } catch (err) {
      showStatusBanner('err', 'Error al cambiar modelo: ' + err.message, false);
    } finally {
      await refreshAll();
    }
  }

  function showStatusBanner(kind, message, showSearchJump) {
    statusBanner.className = 'status-banner ' + kind;
    statusBanner.innerHTML = '';

    const span = document.createElement('span');
    span.textContent = message;
    statusBanner.appendChild(span);

    if (showSearchJump) {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'status-banner-action';
      btn.textContent = 'Ir a Búsqueda';
      btn.addEventListener('click', function () {
        switchView('search', true);
      });
      statusBanner.appendChild(btn);
    }
  }

  function hideStatusBanner() {
    statusBanner.className = 'status-banner hidden';
    statusBanner.innerHTML = '';
  }

  async function loadStatus() {
    try {
      const res = await fetch('/api/status');
      if (res.status === 401) {
        showPinOverlay();
        return;
      }
      if (!res.ok) throw new Error('HTTP ' + res.status);

      hidePinOverlay();
      const data = await res.json();
      lastStatusData = data;
      const hw = data.hardware;
      const plan = data.plan;

      // Footer pill resumida
      const hasGpu = hw.gpus && hw.gpus.length > 0;
      const shortGpu = hasGpu
        ? hw.gpus[0].name.replace(/NVIDIA GeForce /i, '').replace(/AMD Radeon /i, '')
        : 'CPU';

      if (data.engine_status === 'Running') {
        hwStatusDot.className = 'status-dot ok';
        hwStatusLabel.textContent = shortGpu + ' · ' + plan.backend;
        hideStatusBanner();
      } else if (data.engine_status && data.engine_status.MissingAssets) {
        hwStatusDot.className = 'status-dot warn';
        hwStatusLabel.textContent = 'Modo Búsqueda · Sin LLM';
        showStatusBanner(
          'warn',
          'No hay un motor o modelo LLM activo en el medio. La búsqueda documental sin IA está disponible.',
          true
        );
        if (!initialStatusChecked && !userSelectedView && activeMessages.length === 0) {
          switchView('search', false);
        }
      } else if (data.engine_status && data.engine_status.Error) {
        hwStatusDot.className = 'status-dot err';
        hwStatusLabel.textContent = 'Motor con error';
        showStatusBanner('err', 'Error en motor local: ' + data.engine_status.Error, true);
      }

      initialStatusChecked = true;

      // Kiwix
      if (data.kiwix_status && data.kiwix_status.Ready) {
        const count = (data.kiwix_status.Ready.zim_files || []).length;
        segKiwixBtn.classList.remove('hidden');
        kiwixFilesLabel.textContent = count + ' archivo(s) ZIM locales';
      } else {
        segKiwixBtn.classList.add('hidden');
      }

      renderSystemModalData();
    } catch (err) {
      hwStatusDot.className = 'status-dot err';
      hwStatusLabel.textContent = 'Sin conexión local';
      showStatusBanner('err', 'No se pudo consultar /api/status: ' + err.message, false);
    }
  }

  async function loadTelemetry() {
    try {
      const res = await fetch('/api/telemetry');
      if (!res.ok) return;
      const mem = await res.json();
      if (!lastTelemetryData) lastTelemetryData = {};
      lastTelemetryData.available_ram_mb = mem.available_ram_mb;
      lastTelemetryData.total_ram_mb = mem.total_ram_mb;
      renderSystemModalData();
      renderSystemModalTelemetry();
    } catch (_) {
      // Conservar última lectura
    }
  }

  function renderSystemModalTelemetry() {
    const tpsEl = document.getElementById('sys-tps');
    const ttftEl = document.getElementById('sys-ttft');
    if (lastTelemetryData && typeof lastTelemetryData.tok_per_sec === 'number') {
      tpsEl.textContent = lastTelemetryData.tok_per_sec.toFixed(1) + ' tok/s';
    }
    if (lastTelemetryData && typeof lastTelemetryData.ttft_ms === 'number') {
      ttftEl.textContent = lastTelemetryData.ttft_ms + ' ms';
    }
  }

  function renderSystemModalData() {
    if (!lastStatusData) return;
    const data = lastStatusData;
    const hw = data.hardware;
    const plan = data.plan;

    const availRam = lastTelemetryData && typeof lastTelemetryData.available_ram_mb === 'number'
      ? lastTelemetryData.available_ram_mb
      : hw.available_ram_mb;
    const totalRam = lastTelemetryData && typeof lastTelemetryData.total_ram_mb === 'number'
      ? lastTelemetryData.total_ram_mb
      : hw.total_ram_mb;

    document.getElementById('sys-ram').textContent = availRam + ' / ' + totalRam + ' MB';
    document.getElementById('sys-cpu').textContent = hw.physical_cores + ' / ' + hw.logical_cores;
    const feats = [hw.has_avx2 ? 'AVX2' : null, hw.has_avx512 ? 'AVX-512' : null, hw.has_vulkan ? 'Vulkan' : null]
      .filter(Boolean)
      .join(' · ');
    document.getElementById('sys-features').textContent = feats || 'Estándar';
    document.getElementById('sys-gpu').textContent = hw.gpus && hw.gpus.length > 0
      ? hw.gpus.map(function (g) { return g.name + ' (' + g.vram_mb + ' MB)'; }).join(', ')
      : 'Sin GPU dedicada';

    if (data.engine_status === 'Running') {
      document.getElementById('sys-engine-status').textContent = 'Activo (127.0.0.1)';
      sysDiagnosticNote.classList.add('hidden');
    } else if (data.engine_status && data.engine_status.MissingAssets) {
      const m = data.engine_status.MissingAssets;
      document.getElementById('sys-engine-status').textContent = 'Sin activos';
      sysDiagnosticNote.classList.remove('hidden');
      sysDiagnosticNote.textContent = 'Motor esperado: ' + m.expected_engine + '\nModelo esperado: ' + m.expected_model;
    } else if (data.engine_status && data.engine_status.Error) {
      document.getElementById('sys-engine-status').textContent = 'Error';
      sysDiagnosticNote.classList.remove('hidden');
      sysDiagnosticNote.textContent = String(data.engine_status.Error);
    }

    document.getElementById('sys-tier').textContent = plan.tier + ' / ' + plan.backend;
    document.getElementById('sys-model').textContent = data.active_model || plan.recommended_model;
    document.getElementById('sys-params').textContent =
      plan.threads + 'h · -ngl ' + plan.gpu_layers + ' · -c ' + plan.context_size;

    if (data.rag_status && data.rag_status.Ready) {
      const ver = data.rag_schema_version ? ('v' + data.rag_schema_version) : 'RO';
      document.getElementById('sys-rag-status').textContent = 'Solo lectura (' + ver + ')';
      document.getElementById('sys-rag-mode').textContent = data.hybrid_search_available
        ? 'Híbrido RRF + FTS5'
        : 'Léxico FTS5';
      document.getElementById('sys-rag-path').textContent = data.rag_status.Ready.db_path;
    } else if (data.rag_status && data.rag_status.MissingDb) {
      document.getElementById('sys-rag-status').textContent = 'Base ausente';
      document.getElementById('sys-rag-mode').textContent = 'Sin índice';
      document.getElementById('sys-rag-path').textContent = data.rag_status.MissingDb.expected_db;
    }

    if (data.kiwix_status && data.kiwix_status.Ready) {
      document.getElementById('sys-kiwix-status').textContent =
        (data.kiwix_status.Ready.zim_files || []).length + ' ZIM activos';
    } else {
      document.getElementById('sys-kiwix-status').textContent = 'No configurado';
    }
  }

  async function loadLanInfo() {
    try {
      const res = await fetch('/api/lan-info');
      if (!res.ok) return;
      const info = await res.json();
      lastLanData = info;

      const enabled = Boolean(info.lan_enabled);
      lanShareBtn.classList.toggle('hidden', !enabled);
      openLanFromSysBtn.classList.toggle('hidden', !enabled);

      if (!enabled) return;

      lanUrlText.textContent = info.url || 'IP local no detectada';
      if (info.qr_svg) {
        lanQrContainer.innerHTML = info.qr_svg;
      } else {
        lanQrContainer.innerHTML = '<div class="search-empty">QR disponible tras desbloquear</div>';
      }

      if (!info.auth_required) {
        lanPinText.textContent = 'SIN PIN (--no-auth)';
        lanPinNote.textContent = 'Acceso abierto en la red local.';
      } else if (info.pin_hint) {
        lanPinText.textContent = info.pin_hint;
        lanPinNote.textContent = 'Compartí este PIN únicamente con dispositivos de confianza en tu red local.';
      } else {
        lanPinText.textContent = 'PROTEGIDO';
        lanPinNote.textContent = 'El PIN de 6 dígitos solo se muestra en la pantalla del equipo anfitrión.';
      }
    } catch (_) {
      // Ignorar si no está disponible
    }
  }

  function showPinOverlay(msg) {
    systemModal.classList.remove('visible');
    lanModal.classList.remove('visible');
    pinOverlay.classList.add('visible');
    if (msg) {
      pinErrorMsg.textContent = msg;
      pinErrorMsg.classList.remove('hidden');
    } else {
      pinErrorMsg.textContent = '';
      pinErrorMsg.classList.add('hidden');
    }
    setTimeout(function () { pinInput.focus(); }, 40);
  }

  function hidePinOverlay() {
    pinOverlay.classList.remove('visible');
    pinErrorMsg.textContent = '';
    pinErrorMsg.classList.add('hidden');
  }

  function padTwo(n) {
    return n < 10 ? ('0' + n) : String(n);
  }

  function exportCurrentMarkdown() {
    if (activeMessages.length === 0) return;
    const now = new Date();
    const stampFile =
      now.getFullYear() + padTwo(now.getMonth() + 1) + padTwo(now.getDate()) +
      '-' + padTwo(now.getHours()) + padTwo(now.getMinutes());
    const stampHuman =
      now.getFullYear() + '-' + padTwo(now.getMonth() + 1) + '-' + padTwo(now.getDate()) +
      ' ' + padTwo(now.getHours()) + ':' + padTwo(now.getMinutes());

    const lines = [
      '# Conversación Ark',
      '',
      '- **Fecha:** ' + stampHuman,
      '- **Modelo:** `' + (modelPickerName.textContent || 'N/D') + '`',
      '- **Modo:** ' + promptProfileSelect.options[promptProfileSelect.selectedIndex].text,
      '- **Biblioteca RAG:** ' + (useRagCheckbox.checked ? 'Activa' : 'Desactivada'),
      '',
      '---',
      ''
    ];

    activeMessages.forEach(function (m, idx) {
      lines.push('## ' + (idx + 1) + '. ' + (m.role === 'user' ? 'Operador' : 'Ark'));
      lines.push('');
      lines.push(m.content || '');
      lines.push('');
      if (Array.isArray(m.sources) && m.sources.length > 0) {
        lines.push('**Fuentes consultadas:**');
        m.sources.forEach(function (s) {
          lines.push('- `' + (s.citation || s.filename) + '` (`' + (s.rel_path || '') + '`)');
        });
        lines.push('');
      }
    });

    const blob = new Blob([lines.join('\n')], { type: 'text/markdown;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'ark-sesion-' + stampFile + '.md';
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    setTimeout(function () { URL.revokeObjectURL(url); }, 1000);
  }

  // RAG Efímero en RAM (Drag & Drop / Upload en sesión)
  function renderSessionDocsBar() {
    sessionDocsChips.innerHTML = '';
    if (!Array.isArray(sessionDocs) || sessionDocs.length === 0) {
      sessionDocsBar.classList.add('hidden');
      return;
    }
    sessionDocsBar.classList.remove('hidden');

    sessionDocs.forEach(function (doc) {
      const chip = document.createElement('span');
      chip.className = 'session-doc-chip';
      chip.textContent = '[Sesión] ' + doc.filename + ' · ' + doc.chunks_count + ' frag.';
      chip.title =
        doc.filename + ' (' + Math.max(1, Math.round((doc.size_bytes || 0) / 1024)) + ' KiB en RAM · ' +
        doc.total_pages + ' pág.)';
      sessionDocsChips.appendChild(chip);
    });
  }

  async function loadSessionDocs() {
    try {
      const res = await fetch('/api/session/docs');
      if (!res.ok) return;
      const data = await res.json();
      sessionDocs = Array.isArray(data.documents) ? data.documents : [];
      renderSessionDocsBar();
    } catch (_) {
      // Mantener estado local
    }
  }

  function isSupportedSessionDocName(name) {
    const lower = String(name || '').toLowerCase();
    return lower.endsWith('.pdf') || lower.endsWith('.txt') || lower.endsWith('.md');
  }

  async function uploadSessionDocFile(file) {
    if (!file || !file.name) return;
    if (!isSupportedSessionDocName(file.name)) {
      showStatusBanner('err', 'Formato no soportado (' + file.name + '): usá archivos .pdf, .md o .txt.', false);
      return;
    }
    if (file.size > MAX_SESSION_DOC_BYTES) {
      showStatusBanner('err', 'El documento ' + file.name + ' supera el límite de 25 MiB en RAM.', false);
      return;
    }

    attachDocBtn.disabled = true;
    try {
      const res = await fetch('/api/session/upload?filename=' + encodeURIComponent(file.name), {
        method: 'POST',
        headers: { 'Content-Type': 'application/octet-stream' },
        body: file
      });
      if (res.status === 401) {
        showPinOverlay('Ingresá el PIN para cargar documentos en la sesión.');
        return;
      }
      const payload = await res.json().catch(function () { return {}; });
      if (!res.ok) {
        showStatusBanner('err', payload.error || ('Error HTTP ' + res.status + ' al indexar en RAM.'), false);
        return;
      }
      if (payload.session && Array.isArray(payload.session.documents)) {
        sessionDocs = payload.session.documents;
        renderSessionDocsBar();
      } else {
        await loadSessionDocs();
      }
      useRagCheckbox.checked = true;
      hideStatusBanner();
    } catch (err) {
      showStatusBanner('err', 'Error al cargar documento en RAM: ' + err.message, false);
    } finally {
      attachDocBtn.disabled = false;
    }
  }

  async function clearSessionDocs() {
    clearSessionDocsBtn.disabled = true;
    try {
      const res = await fetch('/api/session/docs', { method: 'DELETE' });
      if (res.status === 401) {
        showPinOverlay('Ingresá el PIN para limpiar documentos de la sesión.');
        return;
      }
      const payload = await res.json().catch(function () { return {}; });
      if (res.ok && payload.session && Array.isArray(payload.session.documents)) {
        sessionDocs = payload.session.documents;
      } else {
        sessionDocs = [];
      }
      renderSessionDocsBar();
    } catch (err) {
      showStatusBanner('err', 'Error al limpiar RAM de sesión: ' + err.message, false);
    } finally {
      clearSessionDocsBtn.disabled = false;
    }
  }

  function handleImageFileSelection(file) {
    if (!file) return;
    if (!file.type || file.type.indexOf('image/') !== 0) {
      showStatusBanner('err', 'Solo se admiten archivos de imagen (PNG, JPEG, WebP).', false);
      clearPendingImage();
      return;
    }
    const reader = new FileReader();
    reader.onload = function () {
      const result = typeof reader.result === 'string' ? reader.result : '';
      if (result.indexOf('data:image/') !== 0) {
        showStatusBanner('err', 'No se pudo codificar la imagen localmente.', false);
        clearPendingImage();
        return;
      }
      if (result.length > MAX_IMAGE_DATA_URL_BYTES) {
        showStatusBanner(
          'err',
          'La imagen supera el límite máximo de 5 MiB (' + Math.round(result.length / 1024) + ' KiB).',
          false
        );
        clearPendingImage();
        return;
      }
      pendingImageDataUrl = result;
      pendingImageName = file.name || 'imagen';
      imagePreviewThumb.src = result;
      imagePreviewName.textContent = pendingImageName + ' · ' + Math.max(1, Math.round(result.length / 1024)) + ' KiB';
      imagePreviewBar.classList.remove('hidden');
    };
    reader.onerror = function () {
      showStatusBanner('err', 'Error al leer la imagen seleccionada.', false);
      clearPendingImage();
    };
    reader.readAsDataURL(file);
  }

  // Panel Conectar Agentes / IDEs (API OpenAI Local)
  function getActiveOpenAiBaseUrl() {
    return window.location.origin + '/v1';
  }

  function getActiveModelIdForSnippet() {
    if (lastStatusData && lastStatusData.active_model) {
      return lastStatusData.active_model;
    }
    if (lastStatusData && lastStatusData.plan && lastStatusData.plan.recommended_model) {
      return lastStatusData.plan.recommended_model;
    }
    return 'ark-local.gguf';
  }

  function renderIdeAgentPanel() {
    const baseUrl = getActiveOpenAiBaseUrl();
    const modelId = getActiveModelIdForSnippet();
    ideBaseUrlEl.textContent = baseUrl;

    if (currentIdeAgent === 'cline') {
      ideSnippetTitleEl.textContent = 'Cline / Roo Code (OpenAI Compatible)';
      ideSnippetCodeEl.textContent =
        'API Provider: OpenAI Compatible\n' +
        'Base URL:     ' + baseUrl + '\n' +
        'API Key:      ark-offline\n' +
        'Model ID:     ' + modelId;
    } else if (currentIdeAgent === 'continue') {
      ideSnippetTitleEl.textContent = 'Continue (~/.continue/config.yaml)';
      ideSnippetCodeEl.textContent =
        'models:\n' +
        '  - name: Ark Local\n' +
        '    provider: openai\n' +
        '    model: ' + modelId + '\n' +
        '    apiBase: ' + baseUrl + '\n' +
        '    apiKey: ark-offline';
    } else if (currentIdeAgent === 'opencode') {
      ideSnippetTitleEl.textContent = 'OpenCode (opencode.json)';
      ideSnippetCodeEl.textContent = JSON.stringify({
        provider: {
          ark: {
            npm: '@ai-sdk/openai-compatible',
            name: 'Ark Offline',
            options: { baseURL: baseUrl, apiKey: 'ark-offline' },
            models: { local: { id: modelId, name: 'Ark Local' } }
          }
        }
      }, null, 2);
    } else {
      ideSnippetTitleEl.textContent = 'cURL / OpenAI SDK';
      ideSnippetCodeEl.textContent =
        'curl ' + baseUrl + '/chat/completions \\\n' +
        '  -H "Content-Type: application/json" \\\n' +
        '  -d \'{"model":"' + modelId + '","messages":[{"role":"user","content":"Hola"}]}\'';
    }
  }

  // Benchmark local offline (USB + RAG)
  async function executeLocalBenchmark() {
    runBenchmarkBtn.disabled = true;
    const prevLabel = runBenchmarkBtn.textContent;
    runBenchmarkBtn.textContent = 'Midiendo...';
    benchUsbDetailEl.textContent = 'Leyendo secuencialmente...';
    benchRagDetailEl.textContent = 'Ejecutando consultas híbridas...';

    try {
      const res = await fetch('/api/benchmark', { method: 'POST' });
      if (res.status === 401) {
        showPinOverlay('Ingresá el PIN para ejecutar el benchmark.');
        return;
      }
      const data = await res.json().catch(function () { return {}; });
      if (!res.ok) {
        benchUsbDetailEl.textContent = data.error || ('Error HTTP ' + res.status);
        return;
      }

      const speed = typeof data.usb_read_mb_per_sec === 'number' ? data.usb_read_mb_per_sec.toFixed(2) : '0.00';
      const mibRead = typeof data.usb_read_bytes === 'number'
        ? (data.usb_read_bytes / (1024 * 1024)).toFixed(2)
        : '0.00';
      const latency = typeof data.rag_hybrid_avg_ms === 'number' ? data.rag_hybrid_avg_ms.toFixed(2) : '0.00';

      benchUsbSpeedEl.textContent = speed + ' MB/s';
      benchUsbDetailEl.textContent =
        mibRead + ' MiB leídos · ' + (data.sampled_files || 0) + ' archivo(s)';
      benchRagLatencyEl.textContent = latency + ' ms';
      benchRagDetailEl.textContent =
        (data.rag_queries_run || 0) + ' consultas RRF (' + (data.rag_source || 'local') + ')';
    } catch (err) {
      benchUsbDetailEl.textContent = 'Error: ' + err.message;
    } finally {
      runBenchmarkBtn.disabled = false;
      runBenchmarkBtn.textContent = prevLabel;
    }
  }

  async function refreshAll() {
    await Promise.all([loadLanInfo(), loadStatus(), loadModels(), loadTelemetry(), loadSessionDocs()]);
    renderIdeAgentPanel();
  }

  // Event listeners
  sidebarToggleBtn.addEventListener('click', toggleSidebar);
  sidebarBackdrop.addEventListener('click', closeMobileSidebar);
  newChatBtn.addEventListener('click', startNewConversation);

  clearHistoryBtn.addEventListener('click', function () {
    conversations = [];
    saveConversationsToStorage();
    startNewConversation();
  });

  [segChatBtn, segSearchBtn, segKiwixBtn].forEach(function (btn) {
    btn.addEventListener('click', function () {
      switchView(btn.getAttribute('data-view'), true);
    });
  });

  modelPickerBtn.addEventListener('click', function (ev) {
    ev.stopPropagation();
    const open = modelDropdown.classList.contains('hidden');
    modelDropdown.classList.toggle('hidden', !open);
    modelPickerBtn.setAttribute('aria-expanded', open ? 'true' : 'false');
  });

  document.addEventListener('click', function (ev) {
    if (!modelPicker.contains(ev.target)) {
      modelDropdown.classList.add('hidden');
      modelPickerBtn.setAttribute('aria-expanded', 'false');
    }
  });

  document.addEventListener('keydown', function (ev) {
    if (ev.key === 'Escape') {
      modelDropdown.classList.add('hidden');
      modelPickerBtn.setAttribute('aria-expanded', 'false');
      systemModal.classList.remove('visible');
      lanModal.classList.remove('visible');
    }
  });

  document.querySelectorAll('.starter-card').forEach(function (card) {
    card.addEventListener('click', function () {
      const action = card.getAttribute('data-action');
      if (action === 'system') {
        systemModal.classList.add('visible');
        loadStatus();
        loadTelemetry();
        return;
      }
      const profile = card.getAttribute('data-profile');
      const prompt = card.getAttribute('data-prompt');
      if (profile && ALLOWED_PROFILES.indexOf(profile) !== -1) {
        promptProfileSelect.value = profile;
      }
      if (prompt) {
        promptInput.value = prompt;
        autoResizeTextarea();
        promptInput.focus();
      }
    });
  });

  promptInput.addEventListener('input', autoResizeTextarea);
  promptInput.addEventListener('keydown', function (ev) {
    if (ev.key === 'Enter' && !ev.shiftKey) {
      ev.preventDefault();
      chatForm.requestSubmit();
    }
  });

  attachDocBtn.addEventListener('click', function () {
    if (!attachDocBtn.disabled) sessionDocInput.click();
  });

  sessionDocInput.addEventListener('change', async function () {
    const files = sessionDocInput.files ? Array.from(sessionDocInput.files) : [];
    sessionDocInput.value = '';
    for (let i = 0; i < files.length; i++) {
      await uploadSessionDocFile(files[i]);
    }
  });

  clearSessionDocsBtn.addEventListener('click', clearSessionDocs);

  // Drag & Drop en área de conversación y composer
  ['dragenter', 'dragover'].forEach(function (evtName) {
    viewChat.addEventListener(evtName, function (ev) {
      if (ev.dataTransfer && ev.dataTransfer.types && Array.from(ev.dataTransfer.types).indexOf('Files') !== -1) {
        ev.preventDefault();
        chatForm.classList.add('drag-over');
      }
    });
  });

  viewChat.addEventListener('dragleave', function (ev) {
    if (!viewChat.contains(ev.relatedTarget)) {
      chatForm.classList.remove('drag-over');
    }
  });

  viewChat.addEventListener('drop', async function (ev) {
    chatForm.classList.remove('drag-over');
    if (!ev.dataTransfer || !ev.dataTransfer.files || ev.dataTransfer.files.length === 0) return;
    ev.preventDefault();
    const dropped = Array.from(ev.dataTransfer.files);
    for (let i = 0; i < dropped.length; i++) {
      const f = dropped[i];
      if (f.type && f.type.indexOf('image/') === 0) {
        handleImageFileSelection(f);
      } else {
        await uploadSessionDocFile(f);
      }
    }
  });

  attachImageBtn.addEventListener('click', function () {
    if (!sendBtn.disabled) imageFileInput.click();
  });

  removeImageBtn.addEventListener('click', clearPendingImage);

  imageFileInput.addEventListener('change', function () {
    const file = imageFileInput.files && imageFileInput.files[0];
    if (!file) return;
    handleImageFileSelection(file);
  });

  chatForm.addEventListener('submit', function (ev) {
    ev.preventDefault();
    const text = promptInput.value.trim();
    const img = pendingImageDataUrl;
    if ((!text && !img) || sendBtn.disabled) return;
    promptInput.value = '';
    autoResizeTextarea();
    clearPendingImage();
    sendChatPrompt(text, img);
  });

  stopBtn.addEventListener('click', function () {
    if (activeAbortController) {
      activeAbortController.abort();
    }
  });

  searchForm.addEventListener('submit', function (ev) {
    ev.preventDefault();
    const q = searchInput.value.trim();
    if (!q || searchBtn.disabled) return;
    runDocumentSearch(q, Number(searchLimitSelect.value) || 6, searchModeSelect.value);
  });

  kiwixReloadBtn.addEventListener('click', function () {
    kiwixIframe.src = '/api/kiwix/';
  });

  exportMdBtn.addEventListener('click', exportCurrentMarkdown);

  openAgentsBtn.addEventListener('click', function () {
    renderIdeAgentPanel();
    systemModal.classList.add('visible');
    setTimeout(function () {
      agentsPanelEl.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
    }, 30);
  });

  runBenchmarkBtn.addEventListener('click', executeLocalBenchmark);

  copyBaseUrlBtn.addEventListener('click', function () {
    copyToClipboard(getActiveOpenAiBaseUrl(), copyBaseUrlBtn);
  });

  copyIdeSnippetBtn.addEventListener('click', function () {
    copyToClipboard(ideSnippetCodeEl.textContent || '', copyIdeSnippetBtn);
  });

  document.querySelectorAll('.ide-tab').forEach(function (tabBtn) {
    tabBtn.addEventListener('click', function () {
      currentIdeAgent = tabBtn.getAttribute('data-agent') || 'cline';
      document.querySelectorAll('.ide-tab').forEach(function (b) {
        b.classList.toggle('active', b === tabBtn);
      });
      renderIdeAgentPanel();
    });
  });

  hwStatusPill.addEventListener('click', function () {
    renderIdeAgentPanel();
    systemModal.classList.add('visible');
    loadStatus();
    loadTelemetry();
  });

  systemModalClose.addEventListener('click', function () {
    systemModal.classList.remove('visible');
  });

  systemRefreshBtn.addEventListener('click', refreshAll);

  systemModal.addEventListener('click', function (ev) {
    if (ev.target === systemModal) systemModal.classList.remove('visible');
  });

  openLanFromSysBtn.addEventListener('click', function () {
    systemModal.classList.remove('visible');
    lanModal.classList.add('visible');
    loadLanInfo();
  });

  lanShareBtn.addEventListener('click', function () {
    lanModal.classList.add('visible');
    loadLanInfo();
  });

  lanModalClose.addEventListener('click', function () {
    lanModal.classList.remove('visible');
  });

  lanModal.addEventListener('click', function (ev) {
    if (ev.target === lanModal) lanModal.classList.remove('visible');
  });

  pinAuthForm.addEventListener('submit', async function (ev) {
    ev.preventDefault();
    const pin = pinInput.value.trim();
    if (!pin) return;
    pinSubmitBtn.disabled = true;
    pinErrorMsg.classList.add('hidden');
    try {
      const res = await fetch('/api/auth/pin', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ pin: pin })
      });
      const payload = await res.json().catch(function () { return {}; });
      if (!res.ok) {
        pinErrorMsg.textContent = payload.error || 'PIN incorrecto.';
        pinErrorMsg.classList.remove('hidden');
        pinInput.select();
        return;
      }
      pinInput.value = '';
      hidePinOverlay();
      await refreshAll();
    } catch (err) {
      pinErrorMsg.textContent = 'Error de conexión local: ' + err.message;
      pinErrorMsg.classList.remove('hidden');
    } finally {
      pinSubmitBtn.disabled = false;
    }
  });

  // Inicialización
  loadConversationsFromStorage();
  renderHistorySidebar();
  refreshAll();
})();
