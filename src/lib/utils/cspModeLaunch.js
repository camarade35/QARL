import { get } from 'svelte/store';
import { t } from 'svelte-i18n';
import { invoke } from '@tauri-apps/api/core';
import { alert, confirm } from '$lib/stores/dialog.svelte';
import { cspModeCarRule, cspModeText } from '$lib/utils/cspModeText.js';
import { isDriverInterviewTrack, overtakeSlotStatus, revenantTrackStatus } from '$lib/utils/cspModeRules.js';

/**
 * @param {string} type
 * @param {{ id: string, base_mode: string, ai_limit: number | null, allowed_tracks: string, allowed_cars: string }[]} modes
 * @param {string} acPath
 * @param {number} aiCount
 * @param {string | null | undefined} trackId
 * @param {number | null | undefined} pitboxes
 * @param {string} layoutId
 */
export async function confirmCspModeLaunch(type, modes, acPath, aiCount, trackId, pitboxes, layoutId = '') {
  if (!type.startsWith('CSP:')) return true;
  const translate = get(t);
  const mode = modes.find(item => `CSP:${item.id}` === type);
  if (!mode) throw new Error(translate('session.csp.mode_missing'));
  const isDriverInterview = mode.id === 'driver-interview';
  if (isDriverInterview && !isDriverInterviewTrack(trackId)) {
    await alert(translate('session.csp.driver_track_required'), translate('session.csp.warning_title'), 'warning');
    return false;
  }
  const isOvertake = mode.id === 'overtake';
  const revenantTrack = revenantTrackStatus(mode.id, mode.allowed_tracks, pitboxes);
  if (revenantTrack === 'insufficient') {
    await alert(translate('session.csp.revenant_slots_insufficient'), translate('session.csp.warning_title'), 'warning');
    return false;
  }
  if (mode.id === 'revenant' && aiCount > 1) {
    await alert(translate('session.csp.revenant_grid_exceeded'), translate('session.csp.warning_title'), 'warning');
    return false;
  }
  const effectiveAiCount = mode.ai_limit == null ? aiCount : Math.min(aiCount, mode.ai_limit);
  const slots = isOvertake ? overtakeSlotStatus(pitboxes, effectiveAiCount) : null;
  if (slots?.state === 'exceeded') {
    await alert(translate('session.csp.overtake_slots_exceeded', { values: { count: effectiveAiCount, max: slots.max } }), translate('session.csp.warning_title'), 'warning');
    return false;
  }
  const warnings = [];
  if (mode.allowed_tracks && !isDriverInterview && mode.id !== 'rally' && !(mode.id === 'traffic' && mode.allowed_tracks === '#traffic-planner-ready') && !(isOvertake && mode.allowed_tracks === 'pits>1') && revenantTrack === 'not_applicable') warnings.push(`${translate('session.csp.track_rule')}: ${cspModeText(mode.allowed_tracks, 'constraints', translate)}`);
  if (mode.allowed_cars && !(isDriverInterview && mode.allowed_cars === 'buick gsx')) warnings.push(cspModeCarRule(mode, translate));
  if ((mode.base_mode === 'TRACK_DAY' || mode.base_mode === 'RACE') && mode.ai_limit !== 0 && effectiveAiCount === 0) {
    warnings.push(translate('session.csp.no_opponents'));
  }
  if (slots?.state === 'unknown') warnings.push(translate('session.csp.overtake_slots_unknown'));
  if (revenantTrack === 'unknown') warnings.push(translate('session.csp.revenant_slots_unknown'));
  if (mode.id === 'traffic') {
    const [status, hasTrackConfig] = await Promise.all([
      invoke('csp_traffic_tool_status', { acPath }),
      invoke('csp_traffic_track_has_config', { acPath, trackId, layoutId })
    ]);
    if (status.state !== 'active' && status.state !== 'disabled') warnings.push(translate(`session.csp.traffic_${status.state}`));
    if (status.state !== 'missing' && !status.data_present) warnings.push(translate('session.csp.traffic_data'));
    if (!hasTrackConfig) warnings.push(translate('session.csp.traffic_track_missing'));
  }
  if (warnings.length && !await confirm(warnings.join('\n\n'), translate('session.csp.warning_title'), 'warning',
    translate('session.csp.continue'), translate('common.cancel'))) return false;
  if (mode.id === 'traffic') {
    await invoke('csp_prepare_traffic_tool', { acPath });
    await invoke('traffic_lists_apply', { acPath });
  }
  return true;
}
