import { check, Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';

export interface UpdateInfo {
  /** The new version, e.g. "0.1.6". */
  version: string;
  /** Release notes, if the manifest carries any. */
  notes?: string;
  /** The plugin's update handle used to download and install. */
  update: Update;
}

/**
 * Ask the update feed (latest.json on the GitHub releases) whether a newer
 * version exists. Errors mean "no update could be checked" — network problems
 * or a release without a manifest.
 */
export async function checkForUpdate(): Promise<UpdateInfo | null> {
  const update = await check();
  if (!update) return null;
  return { version: update.version, notes: update.body ?? undefined, update };
}

/**
 * Download, verify, install and restart the app. Resolves when the
 * replacement is in place; the relaunch replaces this process.
 */
export async function installUpdate(update: Update): Promise<void> {
  await update.downloadAndInstall();
  await relaunch();
}
