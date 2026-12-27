(function () {
  'use strict';

  const CONVERSATIONS_KEY = 'ark_ai_conversations_v2';
  const LANG_KEY = 'ark_ai_lang_v1';
  const MAX_CONVERSATIONS = 40;
  const MAX_IMAGE_DATA_URL_BYTES = 5 * 1024 * 1024;
  const MAX_SESSION_DOC_BYTES = 25 * 1024 * 1024;
  const ALLOWED_PROFILES = ['strict_rag', 'code_engineer', 'field_medical', 'free_technical'];

  const I18N = {
    en: {
      'page.title': 'Ark · Offline AI & Knowledge Vault',
      'sidebar.aria': 'Navigation and history',
      'sidebar.newChat': 'New chat',
      'sidebar.modeAria': 'Workspace mode',
      'sidebar.recent': 'Recent',
      'sidebar.clear': 'Clear',
      'sidebar.clearTitle': 'Delete all local history',
      'sidebar.historyAria': 'Recent conversations',
      'sidebar.empty': 'No saved conversations',
      'sidebar.hwTitle': 'Inspect hardware, telemetry, and local network',
      'sidebar.probing': 'Probing system...',
      'sidebar.spectreNotice': 'Spectre Mode is active. Conversation history is disabled and nothing is saved to browser storage.',
      'sidebar.renameTitle': 'Rename conversation',
      'sidebar.exportTitle': 'Export conversation (.md)',
      'sidebar.deleteTitle': 'Delete conversation',
      'nav.chat': 'AI Assistant',
      'nav.search': 'Search',
      'nav.maps': 'Maps',
      'nav.kiwix': 'Kiwix',
      'topbar.toggleSidebar': 'Toggle sidebar',
      'topbar.toggleSidebarTitle': 'Show or hide sidebar',
      'topbar.agents': 'Agents / API',
      'topbar.agentsTitle': 'Connect local agents and IDEs (OpenAI-compatible API)',
      'topbar.export': 'Export',
      'topbar.exportTitle': 'Export current conversation to Markdown (.md)',
      'topbar.lan': 'Share LAN',
      'topbar.lanTitle': 'Share access on local network with QR code and PIN',
      'lang.aria': 'Language',
      'spectre.label': 'Spectre Mode',
      'spectre.tooltip': 'Zero-trace incognito session: no browser storage writes and immediate RAM purge',
      'spectre.purge': 'Purge / Clear',
      'spectre.purgeTitle': 'Immediately wipe chat, input buffer, and ephemeral RAM documents',
      'spectre.banner': 'Spectre Mode active · zero browser storage writes · instant RAM purge on clear or close',
      'model.selecting': 'Selecting model...',
      'model.dropdownAria': 'Available local models',
      'model.loading': 'Loading model catalog...',
      'model.noneStarted': 'Model not started',
      'model.noModels': 'No models (.gguf)',
      'model.emptyHint': 'No <code>*.gguf</code> files found in <code>models/</code>. You can still use Document Search without AI.',
      'model.unavailable': 'Catalog unavailable',
      'model.switching': 'Switching model...',
      'model.missingEngine': 'Missing {engine} binary in engines/',
      'model.noBinary': ' · missing binary',
      'compat.optimal': 'Optimal',
      'compat.partial': 'Partial',
      'compat.incompatible': 'Incompatible',
      'welcome.subtitle': 'Offline AI & Knowledge Vault',
      'starter.explore.title': 'Explore indexed documents',
      'starter.explore.desc': 'Summarize key topics from your local library',
      'starter.explore.prompt': 'Summarize the key points and main topics indexed in the local library.',
      'starter.cite.title': 'Cited technical lookup',
      'starter.cite.desc': 'Find verified references with exact page numbers',
      'starter.cite.prompt': 'Search the local library for verified references on my topic and cite exact filename and page.',
      'starter.code.title': 'Code or systems analysis',
      'starter.code.desc': 'Review code snippets or diagnose an error',
      'starter.code.prompt': 'Help me review a code snippet or diagnose a system issue step by step.',
      'starter.offline.title': 'Offline mode ready',
      'starter.offline.desc': 'Inspect detected hardware and local models',
      'composer.clearRam': 'Clear RAM',
      'composer.clearRamTitle': 'Remove ephemeral documents from RAM',
      'composer.attachedImage': 'Attached image',
      'composer.removeImage': 'Remove image',
      'composer.placeholder': 'Ask locally or drop PDF, MD, TXT files into RAM...',
      'composer.attachDocTitle': 'Load ephemeral document into RAM (.pdf, .md, .txt · max 25 MiB, zero USB writes)',
      'composer.attachDocAria': 'Load document into RAM',
      'composer.attachImageTitle': 'Attach image (max 5 MiB)',
      'composer.attachImageAria': 'Attach image',
      'composer.profileAria': 'Response mode',
      'composer.rag': 'Library',
      'composer.ragTitle': 'Inject verified snippets from the local SQLite library',
      'composer.stop': 'Stop generation',
      'composer.send': 'Send message',
      'profile.strict_rag': 'Documental (RAG)',
      'profile.code_engineer': 'Technical & Code',
      'profile.field_medical': 'Field Medical',
      'profile.free_technical': 'Free Assistant',
      'msg.copy': 'Copy',
      'msg.copyCode': 'Copy code',
      'msg.copied': 'Copied',
      'msg.copyErr': 'Error',
      'msg.edit': 'Edit',
      'msg.saveResend': 'Save & Send',
      'msg.cancel': 'Cancel',
      'msg.regenerate': 'Regenerate',
      'msg.thinking': 'Querying local environment...',
      'msg.queue': 'Queued for inference (#{pos})...',
      'msg.consulting': 'Consulting {count} snippet(s)...',
      'msg.consulted': '{count} snippet(s) consulted',
      'msg.stopped': '*[Generation stopped]*',
      'msg.noReply': 'No response from the local engine.',
      'msg.defaultImagePrompt': 'Analyze this image.',
      'msg.sessionTag': '[Session] ',
      'msg.errLocal': 'Local communication error: {msg}',
      'msg.errEngine': 'Error reported by the local engine.',
      'msg.newQueryTitle': 'New query',
      'msg.fallbackTitle': 'Local query',
      'search.title': 'Document Search',
      'search.subtitle': 'Instant lookup across the local SQLite index without requiring a language model.',
      'search.placeholder': 'Search local manuals and documents...',
      'search.modeAria': 'Search engine',
      'search.hybrid': 'Hybrid FTS5 + Vector',
      'search.fts': 'Exact FTS5',
      'search.limitAria': 'Result limit',
      'search.submit': 'Search',
      'search.empty': 'Enter keywords to explore indexed snippets and open the original PDF page.',
      'search.searching': 'Searching local library...',
      'search.noHits': 'No matches found for ',
      'maps.title': 'Offline Maps PMTiles',
      'maps.fileAria': 'Active PMTiles archive',
      'maps.zoomOut': 'Zoom out',
      'maps.zoomIn': 'Zoom in',
      'maps.center': 'Center',
      'maps.centerTitle': 'Center on map bounds',
      'maps.refreshTitle': 'Rescan maps/ directory',
      'maps.emptyTitle': 'Single-File Offline Maps (.pmtiles)',
      'maps.emptyDesc': 'No .pmtiles archives were found inside the portable maps/ folder. Ark serves regional or global maps read-only directly from USB using HTTP Range requests without loading the full archive into RAM.',
      'maps.step1Title': 'Copy a regional .pmtiles (v3) archive',
      'maps.step1Desc': 'Place any raster (PNG, JPEG, WebP) or vector (MVT) archive inside <usb>/maps/region.pmtiles.',
      'maps.step2Title': 'Instant partial reads (0 % external network)',
      'maps.step2Desc': 'Click Refresh to read the PMTiles v3 header and explore locally with pan and zoom.',
      'maps.canvasAria': 'Interactive offline map canvas',
      'maps.vectorNotice': 'Vector MVT archive · Offline Hilbert coverage, coordinates, and tile size inspector',
      'kiwix.title': 'Kiwix Encyclopedia',
      'kiwix.label': 'Local ZIM encyclopedia',
      'kiwix.filesCount': '{count} local ZIM archive(s)',
      'kiwix.reload': 'Reload',
      'kiwix.openTab': 'Open in tab',
      'kiwix.frameTitle': 'Local Kiwix encyclopedia',
      'common.refresh': 'Refresh',
      'common.close': 'Close',
      'common.copy': 'Copy',
      'sys.title': 'System & Hardware',
      'sys.sub': 'Local diagnostics, execution plan, and real-time telemetry',
      'sys.hwBlock': 'Detected Hardware',
      'sys.ram': 'Available / Total RAM',
      'sys.cpu': 'CPU (Physical / Logical)',
      'sys.simd': 'SIMD / Graphics',
      'sys.engineBlock': 'Engine & Inference',
      'sys.engineStatus': 'Engine Status',
      'sys.tier': 'Tier / Backend',
      'sys.model': 'Active Model',
      'sys.params': 'Parameters',
      'sys.ragBlock': 'SQLite Library',
      'sys.ragStatus': 'Index Status',
      'sys.ragMode': 'Search Mode',
      'sys.ragFile': 'File',
      'sys.telemetryBlock': 'Session Telemetry',
      'sys.speed': 'Speed',
      'sys.network': 'Runtime Network',
      'sys.networkVal': '127.0.0.1 (0 % external)',
      'sys.openLan': 'LAN Access & QR Code',
      'sys.noGpu': 'No dedicated GPU',
      'sys.standard': 'Standard',
      'sys.engineRunning': 'Running (127.0.0.1)',
      'sys.engineMissing': 'Missing assets',
      'sys.engineError': 'Error',
      'sys.ragRo': 'Read-only ({ver})',
      'sys.ragHybrid': 'Hybrid RRF + FTS5',
      'sys.ragFts': 'Lexical FTS5',
      'sys.ragMissing': 'Database missing',
      'sys.ragNoIndex': 'No index',
      'sys.kiwixActive': '{count} active ZIM(s)',
      'sys.kiwixNone': 'Not configured',
      'sys.hwSearchOnly': 'Search Mode · No LLM',
      'sys.hwEngineErr': 'Engine error',
      'sys.hwOffline': 'No local connection',
      'sys.bannerMissing': 'No LLM engine or model is active on this media. Document Search without AI is available.',
      'sys.goSearch': 'Open Search',
      'bench.title': 'Offline Local Benchmark (Read-Only)',
      'bench.sub': 'Measures sequential media read speed and hybrid SQLite FTS5 + Vector latency',
      'bench.run': 'Run benchmark',
      'bench.measuring': 'Measuring...',
      'bench.seqRead': 'Sequential read',
      'bench.notRun': 'Not run yet',
      'bench.ragLatency': 'Hybrid RAG query',
      'bench.avgSearch': 'Average per search',
      'bench.reading': 'Reading sequentially...',
      'bench.querying': 'Running hybrid queries...',
      'agents.title': 'Connect Agents & IDEs (Local OpenAI API)',
      'agents.sub': 'Compatible with Cline, Continue, OpenCode, and OpenAI clients with zero external traffic',
      'agents.copyUrl': 'Copy URL',
      'agents.tabsAria': 'Client configuration',
      'lan.title': 'Local Network Access',
      'lan.sub': 'Scan the QR code from devices on the same Wi-Fi without Internet',
      'lan.qrAria': 'LAN connection QR code',
      'lan.address': 'Local address',
      'lan.pin': 'Access PIN',
      'lan.noIp': 'Local IP not detected',
      'lan.qrLocked': 'QR available after unlocking',
      'lan.noPin': 'NO PIN (--no-auth)',
      'lan.noPinNote': 'Open access on the local network.',
      'lan.pinNote': 'Share this PIN only with trusted devices on your local network.',
      'lan.protected': 'PROTECTED',
      'lan.protectedNote': 'The 6-digit PIN is shown only on the host machine.',
      'pin.title': 'Protected Access',
      'pin.sub': 'Enter the 6-digit PIN displayed on the host machine',
      'pin.submit': 'Unlock',
      'pin.wrong': 'Incorrect PIN.',
      'export.header': '# Ark Conversation',
      'export.date': 'Date',
      'export.model': 'Model',
      'export.mode': 'Mode',
      'export.rag': 'RAG Library',
      'export.on': 'Enabled',
      'export.off': 'Disabled',
      'export.user': 'Operator',
      'export.sources': 'Sources consulted:'
    },
    es: {
      'page.title': 'Ark · Estación de conocimiento e IA local',
      'sidebar.aria': 'Navegación e historial',
      'sidebar.newChat': 'Nueva conversación',
      'sidebar.modeAria': 'Modo de trabajo',
      'sidebar.recent': 'Recientes',
      'sidebar.clear': 'Limpiar',
      'sidebar.clearTitle': 'Borrar todo el historial local',
      'sidebar.historyAria': 'Conversaciones recientes',
      'sidebar.empty': 'Sin conversaciones guardadas',
      'sidebar.hwTitle': 'Ver estado de hardware, telemetría y red local',
      'sidebar.probing': 'Inspeccionando sistema...',
      'sidebar.spectreNotice': 'Spectre Mode está activo. El historial está desactivado y no se guarda nada en el navegador.',
      'sidebar.renameTitle': 'Renombrar conversación',
      'sidebar.exportTitle': 'Exportar conversación (.md)',
      'sidebar.deleteTitle': 'Eliminar conversación',
      'nav.chat': 'Asistente IA',
      'nav.search': 'Búsqueda',
      'nav.maps': 'Mapas',
      'nav.kiwix': 'Kiwix',
      'topbar.toggleSidebar': 'Alternar barra lateral',
      'topbar.toggleSidebarTitle': 'Mostrar u ocultar barra lateral',
      'topbar.agents': 'Agentes / API',
      'topbar.agentsTitle': 'Conectar agentes locales e IDEs (API OpenAI compatible)',
      'topbar.export': 'Exportar',
      'topbar.exportTitle': 'Exportar conversación actual a Markdown (.md)',
      'topbar.lan': 'Compartir LAN',
      'topbar.lanTitle': 'Compartir acceso en red local mediante QR y PIN',
      'lang.aria': 'Idioma',
      'spectre.label': 'Spectre Mode',
      'spectre.tooltip': 'Sesión incógnito rastros cero: sin escrituras en almacenamiento y purga inmediata de RAM',
      'spectre.purge': 'Purgar / Limpiar',
      'spectre.purgeTitle': 'Borrar al instante chat, buffer de entrada y documentos efímeros en RAM',
      'spectre.banner': 'Spectre Mode activo · 0 escrituras en el navegador · purga instantánea en RAM al limpiar o cerrar',
      'model.selecting': 'Seleccionando modelo...',
      'model.dropdownAria': 'Modelos locales disponibles',
      'model.loading': 'Cargando catálogo de modelos...',
      'model.noneStarted': 'Modelo no iniciado',
      'model.noModels': 'Sin modelos (.gguf)',
      'model.emptyHint': 'No se detectaron archivos <code>*.gguf</code> en <code>models/</code>. Podés usar Búsqueda Documental sin IA.',
      'model.unavailable': 'Catálogo no disponible',
      'model.switching': 'Cambiando modelo...',
      'model.missingEngine': 'Falta binario de {engine} en engines/',
      'model.noBinary': ' · sin binario',
      'compat.optimal': 'Óptimo',
      'compat.partial': 'Parcial',
      'compat.incompatible': 'Incompatible',
      'welcome.subtitle': 'Estación de conocimiento e IA local',
      'starter.explore.title': 'Explorar documentos indexados',
      'starter.explore.desc': 'Resumir los puntos clave de la biblioteca local',
      'starter.explore.prompt': 'Resumí los puntos clave y temas principales indexados en la biblioteca local.',
      'starter.cite.title': 'Consulta técnica con citas',
      'starter.cite.desc': 'Buscar referencias específicas con página exacta',
      'starter.cite.prompt': 'Buscá en la biblioteca local referencias verificadas sobre el tema que necesito consultar y citá archivo y página exacta.',
      'starter.code.title': 'Análisis de código o sistemas',
      'starter.code.desc': 'Revisar un fragmento de código o diagnosticar un error',
      'starter.code.prompt': 'Necesito analizar un fragmento de código o diagnosticar un fallo de sistema paso a paso.',
      'starter.offline.title': 'Modo sin conexión listo',
      'starter.offline.desc': 'Consultar el estado del hardware y modelos locales',
      'composer.clearRam': 'Limpiar RAM',
      'composer.clearRamTitle': 'Eliminar documentos efímeros de la memoria RAM',
      'composer.attachedImage': 'Imagen adjunta',
      'composer.removeImage': 'Quitar imagen',
      'composer.placeholder': 'Escribí una consulta local o arrastrá PDF, MD, TXT en RAM...',
      'composer.attachDocTitle': 'Cargar documento efímero en RAM (.pdf, .md, .txt · máx. 25 MB, sin escribir en USB)',
      'composer.attachDocAria': 'Cargar documento en RAM',
      'composer.attachImageTitle': 'Adjuntar imagen (máx. 5 MiB)',
      'composer.attachImageAria': 'Adjuntar imagen',
      'composer.profileAria': 'Modo de respuesta',
      'composer.rag': 'Biblioteca',
      'composer.ragTitle': 'Inyectar fragmentos verificados de la biblioteca SQLite local',
      'composer.stop': 'Detener generación',
      'composer.send': 'Enviar consulta',
      'profile.strict_rag': 'Documental (RAG)',
      'profile.code_engineer': 'Técnico y Código',
      'profile.field_medical': 'Consulta Médica',
      'profile.free_technical': 'Asistente Libre',
      'msg.copy': 'Copiar',
      'msg.copyCode': 'Copiar código',
      'msg.copied': 'Copiado',
      'msg.copyErr': 'Error',
      'msg.edit': 'Editar',
      'msg.saveResend': 'Guardar y reenviar',
      'msg.cancel': 'Cancelar',
      'msg.regenerate': 'Regenerar',
      'msg.thinking': 'Consultando entorno local...',
      'msg.queue': 'En cola de inferencia (#{pos})...',
      'msg.consulting': 'Consultando {count} fragmentos...',
      'msg.consulted': '{count} fragmentos consultados',
      'msg.stopped': '*[Generación detenida]*',
      'msg.noReply': 'Sin respuesta del motor local.',
      'msg.defaultImagePrompt': 'Analizá esta imagen.',
      'msg.sessionTag': '[Sesión] ',
      'msg.errLocal': 'Error de comunicación local: {msg}',
      'msg.errEngine': 'Error reportado por el motor local.',
      'msg.newQueryTitle': 'Nueva consulta',
      'msg.fallbackTitle': 'Consulta local',
      'search.title': 'Búsqueda Documental',
      'search.subtitle': 'Consulta instantánea sobre el índice local SQLite sin requerir modelo de lenguaje.',
      'search.placeholder': 'Buscar en manuales y documentos locales...',
      'search.modeAria': 'Motor de búsqueda',
      'search.hybrid': 'Híbrido FTS5 + Vector',
      'search.fts': 'Exacto FTS5',
      'search.limitAria': 'Cantidad de resultados',
      'search.submit': 'Buscar',
      'search.empty': 'Ingresá términos clave para explorar fragmentos indexados y abrir su página original en PDF.',
      'search.searching': 'Buscando en la biblioteca local...',
      'search.noHits': 'Sin coincidencias para ',
      'maps.title': 'Mapas offline PMTiles',
      'maps.fileAria': 'Archivo PMTiles activo',
      'maps.zoomOut': 'Alejar',
      'maps.zoomIn': 'Acercar',
      'maps.center': 'Centrar',
      'maps.centerTitle': 'Centrar en los límites del mapa',
      'maps.refreshTitle': 'Reescanear carpeta maps/',
      'maps.emptyTitle': 'Mapas Offline en Archivo Único (.pmtiles)',
      'maps.emptyDesc': 'No se detectaron archivos .pmtiles dentro de la carpeta maps/ del medio portable. Ark sirve mapas regionales o planetarios directamente desde USB en modo solo lectura mediante peticiones HTTP Range sin cargar el archivo completo en RAM.',
      'maps.step1Title': 'Copiá un archivo regional .pmtiles (v3)',
      'maps.step1Desc': 'Ubicá cualquier archivo raster (PNG, JPEG, WebP) o vectorial (MVT) en <usb>/maps/region.pmtiles.',
      'maps.step2Title': 'Lectura parcial instantánea (0 % red externa)',
      'maps.step2Desc': 'Presioná Actualizar para leer el encabezado PMTiles v3 y explorar el mapa con desplazamiento y zoom local.',
      'maps.canvasAria': 'Lienzo interactivo de mapa offline',
      'maps.vectorNotice': 'Archivo vectorial MVT · Inspector offline de cobertura Hilbert, coordenadas y tamaño por tesela',
      'kiwix.title': 'Enciclopedia Kiwix',
      'kiwix.label': 'Enciclopedia ZIM local',
      'kiwix.filesCount': '{count} archivo(s) ZIM locales',
      'kiwix.reload': 'Recargar',
      'kiwix.openTab': 'Abrir en pestaña',
      'kiwix.frameTitle': 'Enciclopedia local Kiwix',
      'common.refresh': 'Actualizar',
      'common.close': 'Cerrar',
      'common.copy': 'Copiar',
      'sys.title': 'Sistema y Hardware',
      'sys.sub': 'Diagnóstico local, plan de ejecución y telemetría en tiempo real',
      'sys.hwBlock': 'Hardware Detectado',
      'sys.ram': 'RAM Disponible / Total',
      'sys.cpu': 'CPU (Físicos / Lógicos)',
      'sys.simd': 'SIMD / Gráficos',
      'sys.engineBlock': 'Motor e Inferencia',
      'sys.engineStatus': 'Estado Motor',
      'sys.tier': 'Tier / Backend',
      'sys.model': 'Modelo Activo',
      'sys.params': 'Parámetros',
      'sys.ragBlock': 'Biblioteca SQLite',
      'sys.ragStatus': 'Estado Índice',
      'sys.ragMode': 'Modo Búsqueda',
      'sys.ragFile': 'Archivo',
      'sys.telemetryBlock': 'Telemetría Sesión',
      'sys.speed': 'Velocidad',
      'sys.network': 'Red en Runtime',
      'sys.networkVal': '127.0.0.1 (0 % externa)',
      'sys.openLan': 'Red LAN y Código QR',
      'sys.noGpu': 'Sin GPU dedicada',
      'sys.standard': 'Estándar',
      'sys.engineRunning': 'Activo (127.0.0.1)',
      'sys.engineMissing': 'Sin activos',
      'sys.engineError': 'Error',
      'sys.ragRo': 'Solo lectura ({ver})',
      'sys.ragHybrid': 'Híbrido RRF + FTS5',
      'sys.ragFts': 'Léxico FTS5',
      'sys.ragMissing': 'Base ausente',
      'sys.ragNoIndex': 'Sin índice',
      'sys.kiwixActive': '{count} ZIM activos',
      'sys.kiwixNone': 'No configurado',
      'sys.hwSearchOnly': 'Modo Búsqueda · Sin LLM',
      'sys.hwEngineErr': 'Motor con error',
      'sys.hwOffline': 'Sin conexión local',
      'sys.bannerMissing': 'No hay un motor o modelo LLM activo en el medio. La búsqueda documental sin IA está disponible.',
      'sys.goSearch': 'Ir a Búsqueda',
      'bench.title': 'Benchmark Local Offline (Solo Lectura)',
      'bench.sub': 'Mide lectura secuencial del medio y latencia híbrida SQLite FTS5 + Vector',
      'bench.run': 'Ejecutar benchmark',
      'bench.measuring': 'Midiendo...',
      'bench.seqRead': 'Lectura secuencial',
      'bench.notRun': 'Sin ejecutar',
      'bench.ragLatency': 'Consulta híbrida RAG',
      'bench.avgSearch': 'Promedio por búsqueda',
      'bench.reading': 'Leyendo secuencialmente...',
      'bench.querying': 'Ejecutando consultas híbridas...',
      'agents.title': 'Conectar Agentes e IDEs (API OpenAI Local)',
      'agents.sub': 'Compatible con Cline, Continue, OpenCode y clientes OpenAI sin tráfico externo',
      'agents.copyUrl': 'Copiar URL',
      'agents.tabsAria': 'Configuración por cliente',
      'lan.title': 'Acceso en Red Local',
      'lan.sub': 'Escaneá el código QR desde dispositivos en la misma red Wi-Fi sin Internet',
      'lan.qrAria': 'Código QR de conexión LAN',
      'lan.address': 'Dirección local',
      'lan.pin': 'PIN de acceso',
      'lan.noIp': 'IP local no detectada',
      'lan.qrLocked': 'QR disponible tras desbloquear',
      'lan.noPin': 'SIN PIN (--no-auth)',
      'lan.noPinNote': 'Acceso abierto en la red local.',
      'lan.pinNote': 'Compartí este PIN únicamente con dispositivos de confianza en tu red local.',
      'lan.protected': 'PROTEGIDO',
      'lan.protectedNote': 'El PIN de 6 dígitos solo se muestra en la pantalla del equipo anfitrión.',
      'pin.title': 'Acceso Protegido',
      'pin.sub': 'Ingresá el PIN de 6 dígitos mostrado en el equipo anfitrión',
      'pin.submit': 'Desbloquear',
      'pin.wrong': 'PIN incorrecto.',
      'export.header': '# Conversación Ark',
      'export.date': 'Fecha',
      'export.model': 'Modelo',
      'export.mode': 'Modo',
      'export.rag': 'Biblioteca RAG',
      'export.on': 'Activa',
      'export.off': 'Desactivada',
      'export.user': 'Operador',
      'export.sources': 'Fuentes consultadas:'
    }
  };

  let currentLang = 'en';
  let spectreMode = false;
  let editingMessageIdx = null;
  let renamingConvId = null;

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

  function t(key, vars) {
    const dict = I18N[currentLang] || I18N.en;
    let out = dict[key] !== undefined ? dict[key] : (I18N.en[key] !== undefined ? I18N.en[key] : key);
    if (vars) {
      Object.keys(vars).forEach(function (k) {
        out = out.replace(new RegExp('\\{' + k + '\\}', 'g'), String(vars[k]));
      });
    }
    return out;
  }

  const appShell = document.getElementById('app-shell');
  const sidebarBackdrop = document.getElementById('sidebar-backdrop');
  const sidebarToggleBtn = document.getElementById('sidebar-toggle-btn');
  const newChatBtn = document.getElementById('new-chat-btn');
  const clearHistoryBtn = document.getElementById('clear-history-btn');
  const historyListEl = document.getElementById('history-list');

  const segChatBtn = document.getElementById('seg-chat');
  const segSearchBtn = document.getElementById('seg-search');
  const segMapsBtn = document.getElementById('seg-maps');
  const segKiwixBtn = document.getElementById('seg-kiwix');

  const viewChat = document.getElementById('view-chat');
  const viewSearch = document.getElementById('view-search');
  const viewMaps = document.getElementById('view-maps');
  const viewKiwix = document.getElementById('view-kiwix');

  const modelPicker = document.getElementById('model-picker');
  const modelPickerBtn = document.getElementById('model-picker-btn');
  const modelPickerName = document.getElementById('model-picker-name');
  const modelPickerEngine = document.getElementById('model-picker-engine');
  const modelDropdown = document.getElementById('model-dropdown');

  const spectreToggleBtn = document.getElementById('spectre-toggle-btn');
  const spectrePurgeBtn = document.getElementById('spectre-purge-btn');
  const spectreBanner = document.getElementById('spectre-banner');
  const langEnBtn = document.getElementById('lang-en-btn');
  const langEsBtn = document.getElementById('lang-es-btn');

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

  const mapsFileSelect = document.getElementById('maps-file-select');
  const mapsTypeBadge = document.getElementById('maps-type-badge');
  const mapsZoomBadge = document.getElementById('maps-zoom-badge');
  const mapsBoundsBadge = document.getElementById('maps-bounds-badge');
  const mapsZoomControls = document.getElementById('maps-zoom-controls');
  const mapsZoomOutBtn = document.getElementById('maps-zoom-out-btn');
  const mapsZoomInBtn = document.getElementById('maps-zoom-in-btn');
  const mapsCurrentZoomEl = document.getElementById('maps-current-zoom');
  const mapsResetViewBtn = document.getElementById('maps-reset-view-btn');
  const mapsReloadBtn = document.getElementById('maps-reload-btn');
  const mapsEmptyState = document.getElementById('maps-empty-state');
  const mapsStageWrap = document.getElementById('maps-stage-wrap');
  const mapsCanvas = document.getElementById('maps-canvas');
  const mapsVectorNotice = document.getElementById('maps-vector-notice');
  const mapsErrorNotice = document.getElementById('maps-error-notice');
  const mapsCoordsHud = document.getElementById('maps-coords-hud');
  const mapsAttributionHud = document.getElementById('maps-attribution-hud');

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
      { btn: segMapsBtn, pane: viewMaps, name: 'maps' },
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
    if (viewName === 'maps') {
      ensureMapsInitialized();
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
      buttonEl.textContent = ok ? t('msg.copied') : t('msg.copyErr');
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
              '<button type="button" class="code-copy-btn">' + escapeHtml(t('msg.copyCode')) + '</button>' +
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

  // Historial de conversaciones (localStorage, desactivado completamente en Spectre Mode)
  function loadLanguagePreference() {
    try {
      const saved = window.localStorage.getItem(LANG_KEY);
      if (saved === 'en' || saved === 'es') {
        currentLang = saved;
      } else {
        currentLang = 'en';
      }
    } catch (_) {
      currentLang = 'en';
    }
  }

  function applyLanguage(lang, persist) {
    currentLang = lang === 'es' ? 'es' : 'en';
    document.documentElement.lang = currentLang;
    document.title = t('page.title');

    langEnBtn.classList.toggle('active', currentLang === 'en');
    langEsBtn.classList.toggle('active', currentLang === 'es');

    document.querySelectorAll('[data-i18n]').forEach(function (el) {
      const key = el.getAttribute('data-i18n');
      if (key) el.textContent = t(key);
    });
    document.querySelectorAll('[data-i18n-placeholder]').forEach(function (el) {
      const key = el.getAttribute('data-i18n-placeholder');
      if (key) el.setAttribute('placeholder', t(key));
    });
    document.querySelectorAll('[data-i18n-title]').forEach(function (el) {
      const key = el.getAttribute('data-i18n-title');
      if (key) el.setAttribute('title', t(key));
    });
    document.querySelectorAll('[data-i18n-aria]').forEach(function (el) {
      const key = el.getAttribute('data-i18n-aria');
      if (key) el.setAttribute('aria-label', t(key));
    });
    document.querySelectorAll('[data-i18n-alt]').forEach(function (el) {
      const key = el.getAttribute('data-i18n-alt');
      if (key) el.setAttribute('alt', t(key));
    });
    document.querySelectorAll('.starter-card[data-starter-key]').forEach(function (card) {
      const k = card.getAttribute('data-starter-key');
      card.setAttribute('data-prompt', t('starter.' + k + '.prompt'));
    });

    if (persist && !spectreMode) {
      try {
        window.localStorage.setItem(LANG_KEY, currentLang);
      } catch (_) {}
    }

    renderHistorySidebar();
    renderConversationMessages();
    renderSessionDocsBar();
    renderSystemModalData();
    renderSystemModalTelemetry();
    renderIdeAgentPanel();
    if (lastLanData) renderLanModalFromCache();
    loadModels();
  }

  function loadConversationsFromStorage() {
    if (spectreMode) return;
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
    if (spectreMode) return;
    try {
      const serializable = conversations.slice(0, MAX_CONVERSATIONS).map(function (c) {
        return {
          id: c.id,
          title: c.title,
          customTitle: Boolean(c.customTitle),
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
    if (spectreMode || activeMessages.length === 0) {
      updateExportButtonVisibility();
      return;
    }

    const firstUserMsg = activeMessages.find(function (m) { return m.role === 'user'; });
    const rawTitle = firstUserMsg ? firstUserMsg.content : t('msg.newQueryTitle');
    const generatedTitle = rawTitle.replace(/\s+/g, ' ').trim().slice(0, 48) || t('msg.fallbackTitle');

    if (!activeConversationId) {
      activeConversationId = 'conv_' + Date.now() + '_' + Math.random().toString(36).slice(2, 7);
    }

    const existingIdx = conversations.findIndex(function (c) { return c.id === activeConversationId; });
    const existing = existingIdx !== -1 ? conversations[existingIdx] : null;
    const preserveTitle = existing && existing.customTitle;
    const record = {
      id: activeConversationId,
      title: preserveTitle ? existing.title : generatedTitle,
      customTitle: Boolean(preserveTitle),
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

  function purgeSpectreSession(clearServerRam) {
    if (activeAbortController) {
      activeAbortController.abort();
      activeAbortController = null;
    }
    activeConversationId = null;
    activeMessages = [];
    editingMessageIdx = null;
    renamingConvId = null;
    promptInput.value = '';
    autoResizeTextarea();
    clearPendingImage();
    sessionDocs = [];
    renderSessionDocsBar();
    messagesEl.innerHTML = '';
    renderConversationMessages();
    renderHistorySidebar();
    updateExportButtonVisibility();
    if (clearServerRam) {
      clearSessionDocs();
    }
  }

  function setSpectreMode(enabled) {
    const next = Boolean(enabled);
    if (next === spectreMode) return;
    spectreMode = next;
    appShell.classList.toggle('spectre-active', spectreMode);
    spectreToggleBtn.classList.toggle('active', spectreMode);
    spectreToggleBtn.setAttribute('aria-pressed', spectreMode ? 'true' : 'false');
    spectrePurgeBtn.classList.toggle('hidden', !spectreMode);
    spectreBanner.classList.toggle('hidden', !spectreMode);

    if (spectreMode) {
      // Enter clean ephemeral slate without touching saved localStorage history
      purgeSpectreSession(false);
    } else {
      // Leaving Spectre Mode purges ephemeral RAM & DOM traces immediately
      purgeSpectreSession(true);
      loadConversationsFromStorage();
      renderHistorySidebar();
    }
    switchView('chat', true);
  }

  function renderHistorySidebar() {
    historyListEl.innerHTML = '';
    clearHistoryBtn.classList.toggle('hidden', spectreMode || conversations.length === 0);

    if (spectreMode) {
      const notice = document.createElement('div');
      notice.className = 'spectre-sidebar-notice';
      notice.textContent = t('sidebar.spectreNotice');
      historyListEl.appendChild(notice);
      return;
    }

    if (conversations.length === 0) {
      historyListEl.innerHTML = '<div class="history-empty">' + escapeHtml(t('sidebar.empty')) + '</div>';
      return;
    }

    conversations.forEach(function (conv) {
      const row = document.createElement('div');
      row.className = 'history-item' + (conv.id === activeConversationId ? ' active' : '');

      if (renamingConvId === conv.id) {
        const input = document.createElement('input');
        input.type = 'text';
        input.className = 'history-rename-input';
        input.value = conv.title;
        input.maxLength = 80;
        const commitRename = function () {
          const nextTitle = input.value.trim();
          if (nextTitle) {
            conv.title = nextTitle;
            conv.customTitle = true;
            saveConversationsToStorage();
          }
          renamingConvId = null;
          renderHistorySidebar();
        };
        input.addEventListener('keydown', function (ev) {
          if (ev.key === 'Enter') {
            ev.preventDefault();
            commitRename();
          } else if (ev.key === 'Escape') {
            ev.preventDefault();
            renamingConvId = null;
            renderHistorySidebar();
          }
        });
        input.addEventListener('blur', commitRename);
        row.appendChild(input);
        historyListEl.appendChild(row);
        setTimeout(function () { input.focus(); input.select(); }, 10);
        return;
      }

      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'history-item-btn';
      btn.textContent = conv.title;
      btn.title = conv.title;
      btn.addEventListener('click', function () {
        loadConversation(conv.id);
      });

      const actions = document.createElement('div');
      actions.className = 'history-item-actions';

      const renameBtn = document.createElement('button');
      renameBtn.type = 'button';
      renameBtn.className = 'history-icon-btn';
      renameBtn.textContent = '✎';
      renameBtn.title = t('sidebar.renameTitle');
      renameBtn.addEventListener('click', function (ev) {
        ev.stopPropagation();
        renamingConvId = conv.id;
        renderHistorySidebar();
      });

      const expBtn = document.createElement('button');
      expBtn.type = 'button';
      expBtn.className = 'history-icon-btn';
      expBtn.textContent = '↓';
      expBtn.title = t('sidebar.exportTitle');
      expBtn.addEventListener('click', function (ev) {
        ev.stopPropagation();
        exportConversationMarkdown(conv.messages, conv.profile, conv.useRag, conv.title);
      });

      const delBtn = document.createElement('button');
      delBtn.type = 'button';
      delBtn.className = 'history-icon-btn';
      delBtn.textContent = '×';
      delBtn.title = t('sidebar.deleteTitle');
      delBtn.addEventListener('click', function (ev) {
        ev.stopPropagation();
        deleteConversation(conv.id);
      });

      actions.appendChild(renameBtn);
      actions.appendChild(expBtn);
      actions.appendChild(delBtn);
      row.appendChild(btn);
      row.appendChild(actions);
      historyListEl.appendChild(row);
    });
  }

  function loadConversation(convId) {
    if (spectreMode) return;
    const found = conversations.find(function (c) { return c.id === convId; });
    if (!found) return;
    if (activeAbortController) {
      activeAbortController.abort();
    }

    activeConversationId = found.id;
    editingMessageIdx = null;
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
    if (spectreMode) {
      purgeSpectreSession(true);
      switchView('chat', true);
      setTimeout(function () { promptInput.focus(); }, 30);
      return;
    }
    if (activeAbortController) {
      activeAbortController.abort();
    }
    activeConversationId = null;
    editingMessageIdx = null;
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
      const prefix = fromSession ? t('msg.sessionTag') : '';
      link.textContent = prefix + (src.filename || src.rel_path || 'document') + pageLabel;
      link.title = src.citation || src.rel_path || '';
      container.appendChild(link);
    });
  }

  function createAssistantMessageDom(initialState, msgIdx) {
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

    const actionsEl = document.createElement('div');
    actionsEl.className = 'msg-actions';

    statusChip.addEventListener('click', function () {
      if (!citationsEl.classList.contains('hidden')) {
        citationsEl.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
      }
    });

    row.appendChild(head);
    row.appendChild(statusChip);
    row.appendChild(bodyEl);
    row.appendChild(citationsEl);
    row.appendChild(actionsEl);

    if (initialState && initialState.isError) {
      bodyEl.className = 'msg-error-box';
      bodyEl.textContent = initialState.content || '';
    } else if (initialState && initialState.content) {
      renderMarkdownInto(bodyEl, initialState.content);
    }

    if (initialState && Array.isArray(initialState.sources) && initialState.sources.length > 0) {
      renderCitationsRow(citationsEl, initialState.sources);
      statusChip.classList.remove('hidden');
      statusChip.textContent = t('msg.consulted', { count: initialState.sources.length });
    }

    if (initialState && typeof msgIdx === 'number') {
      const copyBtn = document.createElement('button');
      copyBtn.type = 'button';
      copyBtn.className = 'msg-action-btn';
      copyBtn.textContent = t('msg.copy');
      copyBtn.addEventListener('click', function () {
        copyToClipboard(initialState.content || '', copyBtn);
      });
      actionsEl.appendChild(copyBtn);

      const isLastAssistant = msgIdx === activeMessages.length - 1;
      if (isLastAssistant && !activeAbortController) {
        const regenBtn = document.createElement('button');
        regenBtn.type = 'button';
        regenBtn.className = 'msg-action-btn';
        regenBtn.textContent = t('msg.regenerate');
        regenBtn.addEventListener('click', function () {
          regenerateLastAssistantReply();
        });
        actionsEl.appendChild(regenBtn);
      }
    }

    return { row: row, statusChip: statusChip, bodyEl: bodyEl, citationsEl: citationsEl, actionsEl: actionsEl };
  }

  function renderConversationMessages() {
    const hasMessages = activeMessages.length > 0;
    welcomeState.classList.toggle('hidden', hasMessages);
    messagesEl.classList.toggle('hidden', !hasMessages);
    messagesEl.innerHTML = '';

    if (!hasMessages) return;

    activeMessages.forEach(function (msg, idx) {
      if (msg.role === 'user') {
        const row = document.createElement('div');
        row.className = 'msg-row user';

        if (editingMessageIdx === idx) {
          const editBox = document.createElement('div');
          editBox.className = 'msg-edit-box';

          const ta = document.createElement('textarea');
          ta.className = 'msg-edit-textarea';
          ta.value = msg.content;

          const btnRow = document.createElement('div');
          btnRow.className = 'msg-edit-actions';

          const cancelBtn = document.createElement('button');
          cancelBtn.type = 'button';
          cancelBtn.className = 'msg-edit-cancel-btn';
          cancelBtn.textContent = t('msg.cancel');
          cancelBtn.addEventListener('click', function () {
            editingMessageIdx = null;
            renderConversationMessages();
          });

          const saveBtn = document.createElement('button');
          saveBtn.type = 'button';
          saveBtn.className = 'msg-edit-save-btn';
          saveBtn.textContent = t('msg.saveResend');
          saveBtn.addEventListener('click', function () {
            const nextText = ta.value.trim();
            if (!nextText && !msg.imageDataUrl) return;
            submitEditedUserMessage(idx, nextText);
          });

          ta.addEventListener('keydown', function (ev) {
            if (ev.key === 'Escape') {
              ev.preventDefault();
              editingMessageIdx = null;
              renderConversationMessages();
            } else if ((ev.metaKey || ev.ctrlKey) && ev.key === 'Enter') {
              ev.preventDefault();
              const nextText = ta.value.trim();
              if (nextText || msg.imageDataUrl) {
                submitEditedUserMessage(idx, nextText);
              }
            }
          });

          btnRow.appendChild(cancelBtn);
          btnRow.appendChild(saveBtn);
          editBox.appendChild(ta);
          editBox.appendChild(btnRow);
          row.appendChild(editBox);
          messagesEl.appendChild(row);
          setTimeout(function () { ta.focus(); }, 10);
          return;
        }

        const pill = document.createElement('div');
        pill.className = 'msg-user-pill';
        pill.textContent = msg.content;
        if (msg.imageDataUrl && msg.imageDataUrl.indexOf('data:image/') === 0) {
          const img = document.createElement('img');
          img.className = 'msg-user-thumb';
          img.src = msg.imageDataUrl;
          img.alt = t('composer.attachedImage');
          pill.appendChild(img);
        }

        const actions = document.createElement('div');
        actions.className = 'msg-actions';

        const copyBtn = document.createElement('button');
        copyBtn.type = 'button';
        copyBtn.className = 'msg-action-btn';
        copyBtn.textContent = t('msg.copy');
        copyBtn.addEventListener('click', function () {
          copyToClipboard(msg.content || '', copyBtn);
        });

        const editBtn = document.createElement('button');
        editBtn.type = 'button';
        editBtn.className = 'msg-action-btn';
        editBtn.textContent = t('msg.edit');
        editBtn.disabled = Boolean(activeAbortController);
        editBtn.addEventListener('click', function () {
          if (activeAbortController) return;
          editingMessageIdx = idx;
          renderConversationMessages();
        });

        actions.appendChild(copyBtn);
        actions.appendChild(editBtn);
        row.appendChild(pill);
        row.appendChild(actions);
        messagesEl.appendChild(row);
      } else {
        const dom = createAssistantMessageDom(msg, idx);
        messagesEl.appendChild(dom.row);
      }
    });

    chatScroll.scrollTop = chatScroll.scrollHeight;
  }

  function submitEditedUserMessage(idx, newText) {
    if (activeAbortController) {
      activeAbortController.abort();
    }
    const prev = activeMessages[idx];
    const preservedImg = prev ? (prev.imageDataUrl || null) : null;
    editingMessageIdx = null;
    activeMessages = activeMessages.slice(0, idx);
    sendChatPrompt(newText, preservedImg);
  }

  function regenerateLastAssistantReply() {
    if (activeAbortController || activeMessages.length === 0) return;
    if (activeMessages[activeMessages.length - 1].role === 'assistant') {
      activeMessages.pop();
    }
    const lastUser = activeMessages.slice().reverse().find(function (m) { return m.role === 'user'; });
    if (!lastUser) {
      renderConversationMessages();
      return;
    }
    editingMessageIdx = null;
    renderConversationMessages();
    streamAssistantReply(lastUser.imageDataUrl || null);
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
    const effectiveText = cleanText || t('msg.defaultImagePrompt');

    editingMessageIdx = null;
    activeMessages.push({
      role: 'user',
      content: effectiveText,
      imageDataUrl: imageDataUrl || null,
      hasImage: Boolean(imageDataUrl)
    });

    renderConversationMessages();
    await streamAssistantReply(imageDataUrl || null);
  }

  async function streamAssistantReply(imageDataUrl) {
    const assistantDom = createAssistantMessageDom(null, null);
    assistantDom.statusChip.classList.remove('hidden');
    assistantDom.statusChip.innerHTML = '<span class="msg-thinking-dot"></span><span>' + escapeHtml(t('msg.thinking')) + '</span>';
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
            '<span class="msg-thinking-dot"></span><span>' + escapeHtml(t('msg.queue', { pos: pos })) + '</span>';
        }
      } else if (evt.event === 'sources') {
        if (Array.isArray(payload) && payload.length > 0) {
          capturedSources = payload;
          renderCitationsRow(assistantDom.citationsEl, payload);
          assistantDom.statusChip.innerHTML =
            '<span class="msg-thinking-dot"></span><span>' + escapeHtml(t('msg.consulting', { count: payload.length })) + '</span>';
        }
      } else if (evt.event === 'token') {
        if (typeof payload.content === 'string') {
          if (!receivedAnyToken) {
            receivedAnyToken = true;
            if (capturedSources && capturedSources.length > 0) {
              assistantDom.statusChip.textContent = t('msg.consulted', { count: capturedSources.length });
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
        const errMsg = payload.error || t('msg.errEngine');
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
        showPinOverlay(t('pin.sub'));
        return;
      }

      if (!res.ok || !res.body) {
        const errPayload = await res.json().catch(function () { return {}; });
        const msg = errPayload.error || ('HTTP ' + res.status);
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
          activeMessages.push({
            role: 'assistant',
            content: accumulated,
            sources: capturedSources
          });
        } else {
          activeMessages.push({
            role: 'assistant',
            content: t('msg.noReply'),
            sources: capturedSources
          });
        }
        upsertCurrentConversation();
      }
    } catch (err) {
      assistantDom.statusChip.classList.add('hidden');
      if (err && err.name === 'AbortError') {
        if (accumulated.length > 0) {
          accumulated += '\n\n' + t('msg.stopped');
          activeMessages.push({
            role: 'assistant',
            content: accumulated,
            sources: capturedSources
          });
          upsertCurrentConversation();
        }
      } else {
        const msg = t('msg.errLocal', { msg: err.message });
        activeMessages.push({ role: 'assistant', content: msg, isError: true });
        upsertCurrentConversation();
      }
    } finally {
      activeAbortController = null;
      setStreamingUi(false);
      renderConversationMessages();
      updateExportButtonVisibility();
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
    searchResultsEl.innerHTML = '<div class="search-empty">' + escapeHtml(t('search.searching')) + '</div>';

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
          '<div class="search-empty">' + escapeHtml(t('search.noHits')) + '<strong>' + escapeHtml(query) + '</strong>.</div>';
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
        const prefix = fromSession ? t('msg.sessionTag') : '';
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
    if (compat === 'Optimal') return { cls: 'pill-badge ok', label: t('compat.optimal') };
    if (compat === 'Partial') return { cls: 'pill-badge warn', label: t('compat.partial') };
    return { cls: 'pill-badge err', label: t('compat.incompatible') };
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
        modelPickerName.textContent = t('model.noneStarted');
        modelPickerEngine.classList.add('hidden');
      } else {
        modelPickerName.textContent = t('model.noModels');
        modelPickerEngine.classList.add('hidden');
      }

      modelDropdown.innerHTML = '';
      if (models.length === 0) {
        modelDropdown.innerHTML = '<div class="model-dropdown-empty">' + t('model.emptyHint') + '</div>';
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
        engBadge.textContent = engineName + (engineMissing ? t('model.noBinary') : '');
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
          ? t('model.missingEngine', { engine: engineName })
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
      modelPickerName.textContent = t('model.unavailable');
    }
  }

  async function switchActiveModel(filename) {
    if (activeAbortController) {
      activeAbortController.abort();
    }
    modelPickerName.textContent = t('model.switching');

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
      btn.textContent = t('sys.goSearch');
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
        hwStatusLabel.textContent = t('sys.hwSearchOnly');
        showStatusBanner('warn', t('sys.bannerMissing'), true);
        if (!initialStatusChecked && !userSelectedView && activeMessages.length === 0) {
          switchView('search', false);
        }
      } else if (data.engine_status && data.engine_status.Error) {
        hwStatusDot.className = 'status-dot err';
        hwStatusLabel.textContent = t('sys.hwEngineErr');
        showStatusBanner('err', data.engine_status.Error, true);
      }

      initialStatusChecked = true;

      // Kiwix
      if (data.kiwix_status && data.kiwix_status.Ready) {
        const count = (data.kiwix_status.Ready.zim_files || []).length;
        segKiwixBtn.classList.remove('hidden');
        kiwixFilesLabel.textContent = t('kiwix.filesCount', { count: count });
      } else {
        segKiwixBtn.classList.add('hidden');
      }

      renderSystemModalData();
    } catch (err) {
      hwStatusDot.className = 'status-dot err';
      hwStatusLabel.textContent = t('sys.hwOffline');
      showStatusBanner('err', err.message, false);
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
    document.getElementById('sys-features').textContent = feats || t('sys.standard');
    document.getElementById('sys-gpu').textContent = hw.gpus && hw.gpus.length > 0
      ? hw.gpus.map(function (g) { return g.name + ' (' + g.vram_mb + ' MB)'; }).join(', ')
      : t('sys.noGpu');

    if (data.engine_status === 'Running') {
      document.getElementById('sys-engine-status').textContent = t('sys.engineRunning');
      sysDiagnosticNote.classList.add('hidden');
    } else if (data.engine_status && data.engine_status.MissingAssets) {
      const m = data.engine_status.MissingAssets;
      document.getElementById('sys-engine-status').textContent = t('sys.engineMissing');
      sysDiagnosticNote.classList.remove('hidden');
      sysDiagnosticNote.textContent = m.expected_engine + '\n' + m.expected_model;
    } else if (data.engine_status && data.engine_status.Error) {
      document.getElementById('sys-engine-status').textContent = t('sys.engineError');
      sysDiagnosticNote.classList.remove('hidden');
      sysDiagnosticNote.textContent = String(data.engine_status.Error);
    }

    document.getElementById('sys-tier').textContent = plan.tier + ' / ' + plan.backend;
    document.getElementById('sys-model').textContent = data.active_model || plan.recommended_model;
    document.getElementById('sys-params').textContent =
      plan.threads + 't · -ngl ' + plan.gpu_layers + ' · -c ' + plan.context_size;

    if (data.rag_status && data.rag_status.Ready) {
      const ver = data.rag_schema_version ? ('v' + data.rag_schema_version) : 'RO';
      document.getElementById('sys-rag-status').textContent = t('sys.ragRo', { ver: ver });
      document.getElementById('sys-rag-mode').textContent = data.hybrid_search_available
        ? t('sys.ragHybrid')
        : t('sys.ragFts');
      document.getElementById('sys-rag-path').textContent = data.rag_status.Ready.db_path;
    } else if (data.rag_status && data.rag_status.MissingDb) {
      document.getElementById('sys-rag-status').textContent = t('sys.ragMissing');
      document.getElementById('sys-rag-mode').textContent = t('sys.ragNoIndex');
      document.getElementById('sys-rag-path').textContent = data.rag_status.MissingDb.expected_db;
    }

    if (data.kiwix_status && data.kiwix_status.Ready) {
      document.getElementById('sys-kiwix-status').textContent =
        t('sys.kiwixActive', { count: (data.kiwix_status.Ready.zim_files || []).length });
    } else {
      document.getElementById('sys-kiwix-status').textContent = t('sys.kiwixNone');
    }
  }

  function renderLanModalFromCache() {
    if (!lastLanData) return;
    const info = lastLanData;
    const enabled = Boolean(info.lan_enabled);
    lanShareBtn.classList.toggle('hidden', !enabled);
    openLanFromSysBtn.classList.toggle('hidden', !enabled);
    if (!enabled) return;

    lanUrlText.textContent = info.url || t('lan.noIp');
    if (info.qr_svg) {
      lanQrContainer.innerHTML = info.qr_svg;
    } else {
      lanQrContainer.innerHTML = '<div class="search-empty">' + escapeHtml(t('lan.qrLocked')) + '</div>';
    }

    if (!info.auth_required) {
      lanPinText.textContent = t('lan.noPin');
      lanPinNote.textContent = t('lan.noPinNote');
    } else if (info.pin_hint) {
      lanPinText.textContent = info.pin_hint;
      lanPinNote.textContent = t('lan.pinNote');
    } else {
      lanPinText.textContent = t('lan.protected');
      lanPinNote.textContent = t('lan.protectedNote');
    }
  }

  async function loadLanInfo() {
    try {
      const res = await fetch('/api/lan-info');
      if (!res.ok) return;
      lastLanData = await res.json();
      renderLanModalFromCache();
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
    exportConversationMarkdown(
      activeMessages,
      promptProfileSelect.value,
      useRagCheckbox.checked,
      null
    );
  }

  function exportConversationMarkdown(msgs, profileVal, useRagVal, titleOverride) {
    if (!Array.isArray(msgs) || msgs.length === 0) return;
    const now = new Date();
    const stampFile =
      now.getFullYear() + padTwo(now.getMonth() + 1) + padTwo(now.getDate()) +
      '-' + padTwo(now.getHours()) + padTwo(now.getMinutes());
    const stampHuman =
      now.getFullYear() + '-' + padTwo(now.getMonth() + 1) + '-' + padTwo(now.getDate()) +
      ' ' + padTwo(now.getHours()) + ':' + padTwo(now.getMinutes());

    const heading = titleOverride ? ('# ' + titleOverride) : t('export.header');
    const profileLabel = t('profile.' + (profileVal || promptProfileSelect.value));
    const lines = [
      heading,
      '',
      '- **' + t('export.date') + ':** ' + stampHuman,
      '- **' + t('export.model') + ':** `' + (modelPickerName.textContent || 'N/A') + '`',
      '- **' + t('export.mode') + ':** ' + profileLabel,
      '- **' + t('export.rag') + ':** ' + (useRagVal ? t('export.on') : t('export.off')),
      '',
      '---',
      ''
    ];

    msgs.forEach(function (m, idx) {
      lines.push('## ' + (idx + 1) + '. ' + (m.role === 'user' ? t('export.user') : 'Ark'));
      lines.push('');
      lines.push(m.content || '');
      lines.push('');
      if (Array.isArray(m.sources) && m.sources.length > 0) {
        lines.push('**' + t('export.sources') + '**');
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
    a.download = 'ark-session-' + stampFile + '.md';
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
      chip.textContent = t('msg.sessionTag') + doc.filename + ' · ' + doc.chunks_count + ' ch.';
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
    runBenchmarkBtn.textContent = t('bench.measuring');
    benchUsbDetailEl.textContent = t('bench.reading');
    benchRagDetailEl.textContent = t('bench.querying');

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
      runBenchmarkBtn.textContent = t('bench.run');
    }
  }

  async function refreshAll() {
    await Promise.all([
      loadLanInfo(),
      loadStatus(),
      loadModels(),
      loadTelemetry(),
      loadSessionDocs(),
      loadMapsCatalog(false)
    ]);
    renderIdeAgentPanel();
  }

  // =========================================================================
  // Lector PMTiles v3 en JS Puro + Visor Interactivo Pan/Zoom (0 % Red Externa)
  // =========================================================================
  const PMTILES_HEADER_BYTES = 127;
  const PMTILES_INITIAL_RANGE_BYTES = 16384;
  const MAP_TILE_SIZE = 256;
  const MAX_MERCATOR_LAT = 85.05112878;
  const MAX_TILE_CACHE_ENTRIES = 240;

  let mapsFiles = [];
  let mapsInitialized = false;
  let activePmArchive = null;
  let mapView = {
    zoom: 2,
    centerLon: 0,
    centerLat: 0,
    dragging: false,
    lastClientX: 0,
    lastClientY: 0,
    rafPending: false
  };
  let rasterTileCache = new Map();
  let vectorEntryCache = new Map();

  function clampNum(val, minVal, maxVal) {
    return Math.max(minVal, Math.min(maxVal, val));
  }

  function lonToNormX(lon) {
    return (lon + 180) / 360;
  }

  function latToNormY(lat) {
    const clamped = clampNum(lat, -MAX_MERCATOR_LAT, MAX_MERCATOR_LAT);
    const rad = (clamped * Math.PI) / 180;
    const sin = Math.sin(rad);
    return 0.5 - Math.log((1 + sin) / (1 - sin)) / (4 * Math.PI);
  }

  function normXToLon(nx) {
    const wrapped = ((nx % 1) + 1) % 1;
    return wrapped * 360 - 180;
  }

  function normYToLat(ny) {
    const clamped = clampNum(ny, 0, 1);
    const n = Math.PI - 2 * Math.PI * clamped;
    return (180 / Math.PI) * Math.atan(0.5 * (Math.exp(n) - Math.exp(-n)));
  }

  function readUint64LE(view, offset) {
    const lo = view.getUint32(offset, true);
    const hi = view.getUint32(offset + 4, true);
    return hi * 4294967296 + lo;
  }

  function tileTypeLabel(code) {
    if (code === 1) return 'Vector MVT';
    if (code === 2) return 'Raster PNG';
    if (code === 3) return 'Raster JPEG';
    if (code === 4) return 'Raster WebP';
    if (code === 5) return 'Raster AVIF';
    return 'Tipo ' + code;
  }

  function tileMimeForType(code) {
    if (code === 2) return 'image/png';
    if (code === 3) return 'image/jpeg';
    if (code === 4) return 'image/webp';
    if (code === 5) return 'image/avif';
    return 'application/octet-stream';
  }

  function isRasterTileType(code) {
    return code === 2 || code === 3 || code === 4 || code === 5;
  }

  function stripHtmlTagsToPlain(raw) {
    return String(raw || '')
      .replace(/<[^>]*>/g, ' ')
      .replace(/\s+/g, ' ')
      .trim();
  }

  function parsePmTilesV3Header(uint8) {
    if (!uint8 || uint8.byteLength < PMTILES_HEADER_BYTES) {
      throw new Error('Encabezado incompleto (< 127 bytes).');
    }
    const magic = String.fromCharCode(
      uint8[0], uint8[1], uint8[2], uint8[3], uint8[4], uint8[5], uint8[6]
    );
    if (magic !== 'PMTiles') {
      throw new Error('Firma inválida: el archivo no comienza con magic "PMTiles".');
    }
    const view = new DataView(uint8.buffer, uint8.byteOffset, uint8.byteLength);
    const specVersion = view.getUint8(7);
    if (specVersion !== 3) {
      throw new Error('Versión PMTiles v' + specVersion + ' no soportada (se requiere PMTiles v3).');
    }

    const minZoom = view.getUint8(100);
    const maxZoom = Math.max(minZoom, view.getUint8(101));
    const minLon = view.getInt32(102, true) / 1e7;
    const minLat = view.getInt32(106, true) / 1e7;
    const maxLon = view.getInt32(110, true) / 1e7;
    const maxLat = view.getInt32(114, true) / 1e7;
    const rawCenterZoom = view.getUint8(118);
    const rawCenterLon = view.getInt32(119, true) / 1e7;
    const rawCenterLat = view.getInt32(123, true) / 1e7;

    return {
      specVersion: specVersion,
      rootDirOffset: readUint64LE(view, 8),
      rootDirLength: readUint64LE(view, 16),
      jsonMetadataOffset: readUint64LE(view, 24),
      jsonMetadataLength: readUint64LE(view, 32),
      leafDirsOffset: readUint64LE(view, 40),
      leafDirsLength: readUint64LE(view, 48),
      tileDataOffset: readUint64LE(view, 56),
      tileDataLength: readUint64LE(view, 64),
      addressedTilesCount: readUint64LE(view, 72),
      tileEntriesCount: readUint64LE(view, 80),
      tileContentsCount: readUint64LE(view, 88),
      clustered: view.getUint8(96) === 1,
      internalCompression: view.getUint8(97),
      tileCompression: view.getUint8(98),
      tileType: view.getUint8(99),
      minZoom: minZoom,
      maxZoom: maxZoom,
      minLon: minLon,
      minLat: minLat,
      maxLon: maxLon,
      maxLat: maxLat,
      centerZoom: rawCenterZoom >= minZoom && rawCenterZoom <= maxZoom
        ? rawCenterZoom
        : Math.round((minZoom + maxZoom) / 2),
      centerLon: (rawCenterLon >= minLon && rawCenterLon <= maxLon)
        ? rawCenterLon
        : (minLon + maxLon) / 2,
      centerLat: (rawCenterLat >= minLat && rawCenterLat <= maxLat)
        ? rawCenterLat
        : (minLat + maxLat) / 2
    };
  }

  function readVarint(buf, state) {
    let val = 0;
    let factor = 1;
    while (state.pos < buf.length) {
      const b = buf[state.pos++];
      val += (b & 0x7f) * factor;
      if (b < 0x80) return val;
      factor *= 128;
    }
    return val;
  }

  function deserializePmDirectory(bytes) {
    const state = { pos: 0 };
    const n = readVarint(bytes, state);
    const entries = new Array(n);
    let lastId = 0;

    for (let i = 0; i < n; i++) {
      lastId += readVarint(bytes, state);
      entries[i] = { tileId: lastId, offset: 0, length: 0, runLength: 0 };
    }
    for (let i = 0; i < n; i++) {
      entries[i].runLength = readVarint(bytes, state);
    }
    for (let i = 0; i < n; i++) {
      entries[i].length = readVarint(bytes, state);
    }
    for (let i = 0; i < n; i++) {
      const rawOffset = readVarint(bytes, state);
      if (i > 0 && rawOffset === 0) {
        entries[i].offset = entries[i - 1].offset + entries[i - 1].length;
      } else {
        entries[i].offset = rawOffset - 1;
      }
    }
    return entries;
  }

  function findPmDirectoryEntry(entries, tileId) {
    let lo = 0;
    let hi = entries.length - 1;
    let idx = -1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (entries[mid].tileId <= tileId) {
        idx = mid;
        lo = mid + 1;
      } else {
        hi = mid - 1;
      }
    }
    if (idx < 0) return null;
    const candidate = entries[idx];
    if (candidate.runLength === 0) {
      return candidate;
    }
    if (tileId < candidate.tileId + candidate.runLength) {
      return candidate;
    }
    return null;
  }

  function rotateHilbert(n, xy, rx, ry) {
    if (ry === 0) {
      if (rx === 1) {
        xy[0] = n - 1 - xy[0];
        xy[1] = n - 1 - xy[1];
      }
      const tmp = xy[0];
      xy[0] = xy[1];
      xy[1] = tmp;
    }
  }

  function zxyToPmTileId(z, x, y) {
    if (z <= 0) return 0;
    const base = (Math.pow(4, z) - 1) / 3;
    const xy = [x, y];
    let acc = 0;
    for (let s = Math.pow(2, z - 1); s >= 1; s = Math.floor(s / 2)) {
      const rx = (Math.floor(xy[0] / s) % 2) === 1 ? 1 : 0;
      const ry = (Math.floor(xy[1] / s) % 2) === 1 ? 1 : 0;
      acc += (s * s) * ((3 * rx) ^ ry);
      xy[0] = xy[0] % s;
      xy[1] = xy[1] % s;
      rotateHilbert(s, xy, rx, ry);
    }
    return base + acc;
  }

  async function decompressPmBytes(uint8, compressionCode) {
    if (!uint8 || uint8.byteLength === 0 || compressionCode === 1 || compressionCode === 0) {
      return uint8;
    }
    if (compressionCode === 2) {
      if (typeof DecompressionStream !== 'function') {
        throw new Error('Este navegador no incluye DecompressionStream("gzip") para descomprimir el directorio PMTiles.');
      }
      const ds = new DecompressionStream('gzip');
      const stream = new Blob([uint8]).stream().pipeThrough(ds);
      const ab = await new Response(stream).arrayBuffer();
      return new Uint8Array(ab);
    }
    throw new Error('Compresión PMTiles código ' + compressionCode + ' no soportada en el visor liviano.');
  }

  async function fetchPmByteRange(filename, startOffset, byteLength, totalSize) {
    if (byteLength <= 0 || (typeof totalSize === 'number' && startOffset >= totalSize)) {
      return new Uint8Array(0);
    }
    const maxEnd = typeof totalSize === 'number' && totalSize > 0
      ? Math.min(totalSize - 1, startOffset + byteLength - 1)
      : (startOffset + byteLength - 1);
    if (maxEnd < startOffset) {
      return new Uint8Array(0);
    }

    const res = await fetch('/api/maps/' + encodeURIComponent(filename), {
      headers: { 'Range': 'bytes=' + startOffset + '-' + maxEnd }
    });
    if (res.status === 401) {
      showPinOverlay('Ingresá el PIN para consultar mapas offline.');
      throw new Error('Autenticación LAN requerida.');
    }
    if (res.status !== 206 && res.status !== 200) {
      throw new Error('HTTP ' + res.status + ' al leer rango ' + startOffset + '-' + maxEnd);
    }
    const buf = await res.arrayBuffer();
    if (res.status === 200 && (startOffset > 0 || buf.byteLength > (maxEnd - startOffset + 1))) {
      return new Uint8Array(buf.slice(startOffset, maxEnd + 1));
    }
    return new Uint8Array(buf);
  }

  async function openPmTilesArchive(fileMeta) {
    const filename = fileMeta.filename;
    const sizeBytes = fileMeta.size_bytes;
    const initialLen = Math.min(sizeBytes, PMTILES_INITIAL_RANGE_BYTES);
    const initialChunk = await fetchPmByteRange(filename, 0, initialLen, sizeBytes);
    const header = parsePmTilesV3Header(initialChunk);

    let rawRootBytes;
    const rootEnd = header.rootDirOffset + header.rootDirLength;
    if (header.rootDirLength > 0 && rootEnd <= initialChunk.byteLength) {
      rawRootBytes = initialChunk.subarray(header.rootDirOffset, rootEnd);
    } else if (header.rootDirLength > 0) {
      rawRootBytes = await fetchPmByteRange(
        filename,
        header.rootDirOffset,
        header.rootDirLength,
        sizeBytes
      );
    } else {
      rawRootBytes = new Uint8Array(0);
    }

    const rootDecoded = await decompressPmBytes(rawRootBytes, header.internalCompression);
    const rootEntries = rootDecoded.byteLength > 0 ? deserializePmDirectory(rootDecoded) : [];

    let metadata = {};
    if (header.jsonMetadataLength > 0 && header.jsonMetadataLength <= 262144) {
      try {
        let rawMetaBytes;
        const metaEnd = header.jsonMetadataOffset + header.jsonMetadataLength;
        if (metaEnd <= initialChunk.byteLength) {
          rawMetaBytes = initialChunk.subarray(header.jsonMetadataOffset, metaEnd);
        } else {
          rawMetaBytes = await fetchPmByteRange(
            filename,
            header.jsonMetadataOffset,
            header.jsonMetadataLength,
            sizeBytes
          );
        }
        const metaDecoded = await decompressPmBytes(rawMetaBytes, header.internalCompression);
        const jsonText = new TextDecoder('utf-8').decode(metaDecoded);
        const parsed = JSON.parse(jsonText);
        if (parsed && typeof parsed === 'object') {
          metadata = parsed;
        }
      } catch (_) {
        metadata = {};
      }
    }

    return {
      filename: filename,
      sizeBytes: sizeBytes,
      header: header,
      rootEntries: rootEntries,
      leafCache: new Map(),
      leafInflight: new Map(),
      metadata: metadata
    };
  }

  async function resolvePmTileLocation(archive, z, x, y) {
    const tileId = zxyToPmTileId(z, x, y);
    let dirEntries = archive.rootEntries;

    for (let depth = 0; depth < 4; depth++) {
      const entry = findPmDirectoryEntry(dirEntries, tileId);
      if (!entry) return null;
      if (entry.runLength > 0) {
        return {
          tileId: tileId,
          offset: archive.header.tileDataOffset + entry.offset,
          length: entry.length
        };
      }

      const leafKey = entry.offset + ':' + entry.length;
      let leafEntries = archive.leafCache.get(leafKey);
      if (!leafEntries) {
        let pending = archive.leafInflight.get(leafKey);
        if (!pending) {
          pending = (async function () {
            const rawLeaf = await fetchPmByteRange(
              archive.filename,
              archive.header.leafDirsOffset + entry.offset,
              entry.length,
              archive.sizeBytes
            );
            const decLeaf = await decompressPmBytes(rawLeaf, archive.header.internalCompression);
            return deserializePmDirectory(decLeaf);
          })();
          archive.leafInflight.set(leafKey, pending);
        }
        try {
          leafEntries = await pending;
          if (archive.leafCache.size > 48) {
            const oldestKey = archive.leafCache.keys().next().value;
            archive.leafCache.delete(oldestKey);
          }
          archive.leafCache.set(leafKey, leafEntries);
        } finally {
          archive.leafInflight.delete(leafKey);
        }
      }
      dirEntries = leafEntries;
    }

    return null;
  }

  function decodeBlobToDrawable(blob) {
    if (typeof createImageBitmap === 'function') {
      return createImageBitmap(blob);
    }
    return new Promise(function (resolve, reject) {
      const url = URL.createObjectURL(blob);
      const img = new Image();
      img.onload = function () {
        URL.revokeObjectURL(url);
        resolve(img);
      };
      img.onerror = function () {
        URL.revokeObjectURL(url);
        reject(new Error('No se pudo decodificar imagen de tesela.'));
      };
      img.src = url;
    });
  }

  function rememberRasterTile(key, record) {
    if (rasterTileCache.has(key)) {
      rasterTileCache.delete(key);
    } else if (rasterTileCache.size >= MAX_TILE_CACHE_ENTRIES) {
      const oldestKey = rasterTileCache.keys().next().value;
      const oldestVal = rasterTileCache.get(oldestKey);
      if (oldestVal && oldestVal.img && typeof oldestVal.img.close === 'function') {
        try { oldestVal.img.close(); } catch (_) {}
      }
      rasterTileCache.delete(oldestKey);
    }
    rasterTileCache.set(key, record);
  }

  async function requestRasterTile(archive, z, x, y) {
    const key = archive.filename + ':' + z + '/' + x + '/' + y;
    if (rasterTileCache.has(key)) return;
    rememberRasterTile(key, { state: 'loading', img: null });

    try {
      const loc = await resolvePmTileLocation(archive, z, x, y);
      if (!loc || loc.length === 0) {
        rememberRasterTile(key, { state: 'empty', img: null });
        scheduleMapRedraw();
        return;
      }
      const rawBytes = await fetchPmByteRange(
        archive.filename,
        loc.offset,
        loc.length,
        archive.sizeBytes
      );
      const tileBytes = await decompressPmBytes(rawBytes, archive.header.tileCompression);
      const blob = new Blob([tileBytes], { type: tileMimeForType(archive.header.tileType) });
      const drawable = await decodeBlobToDrawable(blob);
      rememberRasterTile(key, { state: 'loaded', img: drawable });
    } catch (_) {
      rememberRasterTile(key, { state: 'error', img: null });
    }
    scheduleMapRedraw();
  }

  async function requestVectorTilePresence(archive, z, x, y) {
    const key = archive.filename + ':' + z + '/' + x + '/' + y;
    if (vectorEntryCache.has(key)) return;
    if (vectorEntryCache.size >= MAX_TILE_CACHE_ENTRIES * 2) {
      const firstKey = vectorEntryCache.keys().next().value;
      vectorEntryCache.delete(firstKey);
    }
    vectorEntryCache.set(key, { state: 'loading', length: 0 });
    try {
      const loc = await resolvePmTileLocation(archive, z, x, y);
      vectorEntryCache.set(key, {
        state: loc && loc.length > 0 ? 'present' : 'empty',
        length: loc ? loc.length : 0
      });
    } catch (_) {
      vectorEntryCache.set(key, { state: 'empty', length: 0 });
    }
    scheduleMapRedraw();
  }

  function findParentRasterFallback(filename, z, x, y) {
    let curZ = z - 1;
    let curX = x >> 1;
    let curY = y >> 1;
    let scale = 2;
    while (curZ >= 0 && scale <= 16) {
      const pKey = filename + ':' + curZ + '/' + curX + '/' + curY;
      const entry = rasterTileCache.get(pKey);
      if (entry && entry.state === 'loaded' && entry.img) {
        const subX = x % scale;
        const subY = y % scale;
        const slice = MAP_TILE_SIZE / scale;
        return {
          img: entry.img,
          sx: subX * slice,
          sy: subY * slice,
          sw: slice,
          sh: slice
        };
      }
      curZ--;
      curX >>= 1;
      curY >>= 1;
      scale <<= 1;
    }
    return null;
  }

  function scheduleMapRedraw() {
    if (mapView.rafPending || currentView !== 'maps') return;
    mapView.rafPending = true;
    window.requestAnimationFrame(function () {
      mapView.rafPending = false;
      drawMapCanvas();
    });
  }

  function updateMapsHud() {
    const z = mapView.zoom;
    const latStr = mapView.centerLat.toFixed(4) + '°';
    const lonStr = mapView.centerLon.toFixed(4) + '°';
    mapsCoordsHud.textContent = 'Lat ' + latStr + ' · Lon ' + lonStr + ' · z' + z;
    mapsCurrentZoomEl.textContent = 'z' + z;
  }

  function drawMapCanvas() {
    if (!activePmArchive || mapsStageWrap.classList.contains('hidden')) return;
    const rect = mapsStageWrap.getBoundingClientRect();
    const cssW = Math.max(1, Math.floor(rect.width));
    const cssH = Math.max(1, Math.floor(rect.height));
    const dpr = Math.min(window.devicePixelRatio || 1, 2);

    if (mapsCanvas.width !== Math.floor(cssW * dpr) || mapsCanvas.height !== Math.floor(cssH * dpr)) {
      mapsCanvas.width = Math.floor(cssW * dpr);
      mapsCanvas.height = Math.floor(cssH * dpr);
    }

    const ctx = mapsCanvas.getContext('2d');
    if (!ctx) return;
    ctx.save();
    ctx.scale(dpr, dpr);

    ctx.fillStyle = '#0b0d10';
    ctx.fillRect(0, 0, cssW, cssH);

    const z = mapView.zoom;
    const dim = Math.pow(2, z);
    const worldPx = dim * MAP_TILE_SIZE;
    const centerPxX = lonToNormX(mapView.centerLon) * worldPx;
    const centerPxY = latToNormY(mapView.centerLat) * worldPx;

    const topLeftWorldX = centerPxX - cssW / 2;
    const topLeftWorldY = centerPxY - cssH / 2;

    const minTileX = Math.floor(topLeftWorldX / MAP_TILE_SIZE);
    const maxTileX = Math.floor((topLeftWorldX + cssW) / MAP_TILE_SIZE);
    const minTileY = Math.floor(topLeftWorldY / MAP_TILE_SIZE);
    const maxTileY = Math.floor((topLeftWorldY + cssH) / MAP_TILE_SIZE);

    const h = activePmArchive.header;
    const isRaster = isRasterTileType(h.tileType);

    for (let ty = minTileY; ty <= maxTileY; ty++) {
      if (ty < 0 || ty >= dim) continue;
      const drawY = Math.floor(ty * MAP_TILE_SIZE - topLeftWorldY);

      for (let rawTx = minTileX; rawTx <= maxTileX; rawTx++) {
        const tx = ((rawTx % dim) + dim) % dim;
        const drawX = Math.floor(rawTx * MAP_TILE_SIZE - topLeftWorldX);

        if (isRaster) {
          const key = activePmArchive.filename + ':' + z + '/' + tx + '/' + ty;
          const cached = rasterTileCache.get(key);
          if (cached && cached.state === 'loaded' && cached.img) {
            ctx.drawImage(cached.img, drawX, drawY, MAP_TILE_SIZE, MAP_TILE_SIZE);
          } else {
            const fallback = findParentRasterFallback(activePmArchive.filename, z, tx, ty);
            if (fallback) {
              ctx.drawImage(
                fallback.img,
                fallback.sx, fallback.sy, fallback.sw, fallback.sh,
                drawX, drawY, MAP_TILE_SIZE, MAP_TILE_SIZE
              );
            } else {
              ctx.fillStyle = '#12151a';
              ctx.fillRect(drawX, drawY, MAP_TILE_SIZE, MAP_TILE_SIZE);
            }
            if (!cached) {
              requestRasterTile(activePmArchive, z, tx, ty);
            }
          }

          ctx.strokeStyle = 'rgba(255, 255, 255, 0.05)';
          ctx.lineWidth = 1;
          ctx.strokeRect(drawX + 0.5, drawY + 0.5, MAP_TILE_SIZE, MAP_TILE_SIZE);
        } else {
          // Modo Vector MVT / Grilla de inspección geográfica + estado de cobertura Hilbert
          const vKey = activePmArchive.filename + ':' + z + '/' + tx + '/' + ty;
          const vInfo = vectorEntryCache.get(vKey);
          if (!vInfo) {
            requestVectorTilePresence(activePmArchive, z, tx, ty);
          }
          const hasData = vInfo && vInfo.state === 'present';

          ctx.fillStyle = hasData ? 'rgba(52, 211, 153, 0.07)' : '#111317';
          ctx.fillRect(drawX, drawY, MAP_TILE_SIZE, MAP_TILE_SIZE);
          ctx.strokeStyle = hasData ? 'rgba(52, 211, 153, 0.28)' : 'rgba(255, 255, 255, 0.08)';
          ctx.lineWidth = 1;
          ctx.strokeRect(drawX + 0.5, drawY + 0.5, MAP_TILE_SIZE, MAP_TILE_SIZE);

          const nwLon = normXToLon(tx / dim).toFixed(2);
          const nwLat = normYToLat(ty / dim).toFixed(2);

          ctx.fillStyle = hasData ? '#e4e4e7' : '#71717a';
          ctx.font = '600 12px "SF Mono", ui-monospace, Menlo, Consolas, monospace';
          ctx.fillText('z' + z + ' / ' + tx + ' / ' + ty, drawX + 14, drawY + 26);

          ctx.fillStyle = '#a1a1aa';
          ctx.font = '11px "SF Mono", ui-monospace, Menlo, Consolas, monospace';
          ctx.fillText(nwLat + '°, ' + nwLon + '°', drawX + 14, drawY + 46);

          if (vInfo) {
            ctx.fillStyle = hasData ? '#34d399' : '#52525b';
            const sizeLabel = hasData
              ? ('MVT · ' + Math.max(0.1, (vInfo.length / 1024)).toFixed(1) + ' KiB')
              : (vInfo.state === 'loading' ? 'consultando...' : 'sin tesela');
            ctx.fillText(sizeLabel, drawX + 14, drawY + 66);
          }
        }
      }
    }

    // Dibujar recuadro de límites (bounds) del archivo PMTiles
    const bMinX = lonToNormX(h.minLon) * worldPx - topLeftWorldX;
    const bMaxX = lonToNormX(h.maxLon) * worldPx - topLeftWorldX;
    const bMinY = latToNormY(h.maxLat) * worldPx - topLeftWorldY;
    const bMaxY = latToNormY(h.minLat) * worldPx - topLeftWorldY;
    if ((bMaxX - bMinX) > 4 && (bMaxY - bMinY) > 4 && (bMaxX - bMinX) < worldPx * 0.98) {
      ctx.strokeStyle = 'rgba(228, 228, 231, 0.38)';
      ctx.setLineDash([5, 4]);
      ctx.lineWidth = 1.2;
      ctx.strokeRect(bMinX, bMinY, bMaxX - bMinX, bMaxY - bMinY);
      ctx.setLineDash([]);
    }

    // Retícula central discreta
    const cx = Math.floor(cssW / 2);
    const cy = Math.floor(cssH / 2);
    ctx.strokeStyle = 'rgba(255, 255, 255, 0.28)';
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(cx - 7, cy + 0.5);
    ctx.lineTo(cx + 8, cy + 0.5);
    ctx.moveTo(cx + 0.5, cy - 7);
    ctx.lineTo(cx + 0.5, cy + 8);
    ctx.stroke();

    ctx.restore();
    updateMapsHud();
  }

  function resetMapViewToArchiveBounds() {
    if (!activePmArchive) return;
    const h = activePmArchive.header;
    mapView.zoom = clampNum(h.centerZoom, h.minZoom, Math.min(22, h.maxZoom));
    mapView.centerLon = clampNum(h.centerLon, -180, 180);
    mapView.centerLat = clampNum(h.centerLat, -MAX_MERCATOR_LAT, MAX_MERCATOR_LAT);
    scheduleMapRedraw();
  }

  function changeMapZoom(delta, anchorX, anchorY) {
    if (!activePmArchive) return;
    const h = activePmArchive.header;
    const minZ = h.minZoom;
    const maxZ = Math.min(22, Math.max(h.minZoom, h.maxZoom));
    const nextZoom = clampNum(mapView.zoom + delta, minZ, maxZ);
    if (nextZoom === mapView.zoom) return;

    const rect = mapsStageWrap.getBoundingClientRect();
    const cssW = Math.max(1, rect.width);
    const cssH = Math.max(1, rect.height);
    const focusX = typeof anchorX === 'number' ? anchorX : cssW / 2;
    const focusY = typeof anchorY === 'number' ? anchorY : cssH / 2;

    const oldWorld = Math.pow(2, mapView.zoom) * MAP_TILE_SIZE;
    const oldCenterX = lonToNormX(mapView.centerLon) * oldWorld;
    const oldCenterY = latToNormY(mapView.centerLat) * oldWorld;
    const targetNormX = (oldCenterX + (focusX - cssW / 2)) / oldWorld;
    const targetNormY = (oldCenterY + (focusY - cssH / 2)) / oldWorld;

    mapView.zoom = nextZoom;
    const newWorld = Math.pow(2, nextZoom) * MAP_TILE_SIZE;
    const newCenterNormX = (targetNormX * newWorld - (focusX - cssW / 2)) / newWorld;
    const newCenterNormY = (targetNormY * newWorld - (focusY - cssH / 2)) / newWorld;

    mapView.centerLon = normXToLon(newCenterNormX);
    mapView.centerLat = normYToLat(newCenterNormY);
    scheduleMapRedraw();
  }

  function panMapByPixels(dx, dy) {
    if (!activePmArchive) return;
    const worldPx = Math.pow(2, mapView.zoom) * MAP_TILE_SIZE;
    const nx = lonToNormX(mapView.centerLon) - dx / worldPx;
    const ny = clampNum(latToNormY(mapView.centerLat) - dy / worldPx, 0, 1);
    mapView.centerLon = normXToLon(nx);
    mapView.centerLat = normYToLat(ny);
    scheduleMapRedraw();
  }

  function formatBytesHuman(bytes) {
    if (typeof bytes !== 'number' || bytes < 1024) return (bytes || 0) + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KiB';
    if (bytes < 1024 * 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + ' MiB';
    return (bytes / (1024 * 1024 * 1024)).toFixed(2) + ' GiB';
  }

  async function selectActiveMapArchive(index) {
    const fileMeta = mapsFiles[index];
    if (!fileMeta) return;

    mapsErrorNotice.classList.add('hidden');
    mapsErrorNotice.textContent = '';

    try {
      const archive = await openPmTilesArchive(fileMeta);
      activePmArchive = archive;
      const h = archive.header;

      mapsTypeBadge.textContent = tileTypeLabel(h.tileType);
      mapsTypeBadge.classList.remove('hidden');
      mapsZoomBadge.textContent = 'z' + h.minZoom + '–z' + h.maxZoom;
      mapsZoomBadge.classList.remove('hidden');
      mapsBoundsBadge.textContent =
        '[' + h.minLat.toFixed(2) + '°, ' + h.minLon.toFixed(2) + '° → ' +
        h.maxLat.toFixed(2) + '°, ' + h.maxLon.toFixed(2) + '°]';
      mapsBoundsBadge.classList.remove('hidden');
      mapsZoomControls.classList.remove('hidden');

      mapsVectorNotice.classList.toggle('hidden', isRasterTileType(h.tileType));

      const rawTitle = archive.metadata.name || archive.metadata.description || '';
      const rawAttr = archive.metadata.attribution || '';
      const cleanParts = [stripHtmlTagsToPlain(rawTitle), stripHtmlTagsToPlain(rawAttr)]
        .filter(Boolean);
      mapsAttributionHud.textContent = cleanParts.join(' · ');

      resetMapViewToArchiveBounds();
    } catch (err) {
      activePmArchive = null;
      mapsTypeBadge.classList.add('hidden');
      mapsZoomBadge.classList.add('hidden');
      mapsBoundsBadge.classList.add('hidden');
      mapsZoomControls.classList.add('hidden');
      mapsVectorNotice.classList.add('hidden');
      mapsErrorNotice.textContent = 'No se pudo leer `' + fileMeta.filename + '`: ' + err.message;
      mapsErrorNotice.classList.remove('hidden');
    }
  }

  async function loadMapsCatalog(forceOpenActive) {
    try {
      const res = await fetch('/api/maps');
      if (res.status === 401) {
        if (currentView === 'maps') {
          showPinOverlay('Ingresá el PIN para explorar mapas offline.');
        }
        return;
      }
      if (!res.ok) return;
      const data = await res.json();
      mapsFiles = Array.isArray(data.maps) ? data.maps : [];

      if (mapsFiles.length === 0) {
        activePmArchive = null;
        mapsFileSelect.classList.add('hidden');
        mapsTypeBadge.classList.add('hidden');
        mapsZoomBadge.classList.add('hidden');
        mapsBoundsBadge.classList.add('hidden');
        mapsZoomControls.classList.add('hidden');
        mapsStageWrap.classList.add('hidden');
        mapsEmptyState.classList.remove('hidden');
        return;
      }

      const prevSelected = mapsFileSelect.value;
      mapsFileSelect.innerHTML = '';
      mapsFiles.forEach(function (m, idx) {
        const opt = document.createElement('option');
        opt.value = String(idx);
        opt.textContent = m.filename + ' (' + formatBytesHuman(m.size_bytes) + ')';
        mapsFileSelect.appendChild(opt);
      });

      let targetIdx = 0;
      if (prevSelected !== '' && mapsFiles[Number(prevSelected)]) {
        targetIdx = Number(prevSelected);
      }
      mapsFileSelect.value = String(targetIdx);
      mapsFileSelect.classList.remove('hidden');
      mapsEmptyState.classList.add('hidden');
      mapsStageWrap.classList.remove('hidden');

      if (forceOpenActive || currentView === 'maps') {
        await selectActiveMapArchive(targetIdx);
      }
    } catch (_) {
      // Mantener estado actual si falla lectura local
    }
  }

  function ensureMapsInitialized() {
    if (!mapsInitialized) {
      mapsInitialized = true;
      loadMapsCatalog(true);
    } else if (mapsFiles.length > 0 && !activePmArchive) {
      selectActiveMapArchive(Number(mapsFileSelect.value) || 0);
    } else {
      scheduleMapRedraw();
    }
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

  [segChatBtn, segSearchBtn, segMapsBtn, segKiwixBtn].forEach(function (btn) {
    btn.addEventListener('click', function () {
      switchView(btn.getAttribute('data-view'), true);
    });
  });

  mapsFileSelect.addEventListener('change', function () {
    selectActiveMapArchive(Number(mapsFileSelect.value) || 0);
  });

  mapsReloadBtn.addEventListener('click', function () {
    rasterTileCache.clear();
    vectorEntryCache.clear();
    loadMapsCatalog(true);
  });

  mapsZoomInBtn.addEventListener('click', function () {
    changeMapZoom(1);
  });

  mapsZoomOutBtn.addEventListener('click', function () {
    changeMapZoom(-1);
  });

  mapsResetViewBtn.addEventListener('click', resetMapViewToArchiveBounds);

  mapsCanvas.addEventListener('mousedown', function (ev) {
    if (ev.button !== 0) return;
    mapView.dragging = true;
    mapView.lastClientX = ev.clientX;
    mapView.lastClientY = ev.clientY;
    mapsCanvas.classList.add('dragging');
  });

  window.addEventListener('mousemove', function (ev) {
    if (!mapView.dragging) return;
    const dx = ev.clientX - mapView.lastClientX;
    const dy = ev.clientY - mapView.lastClientY;
    mapView.lastClientX = ev.clientX;
    mapView.lastClientY = ev.clientY;
    panMapByPixels(dx, dy);
  });

  window.addEventListener('mouseup', function () {
    if (mapView.dragging) {
      mapView.dragging = false;
      mapsCanvas.classList.remove('dragging');
    }
  });

  mapsCanvas.addEventListener('wheel', function (ev) {
    if (!activePmArchive) return;
    ev.preventDefault();
    const rect = mapsCanvas.getBoundingClientRect();
    const anchorX = ev.clientX - rect.left;
    const anchorY = ev.clientY - rect.top;
    changeMapZoom(ev.deltaY < 0 ? 1 : -1, anchorX, anchorY);
  }, { passive: false });

  mapsCanvas.addEventListener('touchstart', function (ev) {
    if (ev.touches.length === 1) {
      mapView.dragging = true;
      mapView.lastClientX = ev.touches[0].clientX;
      mapView.lastClientY = ev.touches[0].clientY;
    }
  }, { passive: true });

  mapsCanvas.addEventListener('touchmove', function (ev) {
    if (!mapView.dragging || ev.touches.length !== 1) return;
    ev.preventDefault();
    const dx = ev.touches[0].clientX - mapView.lastClientX;
    const dy = ev.touches[0].clientY - mapView.lastClientY;
    mapView.lastClientX = ev.touches[0].clientX;
    mapView.lastClientY = ev.touches[0].clientY;
    panMapByPixels(dx, dy);
  }, { passive: false });

  mapsCanvas.addEventListener('touchend', function () {
    mapView.dragging = false;
  });

  window.addEventListener('resize', function () {
    if (currentView === 'maps') {
      scheduleMapRedraw();
    }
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
        pinErrorMsg.textContent = payload.error || t('pin.wrong');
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

  // Spectre Mode, EN/ES Language Switcher & Zero-Trace Unload Purge
  spectreToggleBtn.addEventListener('click', function () {
    setSpectreMode(!spectreMode);
  });

  spectrePurgeBtn.addEventListener('click', function () {
    purgeSpectreSession(true);
  });

  langEnBtn.addEventListener('click', function () {
    applyLanguage('en', true);
  });

  langEsBtn.addEventListener('click', function () {
    applyLanguage('es', true);
  });

  function handleSpectreUnload() {
    if (!spectreMode && sessionDocs.length === 0) return;
    if (spectreMode) {
      activeMessages = [];
      activeConversationId = null;
      promptInput.value = '';
      if (messagesEl) messagesEl.innerHTML = '';
    }
    if (navigator.sendBeacon) {
      try {
        navigator.sendBeacon('/api/session/clear', '');
      } catch (_) {}
    } else {
      try {
        fetch('/api/session/docs', { method: 'DELETE', keepalive: true });
      } catch (_) {}
    }
  }

  window.addEventListener('beforeunload', handleSpectreUnload);
  window.addEventListener('pagehide', handleSpectreUnload);

  // Inicialización
  loadLanguagePreference();
  loadConversationsFromStorage();
  applyLanguage(currentLang, false);
  refreshAll();
})();
