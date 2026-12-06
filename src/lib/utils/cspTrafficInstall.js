import { invoke } from '@tauri-apps/api/core';

/**
 * @param {string} acPath
 * @param {import('@tauri-apps/api/core').Channel} onEvent
 * @returns {Promise<{installed: number, preserved: number}>}
 */
export async function installCspTraffic(acPath, onEvent) {
  await invoke('csp_prepare_traffic_tool', { acPath });
  return invoke('csp_install_traffic_data', { acPath, onEvent });
}
