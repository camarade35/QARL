import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { addMessages, init, locale, t } from 'svelte-i18n';
import { get } from 'svelte/store';
import { cspModeCarRule, cspModeText } from '../src/lib/utils/cspModeText.js';

const languages = ['fr', 'en', 'de', 'es', 'it'];
const dictionaries = {};
for (const language of languages) {
  const messages = JSON.parse(readFileSync(new URL(`../src/lib/i18n/locales/${language}.json`, import.meta.url), 'utf8'));
  dictionaries[language] = messages;
  addMessages(language, messages);
}
init({ fallbackLocale: 'fr', initialLocale: 'fr' });

const rally = 'karelia, btbfin_kanniranni, rally, #rally, hillclimb, #hillclimb @Something rally-like';
for (const language of languages) {
  const csp = dictionaries[language].session.csp;
  assert.equal(dictionaries[language].setup.csp.warning_title, undefined);
  for (const [group, entries] of Object.entries(dictionaries.fr.session.csp.text)) {
    assert.deepEqual(Object.keys(csp.text[group]).sort(), Object.keys(entries).sort(), `${language}: ${group}`);
  }
  assert.deepEqual(Object.keys(csp.drift_help).sort(), Object.keys(dictionaries.fr.session.csp.drift_help).sort());
  assert.deepEqual(Object.keys(csp.overtake_help).sort(), Object.keys(dictionaries.fr.session.csp.overtake_help).sort());
  assert.deepEqual(Object.keys(csp.revenant_help).sort(), Object.keys(dictionaries.fr.session.csp.revenant_help).sort());
  assert.deepEqual(Object.keys(csp.walking_help).sort(), Object.keys(dictionaries.fr.session.csp.walking_help).sort());
  assert.deepEqual(Object.keys(csp.traffic_help).sort(), Object.keys(dictionaries.fr.session.csp.traffic_help).sort());
  assert.deepEqual(Object.keys(csp.lists).sort(), Object.keys(dictionaries.fr.session.csp.lists).sort());
  locale.set(language);
  const translate = get(t);
  for (const key of Object.keys(csp.drift_help)) {
    const path = `session.csp.drift_help.${key}`;
    assert.notEqual(translate(path), path, `${language}: ${path}`);
  }
  for (const key of Object.keys(csp.overtake_help)) {
    const path = `session.csp.overtake_help.${key}`;
    assert.notEqual(translate(path), path, `${language}: ${path}`);
  }
  for (const key of Object.keys(csp.revenant_help)) {
    const path = `session.csp.revenant_help.${key}`;
    assert.notEqual(translate(path), path, `${language}: ${path}`);
  }
  for (const key of Object.keys(csp.walking_help)) {
    const path = `session.csp.walking_help.${key}`;
    assert.notEqual(translate(path), path, `${language}: ${path}`);
  }
  for (const key of Object.keys(csp.traffic_help)) {
    const path = `session.csp.traffic_help.${key}`;
    assert.notEqual(translate(path), path, `${language}: ${path}`);
  }
  assert.match(translate('session.csp.traffic_help.install_result', { values: { installed: 8, preserved: 3 } }), /8.*3/);
  for (const key of ['traffic_car_manage', 'traffic_car_choose', 'traffic_car_folder_info', 'traffic_car_open_folder', 'traffic_car_refresh', 'traffic_car_empty', 'traffic_car_remove', 'traffic_car_remove_label', 'traffic_car_remove_confirm']) {
    assert.ok(csp[key], `${language}: ${key}`);
  }
  assert.ok(csp.traffic_lod.label && csp.traffic_lod.hint, `${language}: Traffic LOD setting`);
  assert.match(translate('session.csp.traffic_car_remove_confirm', { values: { car: 'Example', files: 'example.json' } }), /Example[\s\S]*example\.json/);
  assert.match(translate('session.csp.lists.remove_car_confirm', { values: { car: 'Example' } }), /Example/);
  assert.match(translate('session.csp.lists.delete_confirm', { values: { name: 'Example' } }), /Example/);
  assert.match(translate('session.csp.lists.cars_title', { values: { count: 12 } }), /12/);
  assert.match(translate('session.csp.lists.add_existing_label', { values: { car: 'Example' } }), /Example/);
  assert.match(translate('session.csp.lists.purge_label', { values: { car: 'Example' } }), /Example/);
  assert.match(translate('session.csp.traffic_car_replace', { values: { files: 'example.json' } }), /example\.json/);
  assert.ok(csp.traffic_car_protected, `${language}: traffic_car_protected`);
  assert.match(translate('session.csp.traffic_car_protected', { values: { files: 'example.kn5' } }), /example\.kn5/);
  assert.match(translate('session.csp.traffic_car_default', { values: { file: 'car.ini', section: 'BASIC', key: 'TOTALMASS', fallback: 1500 } }), /car\.ini.*BASIC.*TOTALMASS.*1500/);
  assert.match(translate('session.csp.overtake_slots_exceeded', { values: { count: 8, max: 3 } }), /8.*3/);
  assert.match(translate('session.csp.overtake_unknown_limit', { values: { max: 99 } }), /99/);
  assert.notEqual(translate('session.csp.overtake_slots_unknown'), 'session.csp.overtake_slots_unknown');
  assert.match(translate('session.csp.revenant_opponent_limit', { values: { max: 1 } }), /1/);
  for (const key of ['mode_missing', 'warning_title', 'continue', 'no_opponents', 'overtake_flood', 'traffic_track_missing', 'revenant_slots_insufficient', 'revenant_slots_unknown', 'revenant_grid_exceeded', 'driver_car_recommendation', 'driver_help_open', 'driver_help_title', 'driver_track_required', 'driver_track_link', 'driver_parking_link', 'driver_car_link']) {
    const path = `session.csp.${key}`;
    assert.notEqual(translate(path), path, `${language}: ${path}`);
  }
  assert.notEqual(translate('setup.csp.continue'), translate('session.csp.continue'));
  assert.notEqual(cspModeText(rally, 'constraints', translate), rally);
  assert.equal(cspModeText('an unknown filter @Example', 'constraints', translate), 'an unknown filter @Example');
  assert.equal(cspModeText('constructor', 'constraints', translate), 'constructor');
  assert.equal(cspModeCarRule({ id: 'driver-interview', allowed_cars: 'buick gsx' }, translate), translate('session.csp.driver_car_recommendation'));
  assert.equal(cspModeCarRule({ id: 'other', allowed_cars: 'buick gsx' }, translate), `${translate('session.csp.car_rule')}: buick gsx`);
  assert.equal(cspModeCarRule({ id: 'driver-interview', allowed_cars: 'other car' }, translate), `${translate('session.csp.car_rule')}: other car`);
}
locale.set('fr');
assert.match(cspModeText(rally, 'constraints', get(t)), /rallye.*course de côte/i);
assert.equal(cspModeText('A variant of a rally mode.', 'descriptions', get(t)), 'Une variante du mode rallye.');
assert.equal(cspModeText('Penalise resets', 'labels', get(t)), 'Pénaliser les remises en piste');
