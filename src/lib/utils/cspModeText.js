/** @type {Record<string, string>} */
const constraints = {
  'karelia, btbfin_kanniranni, rally, #rally, hillclimb, #hillclimb @Something rally-like': 'rally',
  'driver, acm_parking_interview @Underground parking': 'parking',
  'pits>1': 'pits',
  '#traffic-planner-ready': 'traffic'
};

/** @type {Record<string, string>} */
const descriptions = {
  'A custom drift challenge mode with zones and scoring system.': 'drift',
  'Recreation of a starting mission from a classic Driver (1999) videogame.': 'driver',
  'Turn familiar tracks into an ice skating rink!': 'frozen',
  'Drive fast, overtake traffic, but don’t crash! Or slow down.': 'overtake',
  'Drive with a friend via a peer-to-peer connection.': 'p2p',
  'A variant of a rally mode.': 'rally',
  'A simple practice run with a different kind of ghost, with effects and physical collisions.': 'revenant',
  'Try a familiar car with SFP, a different tyre model, for a test.': 'sfp',
  'Drive around tracks densely filled with cars.': 'traffic',
  'Exit the car, walk around and get to other cars.': 'walking'
};

/** @type {Record<string, string>} */
const labels = {
  'Arcade Scoring (UI)': 'arcade_scoring',
  'Training mode (traffic light 15 times faster, DC starts without animation)': 'drift_training',
  'Training mode (timer runs ten times slower)': 'driver_training',
  'With snowflakes (add snowflakes despite the weather selected)': 'snowflakes',
  'Request missing skins (if a friend’s skin is not available locally, try to download it, as long as skins are below 10 MB compressed)': 'download_skins',
  'Share skins (if your friend doesn’t have your skin and request it, allow them to download it, as long as skins are below 10 MB compressed)': 'share_skins',
  'Frozen track': 'frozen_track',
  'Penalise going off-track': 'penalise_offtrack',
  'Penalise resets': 'penalise_resets',
  'Reset stuck car automatically': 'reset_automatically',
  'Start from': 'start_from',
  'Compatible with cars with car physics scripts (some of car physics scripts might malfunction, so please be careful)': 'car_physics_scripts',
  'Number of cars in traffic': 'traffic_density',
  'Top speed multiplier': 'speed_multiplier',
  'Carnage mode': 'carnage',
  'Show “press [E]” message': 'show_e'
};

/** @type {Record<string, string>} */
const hints = {
  'PIT for Pits, START for Starting Line, HOTLAP_START for Hotlap Start': 'start_from',
  'from 100 to 2500, round to 100': 'traffic_density',
  'from 0.2x to 2; perc.': 'speed_multiplier'
};

/**
 * Translate known CSP metadata without changing unknown third-party text.
 * @param {string} text
 * @param {'constraints'|'descriptions'|'labels'|'hints'} kind
 * @param {(key: string, options?: { default: string }) => string} translate
 */
export function cspModeText(text, kind, translate) {
  const entries = { constraints, descriptions, labels, hints }[kind];
  if (!Object.prototype.hasOwnProperty.call(entries, text)) return text;
  return translate(`session.csp.text.${kind}.${entries[text]}`, { default: text });
}

/**
 * @param {{ id: string, allowed_cars: string }} mode
 * @param {(key: string, options?: { default: string }) => string} translate
 */
export function cspModeCarRule(mode, translate) {
  if (mode.id === 'driver-interview' && mode.allowed_cars === 'buick gsx') {
    return translate('session.csp.driver_car_recommendation');
  }
  return `${translate('session.csp.car_rule')}: ${cspModeText(mode.allowed_cars, 'constraints', translate)}`;
}
