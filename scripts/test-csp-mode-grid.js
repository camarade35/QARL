import assert from 'node:assert/strict';
import { generateGrid } from '../src/lib/utils/sessionGenerator.js';
import { isDriverInterviewTrack, overtakeSlotStatus, revenantTrackStatus, trafficSettingSlider, isSliderValueValid } from '../src/lib/utils/cspModeRules.js';

const car = { id: 'car', name: 'Car', brand: 'Brand', skins: [{ name: 'skin' }] };
const settings = { opponentsCount: 2, gridType: 'SAME_CAR' };
const modes = [
  { id: 'overtake', base_mode: 'TRACK_DAY' },
  { id: 'revenant', base_mode: 'TRACK_DAY' },
  { id: 'traffic', base_mode: 'PRACTICE' }
];

assert.equal(generateGrid(car, [car], { ...settings, type: 'CSP:overtake' }, modes).length, 2);
assert.equal(generateGrid(car, [car], { ...settings, type: 'CSP:revenant' }, modes).length, 1);
assert.equal(generateGrid(car, [car], { ...settings, opponentsCount: 0, type: 'CSP:revenant' }, modes).length, 0);
const customGrid = [{ carId: 'car', skinId: 'skin', driverName: 'Driver', quantity: 2 }];
assert.equal(generateGrid(car, [car], { ...settings, type: 'CSP:revenant', gridType: 'CUSTOM_GRID', customGrid }, modes).length, 2);
assert.equal(generateGrid(car, [car], { ...settings, type: 'CSP:traffic' }, modes).length, 0);
assert.equal(generateGrid(car, [car], { ...settings, type: 'RACE_QUICK' }, modes).length, 2);
assert.equal(generateGrid(car, [car], { ...settings, type: 'PRACTICE' }, modes).length, 0);

assert.equal(isDriverInterviewTrack('driver'), true);
assert.equal(isDriverInterviewTrack('acm_parking_interview'), true);
assert.equal(isDriverInterviewTrack('drift'), false);
assert.equal(isDriverInterviewTrack('driver_extra'), false);
assert.equal(isDriverInterviewTrack(undefined), false);
assert.deepEqual(overtakeSlotStatus(3, 2), { state: 'ok', max: 2 });
assert.deepEqual(overtakeSlotStatus(3, 3), { state: 'exceeded', max: 2 });
assert.deepEqual(overtakeSlotStatus(1, 1), { state: 'exceeded', max: 0 });
assert.deepEqual(overtakeSlotStatus(0, 3), { state: 'unknown', max: null });
assert.deepEqual(overtakeSlotStatus(undefined, 3), { state: 'unknown', max: null });
assert.equal(revenantTrackStatus('revenant', 'pits>1', 1), 'insufficient');
assert.equal(revenantTrackStatus('revenant', 'pits>1', 2), 'ok');
assert.equal(revenantTrackStatus('revenant', 'pits>1', 0), 'unknown');
assert.equal(revenantTrackStatus('revenant', 'pits>1', undefined), 'unknown');
assert.equal(revenantTrackStatus('revenant', 'other', 2), 'not_applicable');
assert.equal(revenantTrackStatus('other', 'pits>1', 2), 'not_applicable');

const density = trafficSettingSlider('traffic', 'SETTINGS', 'TRAFFIC_DENSITY');
const speed = trafficSettingSlider('traffic', 'SETTINGS', 'SPEED_MULT');
assert.deepEqual(density, { min: 100, max: 2500, step: 100 });
assert.deepEqual(speed, { min: 0.2, max: 2, step: 0.1 });
for (const value of ['100', '1000', '2500']) assert.equal(isSliderValueValid(value, density), true);
for (const value of ['0', '101', '2600', '', 'NaN']) assert.equal(isSliderValueValid(value, density), false);
for (const value of ['0.2', '0.3', '1', '2']) assert.equal(isSliderValueValid(value, speed), true);
for (const value of ['0.1', '0.25', '2.1', 'NaN']) assert.equal(isSliderValueValid(value, speed), false);
assert.equal(trafficSettingSlider('other', 'SETTINGS', 'TRAFFIC_DENSITY'), null);
assert.equal(trafficSettingSlider('traffic', 'OTHER', 'SPEED_MULT'), null);
assert.equal(trafficSettingSlider('traffic', 'SETTINGS', 'CARNAGE_MODE'), null);
