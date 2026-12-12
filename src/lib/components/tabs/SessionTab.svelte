<script lang="ts">
  import { appState, saveSession } from '$lib/stores/appState.svelte.js';
  import { onMount } from 'svelte';
  import { invoke, convertFileSrc, Channel } from '@tauri-apps/api/core';
  import { getWeatherIcon, translateWeatherName } from '$lib/utils/weatherUtils.js';
  import { generateGrid } from '$lib/utils/sessionGenerator.js';
  import { confirmCspModeLaunch } from '$lib/utils/cspModeLaunch.js';
  import { installCspTraffic } from '$lib/utils/cspTrafficInstall.js';
  import { cspModeCarRule, cspModeText } from '$lib/utils/cspModeText.js';
  import { isSliderValueValid, trafficSettingSlider } from '$lib/utils/cspModeRules.js';
  import { t, locale } from 'svelte-i18n';
  import { alert, confirm, prompt } from '$lib/stores/dialog.svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';

  type ModeSetting = { section: string; key: string; label: string; hint: string; value: string; default_value: string };
  type TrafficStatus = { state: 'active' | 'disabled' | 'missing' | 'incomplete'; data_present: boolean };
  type TrafficProgress = { phase: 'preparing' | 'downloading' | 'extracting' | 'installing'; current: number; total: number | null };
  type TrafficInstallResult = { installed: number; preserved: number };
  type TrafficLists = { initialized: boolean; selected: number; lists: Array<{ id: number; name: string; cars: string[] }>; cars: string[] };
  let modeSettings = $state<ModeSetting[]>([]);
  let trafficStatus = $state<TrafficStatus | null>(null);
  let trafficLod = $state<number | null>(null);
  let trafficLodDraft = $state<number | null>(null);
  let trafficLodError = $state('');
  let trafficLodBusy = $state(false);
  let cspError = $state('');
  let cspScanError = $state('');
  let driverHelpDialog = $state<HTMLDialogElement>(undefined!);
  let driverHelpError = $state('');
  let trafficHelpDialog = $state<HTMLDialogElement>(undefined!);
  let trafficHelpError = $state('');
  let trafficBusy = $state(false);
  let trafficProgress = $state<TrafficProgress | null>(null);
  let trafficInstallResult = $state<TrafficInstallResult | null>(null);
  let trafficCarBusy = $state(false);
  let trafficCarsOpen = $state(false);
  let trafficCars = $state<string[]>([]);
  let trafficCarsError = $state('');
  let trafficCarsSearch = $state('');
  let trafficLists = $state<TrafficLists | null>(null);
  let trafficLibrarySearch = $state('');
  let currentTrafficList = $derived(trafficLists?.lists.find(list => list.id === trafficLists?.selected));
  let filteredTrafficCars = $derived(trafficCars.filter(id => {
    const name = appState.cars.find(car => car.id === id)?.name || id;
    const search = trafficCarsSearch.trim().toLocaleLowerCase();
    return id.toLocaleLowerCase().includes(search) || name.toLocaleLowerCase().includes(search);
  }));
  let filteredTrafficLibrary = $derived((trafficLists?.cars || []).filter(id => {
    const name = appState.cars.find(car => car.id === id)?.name || id;
    const search = trafficLibrarySearch.trim().toLocaleLowerCase();
    return id.toLocaleLowerCase().includes(search) || name.toLocaleLowerCase().includes(search);
  }));
  let rangeDrafts = $state<Record<string, string>>({});
  let selectedMode = $derived(appState.cspModes.find(mode => `CSP:${mode.id}` === appState.session.type));
  let visibleModeSettings = $derived(modeSettings.filter(setting =>
    !(selectedMode?.id === 'revenant' && setting.section === 'SETTINGS' && setting.key === 'START_FROM')
  ));

  $effect(() => {
    const acPath = appState.acPath;
    if (!acPath) {
      appState.cspModes = [];
      return;
    }
    let active = true;
    invoke<{ modes: typeof appState.cspModes; errors: string[] }>('list_csp_modes', { acPath }).then(result => {
      if (active) { appState.cspModes = result.modes.filter(mode => mode.id !== 'p2p-1v1'); cspScanError = result.errors.join('\n'); }
    }).catch(error => {
      if (active) { appState.cspModes = []; cspScanError = String(error); }
    });
    return () => { active = false; };
  });

  $effect(() => {
    const mode = selectedMode;
    const acPath = appState.acPath;
    const documentsPath = appState.documentsPath;
    modeSettings = [];
    rangeDrafts = {};
    trafficStatus = null;
    trafficLod = null;
    trafficLodDraft = null;
    trafficLodError = '';
    trafficLists = null;
    if (!mode || !acPath || !documentsPath) return;
    let active = true;
    invoke<ModeSetting[]>('read_csp_mode_settings', { acPath, documentsPath, id: mode.id }).then(settings => {
      if (active) modeSettings = settings;
    }).catch(error => { if (active) cspError = String(error); });
    if (mode.id === 'traffic') {
      invoke<TrafficStatus>('csp_traffic_tool_status', { acPath }).then(status => {
        if (active) trafficStatus = status;
      }).catch(error => { if (active) cspError = String(error); });
      invoke<number>('csp_traffic_lod_distance', { acPath }).then(value => {
        if (active) { trafficLod = value; trafficLodDraft = value; }
      }).catch(error => { if (active) trafficLodError = String(error); });
    }
    return () => { active = false; };
  });

  async function saveModeSetting(setting: ModeSetting, value: string, element: HTMLInputElement | HTMLSelectElement) {
    if (!selectedMode) return;
    element.disabled = true;
    try {
      await invoke('write_csp_mode_setting', {
        acPath: appState.acPath, documentsPath: appState.documentsPath,
        id: selectedMode.id, section: setting.section, key: setting.key, value
      });
      setting.value = value;
      if (element instanceof HTMLInputElement && element.type === 'range') rangeDrafts[setting.key] = value;
      cspError = '';
    } catch (error) {
      element.value = setting.value;
      if (element instanceof HTMLInputElement && element.type === 'range') rangeDrafts[setting.key] = setting.value;
      cspError = String(error);
    } finally {
      element.disabled = false;
    }
  }

  async function refreshTrafficLod() {
    trafficLodBusy = true;
    try {
      const value = await invoke<number>('csp_traffic_lod_distance', { acPath: appState.acPath });
      trafficLod = value;
      trafficLodDraft = value;
      trafficLodError = '';
    } catch (error) {
      trafficLod = null;
      trafficLodDraft = null;
      trafficLodError = String(error);
    } finally {
      trafficLodBusy = false;
    }
  }

  async function saveTrafficLod(value: number) {
    if (trafficLod === null || trafficLodBusy) return;
    trafficLodBusy = true;
    try {
      await invoke('csp_set_traffic_lod_distance', { acPath: appState.acPath, expected: trafficLod, distance: value });
      trafficLod = value;
      trafficLodDraft = value;
      trafficLodError = '';
    } catch (error) {
      trafficLodDraft = trafficLod;
      trafficLodError = String(error);
    } finally {
      trafficLodBusy = false;
    }
  }

  async function openTrafficHelpLink(url: string) {
    try {
      await openUrl(url);
      trafficHelpError = '';
    } catch (error) {
      trafficHelpError = String(error);
    }
  }

  async function showTrafficHelp() {
    trafficHelpError = '';
    trafficInstallResult = null;
    trafficHelpDialog.showModal();
    trafficStatus = null;
    try {
      trafficStatus = await invoke<TrafficStatus>('csp_traffic_tool_status', { acPath: appState.acPath });
    } catch (error) {
      trafficHelpError = String(error);
    }
  }

  async function installTraffic() {
    trafficBusy = true;
    trafficHelpError = '';
    trafficInstallResult = null;
    trafficProgress = { phase: 'preparing', current: 0, total: null };
    const acPath = appState.acPath;
    const onEvent = new Channel<TrafficProgress>();
    onEvent.onmessage = event => { trafficProgress = event; };
    try {
      trafficInstallResult = await installCspTraffic(acPath, onEvent);
    } catch (error) {
      trafficHelpError = String(error);
    } finally {
      try {
        trafficStatus = await invoke<TrafficStatus>('csp_traffic_tool_status', { acPath });
      } catch (error) {
        trafficHelpError = [trafficHelpError, String(error)].filter(Boolean).join('\n');
      }
      trafficProgress = null;
      trafficBusy = false;
    }
  }

  async function refreshTrafficCars() {
    try {
      trafficLists = await invoke<TrafficLists>('traffic_lists_get', { acPath: appState.acPath });
      trafficCars = trafficLists.initialized
        ? trafficLists.lists.find(list => list.id === trafficLists?.selected)?.cars || []
        : await invoke<string[]>('list_traffic_cars', { acPath: appState.acPath });
      trafficCarsError = '';
    } catch (error) {
      trafficCars = [];
      trafficCarsError = String(error);
    }
  }

  async function initializeTrafficLists() {
    if (!await confirm($t('session.csp.lists.initialize_confirm'), $t('session.csp.lists.title'), 'info')) return;
    trafficCarBusy = true;
    try {
      await invoke('traffic_lists_initialize', { acPath: appState.acPath });
      await refreshTrafficCars();
    } catch (error) {
      trafficCarsError = String(error);
    } finally {
      trafficCarBusy = false;
    }
  }

  async function changeTrafficList(action: string, listId: number, name = '', carId = '') {
    trafficCarBusy = true;
    try {
      await invoke('traffic_lists_change', { acPath: appState.acPath, action, listId, name, carId });
      await refreshTrafficCars();
    } catch (error) {
      trafficCarsError = String(error);
    } finally {
      trafficCarBusy = false;
    }
  }

  async function nameTrafficList(action: 'create' | 'rename') {
    const name = await prompt($t('session.csp.lists.name_prompt'), action === 'rename' ? currentTrafficList?.name || '' : '', $t('session.csp.lists.title'));
    if (typeof name !== 'string') return;
    await changeTrafficList(action, trafficLists?.selected ?? 0, name);
  }

  async function deleteTrafficList() {
    if (!trafficLists || !currentTrafficList || currentTrafficList.id === 0) return;
    if (await confirm($t('session.csp.lists.delete_confirm', { values: { name: currentTrafficList.name } }), $t('session.csp.lists.title'), 'warning')) {
      await changeTrafficList('delete', currentTrafficList.id);
    }
  }

  async function purgeTrafficCar(id: string) {
    const name = appState.cars.find(car => car.id === id)?.name || id;
    if (!await confirm($t('session.csp.lists.purge_confirm', { values: { car: name } }),
      $t('session.csp.lists.title'), 'warning')) return;
    trafficCarBusy = true;
    try {
      await invoke('traffic_lists_purge', { acPath: appState.acPath, carId: id });
      await refreshTrafficCars();
    } catch (error) {
      trafficCarsError = String(error);
    } finally {
      trafficCarBusy = false;
    }
  }

  async function showTrafficCars() {
    trafficCarsOpen = !trafficCarsOpen;
    if (trafficCarsOpen) await refreshTrafficCars();
  }

  function chooseTrafficCar() {
    appState.modalContext = { onSelectCar: car => { void addCarToTraffic(car); } };
    appState.modalType = 'traffic_car';
    appState.modalData = null;
    appState.modalOpen = true;
  }

  async function addCarToTraffic(car: { id: string; name: string }) {
    if (trafficCarBusy) return;
    const acPath = appState.acPath;
    trafficCarBusy = true;
    try {
      if (trafficLists?.initialized && trafficLists.cars.includes(car.id)) {
        await changeTrafficList('add', trafficLists.selected, '', car.id);
        return;
      }
      const protectedModels = await invoke<string[]>('traffic_car_protected_models', { acPath, carId: car.id });
      const warnings = [$t('session.csp.traffic_car_warning', { values: { car: car.name } })];
      if (protectedModels.length) {
        warnings.push($t('session.csp.traffic_car_protected', { values: { files: protectedModels.join(', ') } }));
      }
      if (!await confirm(warnings.join('\n\n'),
        $t('session.csp.traffic_car_title'), 'warning', $t('session.csp.continue'), $t('common.cancel'))) return;
      if (trafficLists?.initialized) {
        const result = await invoke<{ defaults: Array<{ file: string; section: string; key: string; fallback: number }> }>('traffic_lists_add_car', {
          acPath, carId: car.id, listId: trafficLists.selected
        });
        await refreshTrafficCars();
        await alert([$t('session.csp.lists.car_added'), $t('session.csp.traffic_car_test'),
          ...result.defaults.map(value => $t('session.csp.traffic_car_default', { values: value }))].join('\n\n'),
          $t('session.csp.traffic_car_title'), 'info');
        return;
      }
      const existing = await invoke<string[]>('traffic_car_existing', { acPath, carId: car.id });
      if (existing.length && !await confirm($t('session.csp.traffic_car_replace', { values: { files: existing.join('\n') } }),
        $t('session.csp.traffic_car_title'), 'warning', $t('session.csp.traffic_car_replace_button'), $t('common.cancel'))) return;
      const result = await invoke<{ defaults: Array<{ file: string; section: string; key: string; fallback: number }> }>('add_car_to_csp_traffic', {
        acPath, carId: car.id, approvedExisting: existing
      });
      await refreshTrafficCars();
      await alert([
        $t('session.csp.traffic_car_added', { values: { car: car.name } }),
        $t('session.csp.traffic_car_test'),
        ...result.defaults.map(value => $t('session.csp.traffic_car_default', { values: value }))
      ].join('\n\n'),
        $t('session.csp.traffic_car_title'), 'info');
    } catch (error) {
      await alert(String(error), $t('common.error'), 'error');
    } finally {
      trafficCarBusy = false;
    }
  }

  async function removeTrafficCar(id: string) {
    if (trafficCarBusy) return;
    trafficCarBusy = true;
    const acPath = appState.acPath;
    try {
      if (trafficLists?.initialized) {
        const name = appState.cars.find(car => car.id === id)?.name || id;
        if (await confirm($t('session.csp.lists.remove_car_confirm', { values: { car: name } }), $t('session.csp.lists.title'), 'warning')) {
          await changeTrafficList('remove', trafficLists.selected, '', id);
        }
        return;
      }
      const existing = await invoke<string[]>('traffic_car_existing', { acPath, carId: id });
      const name = appState.cars.find(car => car.id === id)?.name || id;
      if (!await confirm($t('session.csp.traffic_car_remove_confirm', { values: { car: name, files: existing.join('\n') } }),
        $t('session.csp.traffic_car_manage'), 'warning', $t('session.csp.traffic_car_remove'), $t('common.cancel'))) return;
      await invoke('remove_traffic_car', { acPath, carId: id, approvedExisting: existing });
      await refreshTrafficCars();
    } catch (error) {
      await alert(String(error), $t('common.error'), 'error');
    } finally {
      trafficCarBusy = false;
    }
  }

  async function openTrafficData() {
    try {
      await invoke('open_folder', { acPath: appState.acPath, documentsPath: appState.documentsPath, folderType: 'traffic_data', folderId: '' });
    } catch (error) {
      await alert(String(error), $t('common.error'), 'error');
    }
  }

  async function openDriverHelpLink(url: string) {
    try {
      await openUrl(url);
      driverHelpError = '';
    } catch (error) {
      driverHelpError = String(error);
    }
  }

  async function showDriftHelp() {
    try {
      const tracks = await invoke<Array<{ id: string; installed: boolean }>>('list_drift_challenge_tracks', {
        acPath: appState.acPath
      });
      const trackName = (id: string) => appState.tracks.find(track => track.id === id)?.name || id;
      const installed = tracks.filter(track => track.installed).map(track => trackName(track.id));
      const lines = [
        $t('session.csp.drift_help.summary'),
        $t('session.csp.drift_help.scoring'),
        $t('session.csp.drift_help.controls'),
        $t('session.csp.drift_help.settings'),
        $t('session.csp.drift_help.compatibility'),
        `${$t('session.csp.drift_help.installed')}: ${installed.length ? installed.join(', ') : $t('session.csp.drift_help.none')}`,
        $t('session.csp.drift_help.editor')
      ];
      await alert(lines.join('\n\n'), $t('session.csp.drift_help.title'), 'info');
    } catch (error) {
      await alert(String(error), $t('common.error'), 'error');
    }
  }

  async function showOvertakeHelp() {
    await alert([
      $t('session.csp.overtake_flood'),
      $t('session.csp.overtake_help.slots'),
      $t('session.csp.overtake_help.traffic'),
      $t('session.csp.overtake_help.freeroam')
    ].join('\n\n'), $t('session.csp.overtake_help.title'), 'info');
  }

  async function showRevenantHelp() {
    await alert([
      $t('session.csp.revenant_help.opponent'),
      $t('session.csp.revenant_help.controls'),
      $t('session.csp.revenant_help.recording')
    ].join('\n\n'), $t('session.csp.revenant_help.title'), 'info');
  }

  async function showRallyHelp() {
    await alert([
      $t('session.csp.rally_help.summary'),
      $t('session.csp.rally_help.tracks'),
      $t('session.csp.rally_help.copilot')
    ].join('\n\n'), $t('session.csp.rally_help.title'), 'info');
  }

  async function showWalkingOutHelp() {
    await alert([
      $t('session.csp.walking_help.summary'),
      $t('session.csp.walking_help.controls'),
      $t('session.csp.walking_help.limitations')
    ].join('\n\n'), $t('session.csp.walking_help.title'), 'info');
  }
  // ⭐ Gestion de l'onglet actif
  let activeSubTab = $state('subtab-session');

  // ⭐ HISTORIQUE
  let history = $state<any[]>([]);

  async function loadHistory() {
    try {
      history = await invoke<any[]>('read_race_history', {
        documentsPath: appState.documentsPath
      });
    } catch (e) {
      console.error("Error loading history:", e);
    }
  }

  // Recharge l'historique à chaque fois qu'on clique sur l'onglet
  $effect(() => {
    if (activeSubTab === 'subtab-history') {
      loadHistory();
    }
  });

  onMount(() => {
    loadHistory();
  });

  async function clearHistory() {
    if (await confirm($t('session.history.confirm_clear'), $t('dialog.confirm'), "warning")) {
      await invoke('clear_race_history', {
        documentsPath: appState.documentsPath
      });
      history = [];
    }
  }

  async function deleteEntry(id: string, e: Event) {
    e.stopPropagation();
    await invoke('delete_history_entry', {
      documentsPath: appState.documentsPath,
      entryId: id
    });
    history = history.filter(h => h.id !== id);
  }

  function formatDate(timestampStr: string) {
    const ts = parseInt(timestampStr) * 1000;
    const d = new Date(ts);
    return d.toLocaleString($locale ?? undefined, { day: '2-digit', month: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit' });
  }

  // Récupère l'image de la voiture depuis l'état global
  function getCarImage(carId: string, skinId: string) {
    const car = appState.cars.find(c => c.id === carId);
    if (!car) return '';
    const skin = car.skins.find((s: any) => s.name === skinId);
    if (skin) return convertFileSrc(skin.image_path);
    if (car.image_path) return convertFileSrc(car.image_path);
    return '';
  }

  function getCarName(carId: string) {
    const car = appState.cars.find(c => c.id === carId);
    return car ? car.name : carId;
  }

  function getTrackName(trackId: string, layoutId: string) {
    const track = appState.tracks.find(t => t.id === trackId);
    if (!track) return trackId;
    let name = track.name;
    if (layoutId && layoutId !== trackId && layoutId.toLowerCase() !== 'défaut' && layoutId.toLowerCase() !== 'default') {
      const layout = track.layouts.find((l: any) => l.id === layoutId);
      if (layout) name += ` (${layout.name})`;
    }
    return name;
  }

  function loadConfigFromHistory(h: any) {
    // Restaure la voiture
    const car = appState.cars.find(c => c.id === h.car_id);
    if (car) {
      appState.selectedCar = car;
      appState.selectedCarSkin = car.skins.find((s: any) => s.name === h.skin_id) || car.skins[0] || null;
    }
    // Restaure le circuit
    const track = appState.tracks.find(t => t.id === h.track_id);
    if (track) {
      appState.selectedTrack = track;
      appState.selectedTrackLayout = track.layouts.find((l: any) => l.id === h.layout_id) || track.layouts[0] || null;
    }
    // Restaure la session
    appState.session = h.session_data;
  }

  async function launchFromHistory(h: any) {
    loadConfigFromHistory(h);
    
    // Génère la grille IA
    try {
      const aiGrid = generateGrid(appState.selectedCar, appState.cars, appState.session, appState.cspModes);
      const trackId = appState.selectedTrack.id;
      const layoutId = appState.selectedTrackLayout?.id || "";
      if (!await confirmCspModeLaunch(appState.session.type, appState.cspModes, appState.acPath, aiGrid.length, trackId, appState.selectedTrackLayout?.pitboxes, layoutId)) return;
      await invoke('launch_race', {
        acPath: appState.acPath,
        documentsPath: appState.documentsPath,
        carId: appState.selectedCar.id,
        skinId: appState.selectedCarSkin?.name || "",
        trackId,
        layoutId,
        sessionData: appState.session,
        aiGrid: aiGrid
      });
    } catch (e) {
      alert($t('session.history.launch_error') + e);
    }
  }

  // ⭐ État local pour les presets (sauvegardé en local pour l'instant)
  let presetName = $state('');
  let presets = $state<any[]>([]);
  
  $effect(() => {
    JSON.stringify(appState.session); 
    saveSession();
  });

  function switchSubTab(tabId: string) {
    activeSubTab = tabId;
  }

  function savePreset() {
    if (!presetName.trim()) return;
    presets = [...presets, { id: Date.now(), name: presetName, data: JSON.parse(JSON.stringify(appState.session)) }];
    presetName = '';
    alert($t('session.presets.save_success'));
  }

  // ⭐ NOUVEAU : Gestion des presets d'assistances
  let assistsPresets = $state<string[]>([]);
  let selectedAssistPreset = $state('');
  let newAssistPresetName = $state('');

  async function loadAssistsList() {
    try {
      assistsPresets = await invoke('list_assists_presets', { documentsPath: appState.documentsPath });
    } catch (e) {
      console.error(e);
    }
  }

  async function saveAssistPreset() {
    if (!newAssistPresetName.trim()) {
      alert("Veuillez donner un nom au profil.");
      return;
    }
    try {
      await invoke('save_assists_preset', {
        documentsPath: appState.documentsPath,
        presetName: newAssistPresetName,
        assists: appState.session.assists,
        fov: currentFov // ⭐ Ajout du FOV
      });
      newAssistPresetName = '';
      await loadAssistsList();
      alert($t('session.pilot.save_success'));
    } catch (e) {
      alert("Erreur : " + e);
    }
  }

  async function deleteAssistPreset() {
    if (!selectedAssistPreset) return;
    
    if (await confirm($t('session.pilot.confirm_delete_preset'), $t('dialog.confirm'), "warning")) {
      try {
        await invoke('delete_assists_preset', {
          documentsPath: appState.documentsPath,
          presetName: selectedAssistPreset
        });
        selectedAssistPreset = ''; // On reset la sélection
        await loadAssistsList();   // On rafraîchit la liste
      } catch (e) {
        alert("Erreur : " + e);
      }
    }
  }

  async function loadAssistPreset() {
    if (!selectedAssistPreset) return;
    try {
      const data = await invoke<any>('load_assists_preset', {
        documentsPath: appState.documentsPath,
        presetName: selectedAssistPreset
      });
      // Mise à jour de l'UI
      appState.session.assists = { ...appState.session.assists, ...data };
      
      // ⭐ Application du FOV s'il est présent dans le profil
      if (data.fov) {
        currentFov = data.fov;
        await invoke('write_onboard_fov', {
          documentsPath: appState.documentsPath,
          fov: currentFov
        });
      }
      
      alert($t('session.pilot.load_success'));
    } catch (e) {
      alert("Erreur : " + e);
    }
  }

  $effect(() => {
    if (appState.documentsPath && activeSubTab === 'subtab-pilot-realism') {
      loadAssistsList();
      loadFov();
    }
  });

  // ⭐ NOUVEAU : Gestion du FOV
  let currentFov = $state(56);

  async function loadFov() {
    if (!appState.documentsPath) return;
    try {
      currentFov = await invoke<number>('read_onboard_fov', { documentsPath: appState.documentsPath });
    } catch (e) {
      console.error(e);
    }
  }

  async function updateFov(val: number) {
    if (!appState.documentsPath) return;
    try {
      await invoke('write_onboard_fov', { documentsPath: appState.documentsPath, fov: val });
      currentFov = val;
    } catch (e) {
      console.error(e);
    }
  }

  // ⭐ NOUVEAU : Calcul dynamique du nombre max d'adversaires (basé sur le layout)
  let maxOpponents = $derived(
    Math.min(
      appState.selectedTrackLayout?.pitboxes ? appState.selectedTrackLayout.pitboxes - 1 : 99,
      selectedMode?.id === 'revenant' ? 1 : 99
    )
  );

  // ⭐ NOUVEAU : Si on change de circuit et que le nombre dépasse la limite, on le bride
  $effect(() => {
    if (appState.session.opponentsCount > maxOpponents) {
      appState.session.opponentsCount = maxOpponents;
    }
  });

  // ⭐ NOUVEAU : Calcul dynamique de l'écart max (basé sur les pitboxes du circuit)
  let maxGridOffset = $derived(Math.max(0, maxOpponents - appState.session.opponentsCount));

  // ⭐ NOUVEAU : On force l'écart à 0 si on choisit Aléatoire
  $effect(() => {
    if (appState.session.startingPositionMode === 'RANDOM') {
      appState.session.gridOffset = 0;
    }
  });
</script>

<div class="subtabs">
  <button class="subtab-btn" class:active={activeSubTab === 'subtab-session'} onclick={() => switchSubTab('subtab-session')}>{$t('session.subtabs.session')}</button>
  <button class="subtab-btn" class:active={activeSubTab === 'subtab-race-ia'} onclick={() => switchSubTab('subtab-race-ia')}>{$t('session.subtabs.race_ia')}</button>
  <button class="subtab-btn" class:active={activeSubTab === 'subtab-pilot-realism'} onclick={() => switchSubTab('subtab-pilot-realism')}>{$t('session.subtabs.pilot')}</button>
  <button class="subtab-btn" class:active={activeSubTab === 'subtab-presets'} onclick={() => switchSubTab('subtab-presets')}>{$t('session.subtabs.presets')}</button>
  <button class="subtab-btn" class:active={activeSubTab === 'subtab-history'} onclick={() => switchSubTab('subtab-history')}>{$t('session.subtabs.history')}</button>
</div>

<!-- ⭐ SOUS-ONGLET 1 : SESSION -->
<div class="subtab-content" class:active={activeSubTab === 'subtab-session'}>
  <div class="group">
    <div class="group-title">{$t('session.session.group_title')}</div>
    <div class="row">
      <div class="field">
        <label for="qarl-session-type">{$t('session.session.type_label')}</label>
        <select id="qarl-session-type" bind:value={appState.session.type}>
          <option value="PRACTICE">{$t('session.types.practice')}</option>
          <option value="RACE_QUICK">{$t('session.types.race_quick')}</option>
          <option value="RACE_WEEKEND">{$t('session.types.race_weekend')}</option>
          <option value="HOTLAP">{$t('session.types.hotlap')}</option>
          {#each appState.cspModes as mode (mode.id)}
            <option value={`CSP:${mode.id}`}>{mode.name} (CSP)</option>
          {/each}
          {#if appState.session.type.startsWith('CSP:') && !selectedMode}
            <option value={appState.session.type}>{appState.session.type.slice(4)} (CSP)</option>
          {/if}
        </select>
      </div>
    </div>

    {#if cspScanError || cspError}
      <p role="alert" style="color: var(--danger); white-space: pre-wrap">{[cspScanError, cspError].filter(Boolean).join('\n')}</p>
    {/if}
    {#if selectedMode}
      <p>{cspModeText(selectedMode.description, 'descriptions', $t)}</p>
      {#if selectedMode.id === 'drift-challenge'}
        <button type="button" class="filter-btn" onclick={showDriftHelp}>{$t('session.csp.drift_help.open')}</button>
      {/if}
      {#if selectedMode.id === 'overtake'}
        <button type="button" class="filter-btn" onclick={showOvertakeHelp}>{$t('session.csp.overtake_help.open')}</button>
      {/if}
      {#if selectedMode.id === 'revenant'}
        <button type="button" class="filter-btn" onclick={showRevenantHelp}>{$t('session.csp.revenant_help.open')}</button>
      {/if}
      {#if selectedMode.id === 'rally'}
        <button type="button" class="filter-btn" onclick={showRallyHelp}>{$t('session.csp.rally_help.open')}</button>
      {/if}
      {#if selectedMode.id === 'walking-out'}
        <button type="button" class="filter-btn" onclick={showWalkingOutHelp}>{$t('session.csp.walking_help.open')}</button>
      {/if}
      {#if selectedMode.id === 'traffic'}
        <button type="button" class="filter-btn" onclick={showTrafficHelp}>
          {$t('session.csp.traffic_help.open')}
        </button>
        <div class="csp-category" class:collapsed={!trafficCarsOpen}>
        <button type="button" class="csp-category-header traffic-cars-toggle" aria-expanded={trafficCarsOpen} aria-controls="traffic-cars-panel" onclick={showTrafficCars}>
          <span class="csp-category-arrow" aria-hidden="true">▸</span>
          <span class="csp-category-label">{$t('session.csp.traffic_car_manage')}</span>
        </button>
        <div id="traffic-cars-panel">
        {#if trafficCarsOpen}
          <section class="traffic-cars-panel">
            {#if trafficLists?.initialized}
              <div class="traffic-list-controls">
                <div class="traffic-list-select">
                  <label for="traffic-list">{$t('session.csp.lists.select')}</label>
                  <select id="traffic-list" value={trafficLists.selected} disabled={trafficCarBusy}
                    onchange={async (event) => {
                      const element = event.currentTarget;
                      await changeTrafficList('select', Number(element.value));
                      element.value = String(trafficLists?.selected ?? 0);
                    }}>
                    {#each trafficLists.lists as list (list.id)}
                      <option value={list.id}>{list.id === 0 ? $t('session.csp.lists.default') : list.name}</option>
                    {/each}
                  </select>
                </div>
                <div class="traffic-cars-actions">
                  <button type="button" class="filter-btn" disabled={trafficCarBusy} onclick={() => nameTrafficList('create')}>{$t('session.csp.lists.create')}</button>
                  <button type="button" class="filter-btn" disabled={trafficCarBusy || trafficLists.selected === 0} onclick={() => nameTrafficList('rename')}>{$t('session.csp.lists.rename')}</button>
                  <button type="button" class="filter-btn" disabled={trafficCarBusy || trafficLists.selected === 0} onclick={deleteTrafficList}>{$t('session.csp.lists.delete')}</button>
                </div>
              </div>
              <p class="traffic-hint">{$t('session.csp.lists.launch_hint')}</p>
            {:else}
              <p>{$t('session.csp.traffic_car_folder_info')}</p>
              {#if trafficLists && !trafficLists.initialized}
                <button type="button" class="filter-btn" disabled={trafficCarBusy} onclick={initializeTrafficLists}>{$t('session.csp.lists.initialize')}</button>
              {/if}
            {/if}

            {#if trafficCarsError}
              <p role="alert" style="color: var(--danger); white-space: pre-wrap">{$t('common.error')}: {trafficCarsError}</p>
            {/if}

            <div class="traffic-cars-columns" class:has-library={trafficLists?.initialized}>
            <div class="traffic-cars-section">
              <div class="traffic-section-heading">
                <h3>{trafficLists?.initialized ? $t('session.csp.lists.cars_title', { values: { count: trafficCars.length } }) : $t('session.csp.traffic_car_manage')}</h3>
                <button type="button" class="filter-btn" disabled={trafficCarBusy} onclick={chooseTrafficCar}>
                  {trafficLists?.initialized ? $t('session.csp.lists.add_from_cars') : $t('session.csp.traffic_car_choose')}
                </button>
              </div>
              <p class="traffic-hint">{$t('session.csp.traffic_help.car_colors')}</p>
              {#if !trafficCarsError && trafficCars.length === 0}
                <p class="traffic-hint">{trafficLists?.initialized ? $t('session.csp.lists.empty') : $t('session.csp.traffic_car_empty')}</p>
              {:else if trafficCars.length > 0}
                <input type="search" class="traffic-cars-search" bind:value={trafficCarsSearch} placeholder={$t('cars.search_placeholder')} aria-label={$t('cars.search_placeholder')} />
                <ul class="traffic-cars-list">
                  {#each filteredTrafficCars as id (id)}
                    {@const name = appState.cars.find(car => car.id === id)?.name || id}
                    <li>
                      <span class="traffic-car-name">{name}{#if name !== id} <small>({id})</small>{/if}</span>
                      <button type="button" class="filter-btn" disabled={trafficCarBusy} aria-label={trafficLists?.initialized ? $t('session.csp.lists.remove_car_label', { values: { car: name } }) : $t('session.csp.traffic_car_remove_label', { values: { car: name } })} onclick={() => removeTrafficCar(id)}>{trafficLists?.initialized ? $t('session.csp.lists.remove_car') : $t('session.csp.traffic_car_remove')}</button>
                    </li>
                  {:else}
                    <li>{$t('cars.empty')}</li>
                  {/each}
                </ul>
              {/if}
            </div>

            {#if trafficLists?.initialized}
              <div class="traffic-library">
                <div class="traffic-section-heading">
                  <h3>{$t('session.csp.lists.library_open')}</h3>
                </div>
                <p class="traffic-hint">{$t('session.csp.lists.library_hint')}</p>
                {#if trafficCarsError}
                  <p role="alert" style="color: var(--danger); white-space: pre-wrap">{$t('common.error')}: {trafficCarsError}</p>
                {/if}
                {#if trafficLists.cars.length === 0}
                  <p class="traffic-hint">{$t('session.csp.lists.library_empty')}</p>
                {:else}
                  <input type="search" class="traffic-cars-search" bind:value={trafficLibrarySearch} placeholder={$t('cars.search_placeholder')} aria-label={$t('session.csp.lists.library_search')} />
                  <ul class="traffic-cars-list">
                    {#each filteredTrafficLibrary as id (id)}
                      {@const name = appState.cars.find(car => car.id === id)?.name || id}
                      {@const inList = currentTrafficList?.cars.includes(id)}
                      {@const used = trafficLists.lists.some(list => list.cars.includes(id))}
                      <li>
                        <span class="traffic-car-name">{name}{#if name !== id} <small>({id})</small>{/if}</span>
                        {#if inList}
                          <span class="traffic-hint">{$t('session.csp.lists.in_list')}</span>
                        {:else}
                          <button type="button" class="filter-btn" disabled={trafficCarBusy} aria-label={$t('session.csp.lists.add_existing_label', { values: { car: name } })} onclick={() => changeTrafficList('add', trafficLists!.selected, '', id)}>{$t('session.csp.lists.add_existing')}</button>
                        {/if}
                        <button type="button" class="filter-btn" disabled={trafficCarBusy || used} aria-label={$t('session.csp.lists.purge_label', { values: { car: name } })} onclick={() => purgeTrafficCar(id)}>{$t('session.csp.lists.purge')}</button>
                      </li>
                    {:else}
                      <li>{$t('cars.empty')}</li>
                    {/each}
                  </ul>
                {/if}
              </div>
            {/if}
            </div>
            <div class="traffic-cars-actions traffic-folder-actions">
              <button type="button" class="filter-btn" onclick={openTrafficData}>{$t('session.csp.traffic_car_open_folder')}</button>
              <button type="button" class="filter-btn" disabled={trafficCarBusy} onclick={refreshTrafficCars}>{$t('session.csp.traffic_car_refresh')}</button>
            </div>
          </section>
        {/if}
        </div>
        </div>
        <dialog bind:this={trafficHelpDialog} class="qacrl-dialog driver-help-dialog" aria-labelledby="traffic-help-title"
          oncancel={(event) => { if (trafficBusy) event.preventDefault(); }}>
          <div class="qacrl-dialog-header">
            <div class="qacrl-dialog-icon">ℹ️</div>
            <div id="traffic-help-title" class="qacrl-dialog-title">{$t('session.csp.traffic_help.title')}</div>
          </div>
          <div class="qacrl-dialog-body driver-help-body">
            <section class="traffic-help-section">
              <h3>{$t('session.csp.traffic_help.track_title')}</h3>
              <p>{$t('session.csp.traffic_help.track')}</p>
              <p>{$t('session.csp.traffic_help.track_create')}</p>
              <button type="button" class="filter-btn" onclick={() => openTrafficHelpLink('https://github.com/ac-custom-shaders-patch/acc-lua-internal/tree/main/included-tools/traffic')}>{$t('session.csp.traffic_help.docs_link')}</button>
            </section>
            <section class="traffic-help-section">
              <h3>{$t('session.csp.traffic_help.tool_title')}</h3>
              {#if trafficStatus}
                {#if trafficStatus.state === 'disabled'}
                  <p>{$t('session.csp.traffic_help.tool_disabled')}</p>
                {:else if trafficStatus.state === 'incomplete'}
                  <p>{$t('session.csp.traffic_incomplete')}</p>
                {:else if trafficStatus.state === 'active'}
                  <p>{$t(trafficStatus.data_present ? 'session.csp.traffic_help.tool_ready' : 'session.csp.traffic_help.tool_needs_data')}</p>
                {:else}
                  <p>{$t('session.csp.traffic_help.tool_missing')}</p>
                {/if}
                {#if trafficStatus.state === 'active' || trafficStatus.state === 'disabled'}
                  <button type="button" class="filter-btn" disabled={trafficBusy} onclick={installTraffic}>{$t('session.csp.traffic_help.install')}</button>
                {/if}
              {/if}
              {#if trafficProgress}
                <div role="status" aria-live="polite">
                  <p>{$t(`session.csp.traffic_help.${trafficProgress.phase}`)}</p>
                  {#if trafficProgress.total}
                    <progress value={trafficProgress.current} max={trafficProgress.total} aria-label={$t(`session.csp.traffic_help.${trafficProgress.phase}`)}></progress>
                  {:else}
                    <progress aria-label={$t(`session.csp.traffic_help.${trafficProgress.phase}`)}></progress>
                  {/if}
                </div>
              {/if}
              {#if trafficInstallResult}
                <p role="status">{$t('session.csp.traffic_help.install_result', { values: trafficInstallResult })}</p>
              {/if}
            </section>
            <section class="traffic-help-section">
              <h3>{$t('session.csp.traffic_help.cars_title')}</h3>
              <p>{$t('session.csp.traffic_help.cars_description')}</p>
              <p>{$t('session.csp.traffic_help.car_colors')}</p>
            </section>
            {#if trafficHelpError}
              <p role="alert" style="color: var(--danger); white-space: pre-wrap">{$t('common.error')}: {trafficHelpError}</p>
            {/if}
          </div>
          <div class="qacrl-dialog-footer">
            <button type="button" class="filter-btn qacrl-dialog-btn-ok" disabled={trafficBusy} onclick={() => trafficHelpDialog.close()}>{$t('dialog.ok')}</button>
          </div>
        </dialog>
      {/if}
      {#if selectedMode.id === 'driver-interview'}
        <button type="button" class="filter-btn" onclick={() => { driverHelpError = ''; driverHelpDialog.showModal(); }}>
          {$t('session.csp.driver_help_open')}
        </button>
        <dialog bind:this={driverHelpDialog} class="qacrl-dialog driver-help-dialog" aria-labelledby="driver-help-title">
          <div class="qacrl-dialog-header">
            <div class="qacrl-dialog-icon">ℹ️</div>
            <div id="driver-help-title" class="qacrl-dialog-title">{$t('session.csp.driver_help_title')}</div>
          </div>
          <div class="qacrl-dialog-body driver-help-body">
            {#if selectedMode.allowed_tracks}
              <p>{$t('session.csp.track_rule')}: {cspModeText(selectedMode.allowed_tracks, 'constraints', $t)}</p>
            {/if}
            {#if selectedMode.allowed_cars}
              <p>{cspModeCarRule(selectedMode, $t)}</p>
            {/if}
            <button type="button" class="filter-btn" onclick={() => openDriverHelpLink('https://www.overtake.gg/downloads/driver-the-interview.38965/')}>{$t('session.csp.driver_track_link')}</button>
            <button type="button" class="filter-btn" onclick={() => openDriverHelpLink('https://assettocorsamods.net/resources/the-parking-interview.58/')}>{$t('session.csp.driver_parking_link')}</button>
            <button type="button" class="filter-btn" onclick={() => openDriverHelpLink('https://www.assettoworld.com/car/buick-gsx-1')}>{$t('session.csp.driver_car_link')}</button>
            {#if driverHelpError}
              <p role="alert" style="color: var(--danger); white-space: pre-wrap">{$t('common.error')}: {driverHelpError}</p>
            {/if}
          </div>
          <div class="qacrl-dialog-footer">
            <button type="button" class="filter-btn qacrl-dialog-btn-ok" onclick={() => driverHelpDialog.close()}>{$t('dialog.ok')}</button>
          </div>
        </dialog>
      {/if}
      {#if selectedMode.id !== 'driver-interview' && selectedMode.id !== 'traffic' && selectedMode.id !== 'rally' && !(selectedMode.id === 'overtake' && selectedMode.allowed_tracks === 'pits>1') && selectedMode.allowed_tracks}
        <p>{$t('session.csp.track_rule')}: {cspModeText(selectedMode.allowed_tracks, 'constraints', $t)}</p>
      {/if}
      {#if selectedMode.id !== 'driver-interview' && selectedMode.allowed_cars}
        <p>{cspModeCarRule(selectedMode, $t)}</p>
      {/if}
      {#if visibleModeSettings.length || selectedMode.id === 'traffic'}
        <div class="group-title">{$t('session.csp.settings')}</div>
        {#if selectedMode.id === 'traffic'}
          <div class="row">
            <div class="field">
              <label for="traffic-lod-distance">{$t('session.csp.traffic_lod.label')}</label>
              {#if trafficLod !== null}
                <output for="traffic-lod-distance">{trafficLodDraft} m</output>
                <input type="range" class="ini-range" id="traffic-lod-distance" min="10" max="100" step="5"
                  value={trafficLodDraft ?? trafficLod} disabled={trafficLodBusy}
                  oninput={(event) => { trafficLodDraft = Number(event.currentTarget.value); }}
                  onchange={(event) => saveTrafficLod(Number(event.currentTarget.value))} />
                {#if !isSliderValueValid(String(trafficLodDraft), { min: 10, max: 100, step: 5 })}
                  <span role="alert" style="font-size: 0.75rem; color: var(--danger)">{$t('session.csp.traffic_help.value_outside_range')}</span>
                {/if}
              {/if}
              <span style="font-size: 0.75rem; color: var(--text-tertiary)">{$t('session.csp.traffic_lod.hint')}</span>
              {#if trafficLodError}
                <span role="alert" style="color: var(--danger); white-space: pre-wrap">{$t('common.error')}: {trafficLodError}</span>
                <button type="button" class="filter-btn" disabled={trafficLodBusy} onclick={refreshTrafficLod}>{$t('session.csp.traffic_car_refresh')}</button>
              {/if}
            </div>
          </div>
        {/if}
        {#each visibleModeSettings as setting (`${setting.section}:${setting.key}`)}
          {@const slider = trafficSettingSlider(selectedMode.id, setting.section, setting.key)}
          <div class="row">
            <div class="field">
              <label for={`csp-${setting.section}-${setting.key}`}>{cspModeText(setting.label, 'labels', $t)}</label>
              {#if slider}
                <output for={`csp-${setting.section}-${setting.key}`}>{rangeDrafts[setting.key] ?? setting.value}</output>
                <input type="range" class="ini-range" id={`csp-${setting.section}-${setting.key}`}
                  min={slider.min} max={slider.max} step={slider.step} value={rangeDrafts[setting.key] ?? setting.value}
                  oninput={(event) => { rangeDrafts[setting.key] = event.currentTarget.value; }}
                  onchange={(event) => saveModeSetting(setting, event.currentTarget.value, event.currentTarget)} />
                {#if !isSliderValueValid(rangeDrafts[setting.key] ?? setting.value, slider)}
                  <span role="alert" style="font-size: 0.75rem; color: var(--danger)">{$t('session.csp.traffic_help.value_outside_range')}</span>
                {/if}
              {:else if setting.hint.toLowerCase() === '1 or 0'}
                <select id={`csp-${setting.section}-${setting.key}`} value={setting.value}
                  onchange={(event) => saveModeSetting(setting, event.currentTarget.value, event.currentTarget)}>
                  <option value="1">{$t('common.yes')}</option>
                  <option value="0">{$t('common.no')}</option>
                </select>
              {:else}
                <input id={`csp-${setting.section}-${setting.key}`} value={setting.value}
                  onchange={(event) => saveModeSetting(setting, event.currentTarget.value, event.currentTarget)} />
              {/if}
              {#if setting.hint && setting.hint.toLowerCase() !== '1 or 0'}<span style="font-size: 0.75rem; color: var(--text-tertiary)">{cspModeText(setting.hint, 'hints', $t)}</span>{/if}
            </div>

          </div>
        {/each}
      {/if}
    {/if}

    {#if appState.session.type !== 'RACE_QUICK' && appState.session.type !== 'RACE_WEEKEND' && selectedMode?.base_mode !== 'RACE'}
      <div class="row">
        <div class="field">
          <label for="qarl-session-duration">{$t('session.session.duration_label')}</label>
          <input id="qarl-session-duration" type="number" bind:value={appState.session.sessionMinutes} min="1" max="240" />
        </div>
      </div>
    {/if}

    {#if appState.session.type === 'RACE_QUICK' || appState.session.type === 'RACE_WEEKEND' || selectedMode?.base_mode === 'RACE'}
      <div class="row">
        <!-- ⭐ On cache les essais/qualifs si c'est une course rapide -->
        {#if appState.session.type === 'RACE_WEEKEND'}
          <div class="field">
            <label for="qarl-session-practice">{$t('session.session.practice_label')}</label>
            <input id="qarl-session-practice" type="number" bind:value={appState.session.practiceMinutes} min="0" max="240" />
          </div>
          <div class="field">
            <label for="qarl-session-qualify">{$t('session.session.qualify_label')}</label>
            <input id="qarl-session-qualify" type="number" bind:value={appState.session.qualifyMinutes} min="0" max="120" />
          </div>
        {/if}
        <div class="field">
          <label for="qarl-session-laps">{$t('session.session.laps_label')}</label>
          <input id="qarl-session-laps" type="number" bind:value={appState.session.laps} min="1" max="99" />
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .driver-help-dialog:not([open]) {
    display: none;
  }
  .driver-help-dialog {
    margin: auto;
  }
  .driver-help-dialog::backdrop {
    background: rgba(0, 0, 0, 0.65);
    backdrop-filter: blur(6px);
  }
  .driver-help-body {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .traffic-help-section {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .traffic-help-section h3, .traffic-help-section p {
    margin: 0;
  }
  .traffic-help-section progress {
    width: 100%;
    accent-color: var(--accent);
  }
  .traffic-cars-panel {
    margin-top: 12px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .traffic-cars-columns {
    max-width: 900px;
  }
  .traffic-cars-columns.has-library {
    max-width: none;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 480px), 1fr));
    grid-auto-rows: 1fr;
    align-items: stretch;
    gap: 16px;
  }
  .traffic-cars-toggle {
    width: 100%;
    background: none;
    border: 0;
    text-align: left;
  }
  .traffic-cars-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .traffic-cars-panel .filter-btn,
  .traffic-cars-panel select,
  .traffic-cars-panel input[type="search"] {
    box-sizing: border-box;
    min-height: 42px;
  }
  .traffic-list-controls {
    display: flex;
    align-items: end;
    flex-wrap: wrap;
    gap: 12px;
  }
  .traffic-list-select {
    display: flex;
    flex-direction: column;
    gap: 6px;
    flex: 1 1 220px;
    max-width: 300px;
  }
  .traffic-list-select label {
    font-size: 0.8rem;
    color: var(--text-secondary);
  }
  .traffic-hint {
    margin: 0;
    color: var(--text-secondary);
    font-size: 0.82rem;
    line-height: 1.5;
  }
  .traffic-cars-section, .traffic-library {
    border: 1px solid var(--border);
    border-radius: var(--r-sm);
    padding: 14px;
  }
  .traffic-section-heading {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
    min-height: 42px;
    margin-bottom: 8px;
  }
  .traffic-section-heading h3 {
    margin: 0;
    font-size: 0.95rem;
  }
  .traffic-folder-actions {
    padding-top: 2px;
  }
  .traffic-cars-list {
    max-height: 260px;
    overflow-y: auto;
    list-style: none;
    padding: 0;
    margin: 8px 0 0;
  }
  .traffic-cars-list li {
    display: flex;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
    padding: 8px;
    border-bottom: 1px solid var(--border);
  }
  .traffic-car-name {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .traffic-car-name small {
    margin-left: 0.35em;
    color: var(--text-secondary);
  }
  .traffic-cars-search {
    display: block;
    margin-top: 12px;
    width: min(100%, 400px);
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    color: var(--text-primary);
    padding: 10px 12px;
    border-radius: var(--r-sm);
    font: inherit;
  }
  .traffic-cars-search:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
</style>

<!-- ⭐ SOUS-ONGLET 2 : COURSE & IA -->
<div class="subtab-content" class:active={activeSubTab === 'subtab-race-ia'}>
  <div class="group">
    <div class="group-title">{$t('session.race_ia.group_opponents')}</div>
    <div class="row">
      {#if appState.session.gridType !== 'CUSTOM_GRID'}
        <div class="field">
          <label for="qarl-session-opponents">{$t('session.race_ia.opponents_count')}</label>
          <input 
            type="number" 
            id="qarl-session-opponents"
            bind:value={appState.session.opponentsCount} 
            min="0" 
            max={maxOpponents}
            onchange={(e) => {
              const val = parseInt(e.currentTarget.value);
              if (val > maxOpponents) {
                appState.session.opponentsCount = maxOpponents;
              } else if (isNaN(val) || val < 0) {
                appState.session.opponentsCount = 0;
              }
            }}
          />
          <span style="font-size: 0.7rem; color: var(--text-tertiary); margin-top: 4px;">
            {#if selectedMode?.id === 'revenant'}
              {$t('session.csp.revenant_opponent_limit', { values: { max: maxOpponents } })}
            {:else if selectedMode?.id === 'overtake' && !appState.selectedTrackLayout?.pitboxes}
              {$t('session.csp.overtake_unknown_limit', { values: { max: maxOpponents } })}
            {:else}
              Max : {maxOpponents} (limite du circuit)
            {/if}
          </span>
        </div>
      {/if}
      <!-- ⭐ Type de Grille (Cohérence) -->
      <div class="field">
        <label for="qarl-session-grid-type">{$t('session.race_ia.grid_type')}</label>
        <select id="qarl-session-grid-type" bind:value={appState.session.gridType}>
          <option value="SAME_CAR">{$t('session.race_ia.grid_same_car')}</option>
          <option value="RANDOM">{$t('session.race_ia.grid_random')}</option>
          
          <optgroup label={$t('session.race_ia.grid_coherence_group').toUpperCase()}>
            <option value="SAME_CLASS">{$t('session.race_ia.grid_same_class')}</option>
            <option value="SAME_BRAND">{$t('session.race_ia.grid_same_brand')}</option>
            <option value="SAME_ERA_CLASS">{$t('session.race_ia.grid_same_era_class')}</option>
            <option value="SIMILAR_POWER_3">{$t('session.race_ia.grid_similar_power_3')}</option>
            <option value="SIMILAR_POWER_5">{$t('session.race_ia.grid_similar_power_5')}</option>
            <option value="SIMILAR_PWRATIO_3">{$t('session.race_ia.grid_similar_pwratio_3')}</option>
            <option value="SIMILAR_PWRATIO_5">{$t('session.race_ia.grid_similar_pwratio_5')}</option>
          </optgroup>
          
          <optgroup label="Personnalisé">
            <option value="CUSTOM_GRID">{$t('session.race_ia.grid_custom')}</option>
          </optgroup>
        </select>
      </div>

      <!-- ⭐ NOUVEAU : Restriction (affiché seulement si ce n'est pas Custom ou Same Car) -->
      {#if appState.session.gridType !== 'CUSTOM_GRID' && appState.session.gridType !== 'SAME_CAR'}
        <div class="field">
          <label for="qarl-session-grid-restriction">{$t('session.race_ia.grid_restriction_label')}</label>
          <select id="qarl-session-grid-restriction" bind:value={appState.session.gridRestriction}>
            <option value="ALL">{$t('session.race_ia.grid_restriction_all')}</option>
            <option value="KUNOS">{$t('session.race_ia.grid_restriction_kunos')}</option>
            <option value="MODS">{$t('session.race_ia.grid_restriction_mods')}</option>
          </select>
        </div>
      {/if}
    </div>

    <!-- ⭐ C'EST ICI QUE LE NOUVEAU BLOC COMMENCE ⭐ -->
    {#if appState.session.gridType === 'CUSTOM_GRID'}
      <div class="group" style="margin-top: 15px; background: var(--bg-elevated); padding: 15px; border-radius: var(--r-sm); border: 1px solid var(--border);">
        <div style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 15px;">
          <div style="font-weight: 600; color: var(--text-secondary);">{$t('session.race_ia.custom_grid_title')}</div>
          <div style="font-size: 0.8rem; color: var(--text-tertiary);">
            {$t('session.race_ia.custom_grid_total', { values: { total: appState.session.customGrid.reduce((acc: number, row: any) => acc + (parseInt(row.quantity) || 0), 0), max: maxOpponents } })}
          </div>
          {#if selectedMode?.id === 'revenant' && appState.session.customGrid.reduce((acc: number, row: any) => acc + (parseInt(row.quantity) || 0), 0) > 1}
            <p role="alert" style="color: var(--danger)">{$t('session.csp.revenant_grid_exceeded')}</p>
          {/if}
        </div>
        
        {#if appState.session.customGrid.length === 0}
          <div style="text-align: center; padding: 20px; color: var(--text-tertiary); font-style: italic; font-size: 0.85rem;">
            {$t('session.race_ia.custom_grid_empty')}
          </div>
        {:else}
          <div style="display: flex; flex-direction: column; gap: 4px;">
            {#each appState.session.customGrid as row, i}
              <div style="display: flex; gap: 8px; align-items: center; background: var(--bg-base); padding: 4px 8px; border-radius: var(--r-xs); flex-wrap: wrap;">
                
                <button 
                  class="filter-btn" 
                  onclick={() => {
                    appState.modalOpen = true;
                    appState.modalType = 'custom_grid_car';
                    appState.modalContext = { rowIndex: i };
                  }}
                  style="flex: 2; min-width: 150px; height: 56px; display: flex; align-items: center; gap: 12px; text-align: left; overflow: hidden; padding: 4px 10px; background: var(--bg-elevated); border: 1px solid var(--border); border-radius: var(--r-sm);"
                  title={$t('session.race_ia.custom_grid_choose_car')}
                >
                  {#if row.carId && appState.cars.find(c => c.id === row.carId)}
                    {@const selectedCar = appState.cars.find(c => c.id === row.carId)}
                    {#if selectedCar.image_path}
                      <img src={convertFileSrc(selectedCar.image_path)} style="height: 40px; width: 72px; object-fit: cover; border-radius: 4px; flex-shrink: 0;" alt="" />
                    {:else}
                      <span style="font-size: 1.2rem; flex-shrink: 0;">🚗</span>
                    {/if}
                    <span style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{selectedCar.name}</span>
                  {:else}
                    <span style="color: var(--text-tertiary);">{$t('session.race_ia.custom_grid_car_placeholder')}</span>
                  {/if}
                </button>

                {#if parseInt(row.quantity) > 1}
                  <div style="flex: 1; min-width: 120px; height: 56px; display: flex; align-items: center; color: var(--text-tertiary); font-size: 0.85rem; font-style: italic; background: var(--bg-elevated); border-radius: var(--r-sm); border: 1px solid var(--border); padding: 0 12px;">
                    {$t('session.race_ia.custom_grid_random_skins')}
                  </div>
                {:else}
                  <select bind:value={row.skinId} style="flex: 1; min-width: 120px; height: 56px; padding: 0 10px; background: var(--bg-elevated); border: 1px solid var(--border); border-radius: var(--r-sm);">
                    {#if row.carId}
                      {#each appState.cars.find(c => c.id === row.carId)?.skins || [] as skin}
                        <option value={skin.name}>{skin.name}</option>
                      {/each}
                    {:else}
                      <option value="">{$t('session.race_ia.custom_grid_skin_placeholder')}</option>
                    {/if}
                  </select>
                {/if}

               <input type="text" bind:value={row.driverName} placeholder={$t('session.race_ia.custom_grid_driver_placeholder')} style="flex: 1; min-width: 100px; height: 56px; padding: 0 10px; background: var(--bg-elevated); border: 1px solid var(--border); border-radius: var(--r-sm);" />

                <input type="number" bind:value={row.quantity} min="1" max={selectedMode?.id === 'revenant' ? 1 : undefined}
                  onchange={(event) => {
                    if (selectedMode?.id === 'revenant' && Number(event.currentTarget.value) > 1) row.quantity = 1;
                  }}
                  style="width: 60px; height: 56px; text-align: center; background: var(--bg-elevated); border: 1px solid var(--border); border-radius: var(--r-sm);" title="Quantité" />

                <button class="filter-btn" onclick={() => { appState.session.customGrid.splice(i, 1); }} style="height: 56px; padding: 0 16px; color: var(--danger); border: 1px solid var(--border); border-radius: var(--r-sm); background: var(--bg-elevated);">✖</button>
              </div>
            {/each}
          </div>
        {/if}
        
        <button 
          class="filter-btn" 
          disabled={selectedMode?.id === 'revenant' && appState.session.customGrid.length >= 1}
          onclick={() => { appState.session.customGrid.push({ carId: '', skinId: '', driverName: '', quantity: 1 }); }} 
          style="margin-top: 15px; width: 100%; background-color: var(--accent); color: white; border-color: var(--accent);"
        >
          {$t('session.race_ia.custom_grid_add')}
        </button>
      </div>
    {/if}
    <!-- ⭐ FIN DU NOUVEAU BLOC ⭐ -->
    
    <div class="row">
      <div class="field">
        <label for="qarl-session-start-position">{$t('session.race_ia.start_position')}</label>
        <select id="qarl-session-start-position" bind:value={appState.session.startingPositionMode}>
          <option value="LAST">{$t('session.race_ia.pos_last')}</option>
          <option value="RANDOM">{$t('session.race_ia.pos_random')}</option>
          <option value="FIRST">{$t('session.race_ia.pos_first')}</option>
          <option value="SECOND">{$t('session.race_ia.pos_second')}</option>
          <option value="THIRD">{$t('session.race_ia.pos_third')}</option>
          <option value="CUSTOM">{$t('session.race_ia.pos_custom')}</option>
        </select>
      </div>
      {#if appState.session.startingPositionMode === 'CUSTOM'}
        <div class="field">
          <label for="qarl-session-exact-position">{$t('session.race_ia.pos_exact')}</label>
          <input id="qarl-session-exact-position" type="number" bind:value={appState.session.customStartPos} min="1" max="100" />
        </div>
      {/if}

      <!-- ⭐ NOUVEAU : Écart de grille (seulement pour Dernier) -->
      {#if appState.session.startingPositionMode === 'LAST'}
        <div class="field">
          <label for="qarl-session-grid-offset">{$t('session.race_ia.grid_offset')}</label>
          <div style="display: flex; align-items: center; gap: 10px;">
            <input 
              type="range" 
              id="qarl-session-grid-offset"
              bind:value={appState.session.gridOffset} 
              min="0" 
              max={maxGridOffset} 
              step="1" 
              style="flex: 1;" 
            />
            <input 
              type="number" 
              aria-label={$t('session.race_ia.grid_offset')}
              bind:value={appState.session.gridOffset} 
              min="0" 
              max={maxGridOffset}
              style="width: 70px; text-align: center;"
              title="Nombre de slots vides"
            />
          </div>
          <span style="font-size: 0.7rem; color: var(--text-tertiary); margin-top: 4px;">
            Max : {maxGridOffset} (basé sur la taille de la grille)
          </span>
        </div>
      {/if}

      <div class="field">
        <label for="qarl-session-jump-start">{$t('session.race_ia.jump_start')}</label>
        <select id="qarl-session-jump-start" bind:value={appState.session.jumpStartPenalty}>
          <option value={0}>{$t('session.race_ia.jump_disabled')}</option>
          <option value={1}>{$t('session.race_ia.jump_drivethrough')}</option>
          <option value={2}>{$t('session.race_ia.jump_stopgo')}</option>
        </select>
      </div>
    </div>
  </div>

  <div class="group">
    <div class="group-title">{$t('session.race_ia.group_ai')}</div>
    <div class="row">
      <div class="field">
        <label id="qarl-session-ai-level-label" for="qarl-session-ai-level">{$t('session.race_ia.ai_level', { values: { level: appState.session.aiLevel, var: appState.session.aiLevelVar } })}</label>
        <input id="qarl-session-ai-level" type="range" bind:value={appState.session.aiLevel} min="50" max="100" />
        <input type="range" aria-labelledby="qarl-session-ai-level-label" bind:value={appState.session.aiLevelVar} min="0" max="20" />
      </div>
      <div class="field">
        <label id="qarl-session-ai-aggression-label" for="qarl-session-ai-aggression">{$t('session.race_ia.ai_aggression', { values: { level: appState.session.aiAggression, var: appState.session.aiAggressionVar } })}</label>
        <input id="qarl-session-ai-aggression" type="range" bind:value={appState.session.aiAggression} min="0" max="100" />
        <input type="range" aria-labelledby="qarl-session-ai-aggression-label" bind:value={appState.session.aiAggressionVar} min="0" max="50" />
      </div>
    </div>
  </div>

  <div class="group">
    <div class="group-title">{$t('session.pilot.group_balancing')}</div>
    <div class="row">
      <div class="field">
        <label class="check"><input type="checkbox" bind:checked={appState.session.fixedSetup} /> {$t('session.pilot.fixed_setup')}</label>
      </div>
    </div>
    <div class="row">
      <div class="field">
        <label for="qarl-session-ballast">{$t('session.pilot.ballast')} : {appState.session.ballast} kg</label>
        <input id="qarl-session-ballast" type="range" bind:value={appState.session.ballast} min="0" max="200" step="5" />
      </div>
      <div class="field">
        <label for="qarl-session-restrictor">{$t('session.pilot.restrictor')} : {appState.session.restrictor} %</label>
        <input id="qarl-session-restrictor" type="range" bind:value={appState.session.restrictor} min="0" max="100" step="5" />
      </div>
    </div>
  </div>
</div>

<!-- ⭐ SOUS-ONGLET 3 : PILOTE & RÉALISME -->
<div class="subtab-content" class:active={activeSubTab === 'subtab-pilot-realism'}>
  
  <!-- ⭐ NOUVEAU : Barre de gestion des presets -->
  <div class="group" style="padding: 15px; margin-bottom: 15px; background: var(--bg-elevated); border-left: 4px solid var(--accent);">
    <div class="row" style="align-items: flex-end;">
      <!-- Charger un preset -->
      <div class="field">
        <label for="qarl-session-load-preset">{$t('session.pilot.load_preset')}</label>
        <div style="display: flex; gap: 8px;">
          <select 
            id="qarl-session-load-preset"
            bind:value={selectedAssistPreset} 
            onchange={loadAssistPreset} 
            class="ini-select" 
            style="flex: 1;"
          >
            <option value="">{$t('session.pilot.choose_preset')}</option>
            {#each assistsPresets as p}
              <option value={p}>{p}</option>
            {/each}
          </select>
          
          <button 
            class="filter-btn" 
            onclick={deleteAssistPreset} 
            disabled={!selectedAssistPreset}
            title={$t('session.pilot.delete_preset')}
            style="padding: 8px 12px; color: #e57373; border-color: rgba(229, 115, 115, 0.4);"
          >
            🗑️
          </button>
        </div>
      </div>

      <!-- Sauvegarder un nouveau preset -->
      <div class="field">
        <label for="qarl-session-save-preset">{$t('session.pilot.save_preset')}</label>
        <div style="display: flex; gap: 8px;">
          <input id="qarl-session-save-preset" type="text" bind:value={newAssistPresetName} placeholder={$t('session.pilot.preset_name_placeholder')} style="flex: 1;" />
          <button class="filter-btn" onclick={saveAssistPreset} style="background-color: var(--accent); color: white; border-color: var(--accent);">💾 {$t('common.save')}</button>
        </div>
      </div>
    </div>
  </div>

  <div class="group">
    <div class="group-title">{$t('session.pilot.group_assists')}</div>
    
    <div class="row">
      <div class="field"><label class="check"><input type="checkbox" bind:checked={appState.session.assists.autoGearbox} /> {$t('session.pilot.auto_gearbox')}</label></div>
      <div class="field"><label class="check"><input type="checkbox" bind:checked={appState.session.assists.autoClutch} /> {$t('session.pilot.auto_clutch')}</label></div>
    </div>
    <div class="row">
      <div class="field"><label class="check"><input type="checkbox" bind:checked={appState.session.assists.autoblip} /> {$t('session.pilot.autoblip')}</label></div>
      <div class="field"><label class="check"><input type="checkbox" bind:checked={appState.session.assists.idealLine} /> {$t('session.pilot.ideal_line')}</label></div>
    </div>
    
    <!-- ⭐ NOUVEAU : Couvertures chauffantes & FOV -->
    <div class="row">
      <div class="field">
        <label class="check"><input type="checkbox" bind:checked={appState.session.assists.tyreBlankets} /> {$t('session.pilot.tyre_blankets')}</label>
      </div>
      
      <!-- ⭐ Slider FOV -->
      <div class="field">
        <label for="qarl-session-fov">{$t('session.pilot.fov')} : {currentFov}°</label>
        <input 
          id="qarl-session-fov"
          type="range" 
          min="5" 
          max="180" 
          step="1" 
          value={currentFov} 
          oninput={(e) => updateFov(parseInt(e.currentTarget.value))}
          title={$t('session.pilot.fov_tooltip')}
        />
      </div>
    </div>
    <div class="row">
      <div class="field">
        <label for="qarl-session-tc">{$t('session.pilot.tc')}</label>
        <select id="qarl-session-tc" bind:value={appState.session.assists.tc}>
          <option value={0}>{$t('session.pilot.assist_off')}</option>
          <option value={1}>{$t('session.pilot.assist_factory')}</option>
          <option value={2}>{$t('session.pilot.assist_on')}</option>
        </select>
      </div>
      <div class="field">
        <label for="qarl-session-abs">{$t('session.pilot.abs')}</label>
        <select id="qarl-session-abs" bind:value={appState.session.assists.abs}>
          <option value={0}>{$t('session.pilot.assist_off')}</option>
          <option value={1}>{$t('session.pilot.assist_factory')}</option>
          <option value={2}>{$t('session.pilot.assist_on')}</option>
        </select>
      </div>
    </div>
  </div>

  <div class="group">
    <div class="group-title">{$t('session.pilot.group_realism')}</div>
    <div class="row">
      <div class="field">
        <label for="qarl-session-fuel">{$t('session.pilot.fuel', { values: { value: appState.session.assists.fuelRate } })}</label>
        <input id="qarl-session-fuel" type="range" bind:value={appState.session.assists.fuelRate} min="0" max="5" step="1" />
      </div>
      <div class="field">
        <label for="qarl-session-damage">{$t('session.pilot.damage', { values: { value: appState.session.assists.mechanicalDamage } })}</label>
        <input id="qarl-session-damage" type="range" bind:value={appState.session.assists.mechanicalDamage} min="0" max="100" step="10" />
      </div>
    </div>
    <div class="row">
      <div class="field">
        <label for="qarl-session-tyre-wear">{$t('session.pilot.tyre_wear', { values: { value: appState.session.assists.tyreWear } })}</label>
        <input id="qarl-session-tyre-wear" type="range" bind:value={appState.session.assists.tyreWear} min="0" max="5" step="1" />
      </div>
      <div class="field">
        <label for="qarl-session-slipstream">{$t('session.pilot.slipstream', { values: { value: appState.session.assists.slipstream } })}</label>
        <input id="qarl-session-slipstream" type="range" bind:value={appState.session.assists.slipstream} min="0" max="5" step="1" />
      </div>
    </div>
  </div>

  <div class="group">
    <div class="group-title">{$t('session.pilot.group_track_conditions')}</div>
    <div class="row">
      <div class="field">
        <label class="check"><input type="checkbox" bind:checked={appState.session.assists.penalties} /> {$t('session.pilot.penalties')}</label>
      </div>
      <div class="field">
        <label class="check"><input type="checkbox" bind:checked={appState.session.ghostCar} /> {$t('session.pilot.ghost_car')}</label>
      </div>
    </div>
    <div class="row">
      <div class="field">
        <label for="qarl-session-tyres-out">{$t('session.pilot.tyres_out')}</label>
        <select id="qarl-session-tyres-out" bind:value={appState.session.allowedTyresOut}>
          <option value={-1}>{$t('session.pilot.tyres_out_unlimited')}</option>
          <option value={1}>{$t('session.pilot.tyres_out_strict')}</option>
          <option value={2}>{$t('session.pilot.tyres_out_normal')}</option>
          <option value={3}>{$t('session.pilot.tyres_out_wide')}</option>
        </select>
      </div>
      <div class="field">
        <label for="qarl-session-track-grip">{$t('session.pilot.track_grip')}</label>
        <select id="qarl-session-track-grip" bind:value={appState.session.trackGrip}>
          <option value={0}>{$t('session.pilot.track_grip_low')}</option>
          <option value={1}>{$t('session.pilot.track_grip_normal')}</option>
          <option value={2}>{$t('session.pilot.track_grip_high')}</option>
        </select>
      </div>
    </div>
    <div class="row">
      <div class="field">
        <label for="qarl-session-wind-speed">{$t('session.pilot.wind_speed')} : {appState.session.windSpeed} km/h</label>
        <input id="qarl-session-wind-speed" type="range" bind:value={appState.session.windSpeed} min="0" max="40" step="1" />
      </div>
      <div class="field">
        <label for="qarl-session-wind-direction">{$t('session.pilot.wind_direction')} : {appState.session.windDirection}°</label>
        <input id="qarl-session-wind-direction" type="range" bind:value={appState.session.windDirection} min="0" max="360" step="10" />
      </div>
    </div>
  </div>
</div>

<!-- ⭐ SOUS-ONGLET 4 : PRESETS -->
<div class="subtab-content" class:active={activeSubTab === 'subtab-presets'}>
  <div class="group">
    <div class="group-title">{$t('session.presets.group_save')}</div>
    <div class="row">
      <div class="field">
        <label for="qarl-session-preset-name">{$t('session.presets.name_label')}</label>
        <input id="qarl-session-preset-name" type="text" bind:value={presetName} placeholder={$t('session.presets.name_placeholder')} />
      </div>
      <div class="field" style="flex: 0; min-width: auto; justify-content: flex-end;">
        <button class="filter-btn" onclick={savePreset} style="padding: 10px 22px; background-color: var(--accent); color: white; border-color: var(--accent); white-space: nowrap;">
          {$t('session.presets.save_btn')}
        </button>
      </div>
    </div>
  </div>

  <div class="group">
    <div class="group-title">{$t('session.presets.group_saved')}</div>
    {#if presets.length === 0}
      <div style="text-align: center; padding: 30px; color: var(--text-tertiary); font-style: italic; font-size: 0.85rem;">
        {$t('session.presets.empty')}
      </div>
    {:else}
      {#each presets as p}
        <div class="preset-row" style="display: flex; justify-content: space-between; align-items: center; padding: 12px; border-bottom: 1px solid var(--border);">
          <div>
            <div style="font-weight: 600;">{p.name}</div>
            <div style="font-size: 0.75rem; color: var(--text-tertiary);">{$t('session.history.race_laps', { values: { count: p.data.laps } })}</div>
          </div>
          <button class="filter-btn" onclick={() => appState.session = p.data}>{$t('session.presets.load')}</button>
        </div>
      {/each}
    {/if}
  </div>
</div>

<!-- ⭐ SOUS-ONGLET 5 : HISTORIQUE -->
<div class="subtab-content" class:active={activeSubTab === 'subtab-history'}>
  <div class="group">
    <div class="group-title" style="display: flex; justify-content: space-between; align-items: center;">
      <span>{$t('session.history.group_title')}</span>
      {#if history.length > 0}
        <button class="filter-btn" onclick={clearHistory} style="font-size: 0.75rem; padding: 4px 10px;">{$t('session.history.clear_all')}</button>
      {/if}
    </div>

    {#if history.length === 0}
      <div style="text-align: center; padding: 30px; color: var(--text-tertiary); font-style: italic; font-size: 0.85rem;">
        {$t('session.history.empty')}
      </div>
    {:else}
      <div style="display: flex; flex-direction: column; gap: 10px; margin-top: 15px;">
        {#each history as h}
          {@const carImg = getCarImage(h.car_id, h.skin_id)}
          {@const carName = getCarName(h.car_id)}
          {@const trackName = getTrackName(h.track_id, h.layout_id)}
          
          <div style="display: flex; align-items: center; justify-content: space-between; background: var(--bg-elevated); border: 1px solid var(--border); border-radius: 6px; padding: 12px;">
            
            <!-- Infos -->
            <div style="display: flex; align-items: center; gap: 15px;">
              {#if carImg}
                <img src={carImg} style="width: 80px; height: 45px; object-fit: cover; border-radius: 4px; border: 1px solid var(--border-subtle);" alt={$t('sidebar.car')} />
              {:else}
                <div style="width: 80px; height: 45px; background: #000; border-radius: 4px;"></div>
              {/if}
              
              <div style="display: flex; flex-direction: column; gap: 3px;">
                <div style="font-weight: 600; font-size: 0.9rem; color: var(--text-primary);">
                  {carName} <span style="color: var(--text-tertiary); font-weight: normal;">•</span> {trackName}
                </div>
                <div style="font-size: 0.75rem; color: var(--text-secondary); display: flex; align-items: center; gap: 10px;">
                  <span>📅 {formatDate(h.date)}</span>
                  <span>{h.session_data.type.startsWith('CSP:') ? (appState.cspModes.find(mode => `CSP:${mode.id}` === h.session_data.type)?.name || h.session_data.type.slice(4)) : (h.session_data.type === 'RACE_QUICK' || h.session_data.type === 'RACE_WEEKEND') ? $t('session.history.race_laps', { values: { count: h.session_data.laps } }) : $t(`session.types.${h.session_data.type.toLowerCase()}`)}</span>
                  <span>{$t('session.history.ai_count', { values: { count: h.session_data.opponentsCount } })}</span>
                  <span>🕒 {String(h.session_data.weather.startHour).padStart(2, '0')}:{String(h.session_data.weather.startMinute).padStart(2, '0')}</span>
                  <span>{getWeatherIcon(h.weather_summary)} {translateWeatherName(h.weather_summary, h.weather_summary, $locale)}</span>
                </div>
              </div>
            </div>

            <!-- Boutons -->
            <div style="display: flex; gap: 8px;">
              <button class="filter-btn" onclick={() => launchFromHistory(h)} style="padding: 6px 14px; background-color: var(--accent); color: white; border-color: var(--accent); display: flex; align-items: center; gap: 6px;">
                {$t('session.history.launch')}
              </button>
              <button class="filter-btn" onclick={() => loadConfigFromHistory(h)} style="padding: 6px 14px;">
                {$t('session.history.load')}
              </button>
              <button class="filter-btn" onclick={(e) => deleteEntry(h.id, e)} style="padding: 6px 10px; color: var(--danger); border-color: var(--border);">
                🗑️
              </button>
            </div>

          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>