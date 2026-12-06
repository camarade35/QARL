/** @param {string | null | undefined} trackId */
export function isDriverInterviewTrack(trackId) {
  return trackId === 'driver' || trackId === 'acm_parking_interview';
}

/** @param {number | null | undefined} pitboxes @param {number} aiCount */
export function overtakeSlotStatus(pitboxes, aiCount) {
  if (!Number.isInteger(pitboxes) || pitboxes == null || pitboxes < 1) return { state: 'unknown', max: null };
  const max = pitboxes - 1;
  return { state: aiCount > max ? 'exceeded' : 'ok', max };
}

/** @param {string} modeId @param {string} allowedTracks @param {number | null | undefined} pitboxes */
export function revenantTrackStatus(modeId, allowedTracks, pitboxes) {
  if (modeId !== 'revenant' || allowedTracks !== 'pits>1') return 'not_applicable';
  const slots = overtakeSlotStatus(pitboxes, 1);
  return slots.state === 'exceeded' ? 'insufficient' : slots.state;
}

/** @param {string} modeId @param {string} section @param {string} key */
export function trafficSettingSlider(modeId, section, key) {
  if (modeId !== 'traffic' || section !== 'SETTINGS') return null;
  if (key === 'TRAFFIC_DENSITY') return { min: 100, max: 2500, step: 100 };
  if (key === 'SPEED_MULT') return { min: 0.2, max: 2, step: 0.1 };
  return null;
}

/** @param {string} value @param {{ min: number, max: number, step: number }} range */
export function isSliderValueValid(value, range) {
  if (!value.trim()) return false;
  const number = Number(value);
  return Number.isFinite(number) && number >= range.min && number <= range.max
    && Math.abs((number - range.min) / range.step - Math.round((number - range.min) / range.step)) < 0.000001;
}
