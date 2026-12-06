import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { SourceTextModule, SyntheticModule } from 'node:vm';
import * as rules from '../src/lib/utils/cspModeRules.js';

const dialogs = [];
let trafficStatus = { state: 'active', data_present: true };
let trafficTrackConfig = true;
let trafficRequests = [];
let confirmResult = true;
let prepareError = null;
let downloadError = null;
const installResult = { installed: 9, preserved: 0 };
let events = [];
const dependencies = {
  'svelte/store': { get: value => value },
  'svelte-i18n': { t: key => key },
  '@tauri-apps/api/core': { invoke: async (command, args) => {
    trafficRequests.push([command, args]);
    events.push(command);
    if (command === 'csp_traffic_tool_status') return trafficStatus;
    if (command === 'csp_traffic_track_has_config') return trafficTrackConfig;
    if (command === 'csp_prepare_traffic_tool') {
      if (prepareError) throw prepareError;
      return undefined;
    }
    if (command === 'traffic_lists_apply') return undefined;
    if (command === 'csp_install_traffic_data') {
      if (downloadError) throw downloadError;
      return installResult;
    }
    throw new Error(`Unexpected invoke: ${command}`);
  } },
  '$lib/stores/dialog.svelte': {
    alert: async message => { dialogs.push(['alert', message]); },
    confirm: async message => { events.push('confirm'); dialogs.push(['confirm', message]); return confirmResult; }
  },
  '$lib/utils/cspModeText.js': {
    cspModeCarRule: () => 'car rule',
    cspModeText: value => value
  },
  '$lib/utils/cspModeRules.js': rules
};
const source = readFileSync(new URL('../src/lib/utils/cspModeLaunch.js', import.meta.url), 'utf8');
const module = new SourceTextModule(source);
await module.link(specifier => {
  const exports = dependencies[specifier];
  if (!exports) throw new Error(`Unexpected dependency: ${specifier}`);
  return new SyntheticModule(Object.keys(exports), function () {
    for (const [name, value] of Object.entries(exports)) this.setExport(name, value);
  });
});
await module.evaluate();
const { confirmCspModeLaunch } = module.namespace;
const revenant = { id: 'revenant', base_mode: 'TRACK_DAY', ai_limit: 1, allowed_tracks: 'pits>1', allowed_cars: '' };
const launch = (mode, pitboxes, aiCount = 1) =>
  confirmCspModeLaunch(`CSP:${mode.id}`, [mode], '', aiCount, 'track', pitboxes);

assert.equal(await launch(revenant, 2), true);
assert.deepEqual(dialogs.splice(0), []);
assert.equal(await launch(revenant, 10, 2), false);
assert.deepEqual(dialogs.splice(0), [['alert', 'session.csp.revenant_grid_exceeded']]);
assert.equal(await launch(revenant, 1), false);
assert.deepEqual(dialogs.splice(0), [['alert', 'session.csp.revenant_slots_insufficient']]);
assert.equal(await launch(revenant, 0), true);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.revenant_slots_unknown']]);
assert.equal(await launch(revenant, undefined), true);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.revenant_slots_unknown']]);
assert.equal(await launch(revenant, 2, 0), true);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.no_opponents']]);
assert.equal(await launch({ ...revenant, id: 'another-mode' }, 2), true);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.track_rule: pits>1']]);

const traffic = { id: 'traffic', base_mode: 'PRACTICE', ai_limit: null, allowed_tracks: '#traffic-planner-ready', allowed_cars: '' };
const launchTraffic = () => confirmCspModeLaunch('CSP:traffic', [traffic], 'ac', 0, 'circuit', 10, 'layout');
assert.equal(await launchTraffic(), true);
assert.deepEqual(dialogs.splice(0), []);
assert.deepEqual(trafficRequests.splice(0), [
  ['csp_traffic_tool_status', { acPath: 'ac' }],
  ['csp_traffic_track_has_config', { acPath: 'ac', trackId: 'circuit', layoutId: 'layout' }],
  ['csp_prepare_traffic_tool', { acPath: 'ac' }],
  ['traffic_lists_apply', { acPath: 'ac' }]
]);
trafficTrackConfig = false;
assert.equal(await launchTraffic(), true);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.traffic_track_missing']]);
trafficTrackConfig = true;
trafficStatus = { state: 'disabled', data_present: false };
events = [];
assert.equal(await launchTraffic(), true);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.traffic_data']]);
assert.deepEqual(events, ['csp_traffic_tool_status', 'csp_traffic_track_has_config', 'confirm', 'csp_prepare_traffic_tool', 'traffic_lists_apply']);
trafficRequests = [];
confirmResult = false;
assert.equal(await launchTraffic(), false);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.traffic_data']]);
assert.equal(trafficRequests.some(([command]) => command === 'csp_prepare_traffic_tool'), false);
confirmResult = true;
prepareError = new Error('copy failed');
await assert.rejects(launchTraffic(), /copy failed/);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.traffic_data']]);
prepareError = null;
trafficStatus = { state: 'missing', data_present: false };
assert.equal(await launchTraffic(), true);
assert.deepEqual(dialogs.splice(0), [['confirm', 'session.csp.traffic_missing']]);

const installer = new SourceTextModule(readFileSync(new URL('../src/lib/utils/cspTrafficInstall.js', import.meta.url), 'utf8'));
await installer.link(specifier => {
  const exports = dependencies[specifier];
  if (!exports) throw new Error(`Unexpected dependency: ${specifier}`);
  return new SyntheticModule(Object.keys(exports), function () {
    for (const [name, value] of Object.entries(exports)) this.setExport(name, value);
  });
});
await installer.evaluate();
const { installCspTraffic } = installer.namespace;
const onEvent = {};
trafficRequests = [];
assert.equal(await installCspTraffic('ac', onEvent), installResult);
assert.deepEqual(trafficRequests, [
  ['csp_prepare_traffic_tool', { acPath: 'ac' }],
  ['csp_install_traffic_data', { acPath: 'ac', onEvent }]
]);
trafficRequests = [];
prepareError = new Error('copy failed');
await assert.rejects(installCspTraffic('ac', onEvent), /copy failed/);
assert.deepEqual(trafficRequests, [['csp_prepare_traffic_tool', { acPath: 'ac' }]]);
prepareError = null;
downloadError = new Error('download failed');
await assert.rejects(installCspTraffic('ac', onEvent), /download failed/);
