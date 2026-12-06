import { loadAccentState, applyAccentColor, applyBackgroundShade } from '$lib/utils/accentUtils.js';

const savedPath = typeof localStorage !== 'undefined' ? localStorage.getItem('acPath') || '' : '';
const savedFont = typeof localStorage !== 'undefined' ? localStorage.getItem('qarl_font_family') || 'Inter' : 'Inter';
const savedSteamId = typeof localStorage !== 'undefined' ? localStorage.getItem('qarl_steam_id') || '' : '';
const savedDriverName = typeof localStorage !== 'undefined' ? localStorage.getItem('qarl_driver_name') || 'Driver' : 'Driver';
const savedOnlineName = typeof localStorage !== 'undefined' ? localStorage.getItem('qarl_online_name') || '' : '';
const savedDocumentsPath = typeof localStorage !== 'undefined' ? localStorage.getItem('qarl_documents_path') || '' : '';
/** @type {{ cars: string[], tracks: string[] }} */
const savedFavorites = typeof localStorage !== 'undefined' ? JSON.parse(localStorage.getItem('qarl_favorites') || '{"cars":[],"tracks":[]}') : {cars:[],tracks:[]};
/** @type {{ cars: Record<string, number>, tracks: Record<string, number> }} */
const savedUsed = typeof localStorage !== 'undefined' ? JSON.parse(localStorage.getItem('qarl_used') || '{"cars":{},"tracks":{}}') : {cars:{},tracks:{}};

// ⭐ Serveurs
const savedCustomServers = typeof localStorage !== 'undefined' ? JSON.parse(localStorage.getItem('qarl_custom_servers') || '[]') : [];
const savedRecentServers = typeof localStorage !== 'undefined' ? JSON.parse(localStorage.getItem('qarl_recent_servers') || '[]') : [];
const savedFavoriteServers = typeof localStorage !== 'undefined' ? JSON.parse(localStorage.getItem('qarl_favorite_servers') || '[]') : [];
const savedServerProfiles = typeof localStorage !== 'undefined' ? JSON.parse(localStorage.getItem('qarl_server_profiles') || '{}') : {};
const savedServerPasswords = typeof localStorage !== 'undefined' ? JSON.parse(localStorage.getItem('qarl_server_passwords') || '{}') : {};

// ⭐ Configuration par défaut de la session
const defaultSession = {
  type: 'RACE', // RACE, PRACTICE, HOTLAP
  laps: 5,
  sessionMinutes: 30,
  practiceMinutes: 15,
  qualifyMinutes: 10,
  
  // IA & Grille
  opponentsCount: 10,
  gridType: 'RANDOM',
  gridRestriction: 'ALL', // ⭐ NOUVEAU : 'ALL', 'KUNOS', 'MODS'
  customGrid: /** @type {any[]} */ ([]), // ⭐ NOUVEAU
  gridOffset: 0, // ⭐ NOUVEAU : Écart de grille
  startingPositionMode: 'LAST',
  customStartPos: 1,
  jumpStartPenalty: 0,
  aiLevel: 90,
  aiLevelVar: 5,
  aiAggression: 50,
  aiAggressionVar: 10,

  // Règles & Équilibrage
  fixedSetup: false,
  ballast: 0,
  restrictor: 0,

  // Conditions de piste & Environnement
  allowedTyresOut: -1, // -1 = Large (Défaut), 1 = Strict, 2 = Normal, 3 = Très Large
  trackGrip: 1,        // 0 = Faible, 1 = Normal, 2 = Élevé
  windSpeed: 0,
  windDirection: 0,
  ghostCar: true,

  // Pilote & Réalisme
  assists: {
    autoGearbox: false,
    autoClutch: true,
    autoblip: false,
    idealLine: false,
    tc: 1, // 0=Off, 1=Factory, 2=On
    abs: 1,
    stability: 0,
    fuelRate: 1,
    mechanicalDamage: 100,
    tyreWear: 1,
    slipstream: 1,
    tyreBlankets: false,
    penalties: false
  },

  // ⭐ Météo & Pure Ctrl (migré depuis QACRL)
  weather: {
    // Mode principal
    mode: 'static',              // 'static' | 'schedule' | 'pure_plan'
    weatherFxStyle: 'pure',      // ⭐ NOUVEAU : 'pure', 'lcs', 'default'
    
    // Météo statique (ID de preset AC, ex: '3_clear', '7_heavy_clouds')
    staticWeather: '3_clear',

    // ⭐ Schedule (Contrôleur CSP Natif)
    scheduleSlots: 3,
    scheduleTimePerSlot: 5,
    scheduleRandom: false,
    scheduleSlotValues: [15, 18, 19, 7, 20], // [Clear, Broken, Overcast, Rain, Fog]
    
    // Plan existant (Pure / Sol)
    existingPlan: '',            // nom du fichier .plan
    existingPlanRandom: false,   // tirer un plan au hasard à chaque lancement
    existingPlanSteps: /** @type {any[]} */ ([]), // ⭐ Stocke les étapes du plan chargé pour l'affichage
    existingPlanLoop: false,     // ⭐ NOUVEAU
    existingPlanTimeMult: 1,     // ⭐ NOUVEAU
    
    // Plan personnalisé
    customPlanName: 'Mon plan',
    customPlanSteps: /** @type {any[]} */ ([]), // [{ weather: '3_clear', duration: 10 }, ...]
    customPlanLoop: false,
    
    // Contrôle du temps
    startHour: 14,
    startMinute: 0,
    timeMultiplier: 1,
    
    // ⭐ Pure Ctrl — contrôle dynamique de la météo par Pure
    pureCtrl: {
      autostart: false,          // démarre le plan automatiquement (forcé si mode = plan)
      lastUsed: false,           // réutilise le dernier plan joué
      live: false,               // météo live basée sur la vraie météo du circuit
      startWetness: 1,           // 1-10 : humidité de départ de la piste
      startPuddles: 1            // 1-10 : flaques au départ
    }
  }
};

// ⭐ Merge avec la session sauvegardée (robuste aux anciennes sessions sans weather)
// ⭐ NOUVEAU : Chargement des IDs de sélection sauvegardés
const savedSelectionIds = typeof localStorage !== 'undefined'
  ? JSON.parse(localStorage.getItem('qarl_selections') || '{"carId":null,"skinId":null,"trackId":null,"layoutId":null}')
  : { carId: null, skinId: null, trackId: null, layoutId: null };

const savedSessionRaw = typeof localStorage !== 'undefined'
  ? JSON.parse(localStorage.getItem('qarl_session') || 'null')
  : null;

const savedSession = savedSessionRaw
  ? {
      ...defaultSession,
      ...savedSessionRaw,
      assists: { ...defaultSession.assists, ...(savedSessionRaw.assists || {}) },
      weather: {
        ...defaultSession.weather,
        ...(savedSessionRaw.weather || {}),
        pureCtrl: {
          ...defaultSession.weather.pureCtrl,
          ...((savedSessionRaw.weather || {}).pureCtrl || {})
        }
      }
    }
  : null;

export const appState = $state({
  acPath: savedPath,
  cspModes: /** @type {{ id: string, name: string, description: string, base_mode: string, start_type: string, penalties: number | null, ai_limit: number | null, ai_level: number | null, speed_limit: number | null, allowed_tracks: string, allowed_cars: string }[]} */ ([]),
  fontFamily: savedFont, // ⭐ NOUVEAU
  steamId: savedSteamId,
  driverName: savedDriverName,
  onlineName: savedOnlineName,
  documentsPath: savedDocumentsPath,
  activeTab: 'tab-cars',
  cars: /** @type {any[]} */ ([]),
  tracks: /** @type {any[]} */ ([]),
  dataLoadedForPath: '', // ⭐ NOUVEAU : chemin AC pour lequel cars/tracks ont été chargés
  selectedCar: /** @type {any} */ (null),
  selectedCarSkin: /** @type {any} */ (null),
  selectedTrack: /** @type {any} */ (null),
  selectedTrackLayout: /** @type {any} */ (null),
  selectedSkin: /** @type {any} */ (null),
  showSkinModal: false,
  modalOpen: false,
  modalType: /** @type {string | null} */ (null),
  modalData: /** @type {any} */ (null),
  modalContext: /** @type {{ rowIndex?: number, onSelectCar?: (car: {id: string, name: string}) => void } | null} */ (null),
  favorites: /** @type {{ cars: string[], tracks: string[] }} */ (savedFavorites),
  used: /** @type {{ cars: Record<string, number>, tracks: Record<string, number> }} */ (savedUsed),
  carFilters: { type: 'all', search: '', tags: /** @type {string[]} */ ([]), power: '' },
  trackFilters: { type: 'all', search: '', tags: /** @type {string[]} */ ([]) },
  
  // ⭐ Serveurs
  customServers: savedCustomServers,
  recentServers: savedRecentServers,
  favoriteServers: savedFavoriteServers,
  serverProfiles: savedServerProfiles,
  serverPasswords: savedServerPasswords,

  // ⭐ Session
  session: savedSession || defaultSession
});

// ⭐ 1. Restauration VOITURE (dès que la liste des voitures est prête)
$effect.root(() => {
  $effect(() => {
    // Si on a des voitures, qu'aucune voiture n'est sélectionnée, et qu'on a un ID sauvegardé
    if (appState.cars.length > 0 && !appState.selectedCar && savedSelectionIds.carId) {
      const car = appState.cars.find(c => c.id === savedSelectionIds.carId);
      if (car) {
        appState.selectedCar = car;
        appState.selectedCarSkin = car.skins.find((/** @type {any} */ s) => s.name === savedSelectionIds.skinId) || car.skins[0] || null;
      }
    }
  });
});

// ⭐ 2. Restauration CIRCUIT (dès que la liste des circuits est prête)
$effect.root(() => {
  $effect(() => {
    if (appState.tracks.length > 0 && !appState.selectedTrack && savedSelectionIds.trackId) {
      const track = appState.tracks.find(t => t.id === savedSelectionIds.trackId);
      if (track) {
        appState.selectedTrack = track;
        appState.selectedTrackLayout = track.layouts.find((/** @type {any} */ l) => l.id === savedSelectionIds.layoutId) || track.layouts[0] || null;
      }
    }
  });
});

// ⭐ 3. Sauvegarde VOITURE (dès que tu cliques sur une voiture)
$effect.root(() => {
  $effect(() => {
    const carId = appState.selectedCar?.id;
    const skinId = appState.selectedCarSkin?.name;
    
    // On ne sauvegarde QUE si une voiture est sélectionnée (évite d'écraser tes données au démarrage)
    if (carId && appState.cars.length > 0) {
      const current = JSON.parse(localStorage.getItem('qarl_selections') || '{"carId":null,"skinId":null,"trackId":null,"layoutId":null}');
      current.carId = carId;
      current.skinId = skinId || null;
      localStorage.setItem('qarl_selections', JSON.stringify(current));
    }
  });
});

// ⭐ 4. Sauvegarde CIRCUIT (dès que tu cliques sur un circuit)
$effect.root(() => {
  $effect(() => {
    const trackId = appState.selectedTrack?.id;
    const layoutId = appState.selectedTrackLayout?.id;
    
    // On ne sauvegarde QUE si un circuit est sélectionné
    if (trackId && appState.tracks.length > 0) {
      const current = JSON.parse(localStorage.getItem('qarl_selections') || '{"carId":null,"skinId":null,"trackId":null,"layoutId":null}');
      current.trackId = trackId;
      current.layoutId = layoutId || null;
      localStorage.setItem('qarl_selections', JSON.stringify(current));
    }
  });
});

/** @param {string} newPath */
export function setAcPath(newPath) {
  appState.acPath = newPath;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('acPath', newPath);
  }
}

/** @param {string} id */
export function setSteamId(id) {
  appState.steamId = id;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_steam_id', id);
  }
}

/** @param {string} name */
export function setDriverName(name) {
  appState.driverName = name;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_driver_name', name);
  }
}

/** @param {string} name */
export function setOnlineName(name) {
  appState.onlineName = name;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_online_name', name);
  }
}

/** @param {string} path */
export function setDocumentsPath(path) {
  appState.documentsPath = path;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_documents_path', path);
  }
}

/**
 * @param {'cars' | 'tracks'} kind
 * @param {string} id
 */
export function toggleFavorite(kind, id) {
  const list = appState.favorites[kind];
  const idx = list.indexOf(id);
  if (idx >= 0) list.splice(idx, 1);
  else list.push(id);
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_favorites', JSON.stringify(appState.favorites));
  }
}

/**
 * @param {'cars' | 'tracks'} kind
 * @param {string} id
 */
export function bumpUsedCount(kind, id) {
  appState.used[kind][id] = (appState.used[kind][id] || 0) + 1;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_used', JSON.stringify(appState.used));
  }
}

// ⭐ Sauvegarde automatique de la session
export function saveSession() {
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_session', JSON.stringify(appState.session));
  }
}

// ⭐ Sauvegarde de l'état des serveurs
export function saveServerState() {
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_custom_servers', JSON.stringify(appState.customServers));
    localStorage.setItem('qarl_recent_servers', JSON.stringify(appState.recentServers));
    localStorage.setItem('qarl_favorite_servers', JSON.stringify(appState.favoriteServers));
    localStorage.setItem('qarl_server_profiles', JSON.stringify(appState.serverProfiles));
    localStorage.setItem('qarl_server_passwords', JSON.stringify(appState.serverPasswords));
  }
}

// ⭐ Fonction pour changer la police
/** @param {string} fontName */
export function setFontFamily(fontName) {
  appState.fontFamily = fontName;
  if (typeof localStorage !== 'undefined') {
    localStorage.setItem('qarl_font_family', fontName);
  }
  // ⭐ APPLICATION IMMÉDIATE DANS LE DOM
  if (typeof document !== 'undefined') {
    document.documentElement.style.setProperty('--font-main', `'${fontName}', -apple-system, sans-serif`);
  }
}

// ⭐ Application immédiate des préférences visuelles au démarrage
if (typeof document !== 'undefined') {
  // ⭐ Application immédiate de la police
  document.documentElement.style.setProperty('--font-main', `'${savedFont}', -apple-system, sans-serif`);

  // ⭐ Chargement et application de la couleur d'accentuation (centralisé)
  //    → Pipette fidèle + intensité + adaptation hover selon le thème.
  const { color, intensity, theme } = loadAccentState();
  document.documentElement.setAttribute('data-theme', theme);
  applyAccentColor(color, theme, intensity);

  // ⭐ Chargement et application du fond personnalisé (s'il y en a un)
  const savedBgShade = localStorage.getItem('qarl_bg_shade') || 'auto';
  applyBackgroundShade(savedBgShade);
}