import { rm } from 'node:fs/promises';
import { setTimeout as delay } from 'node:timers/promises';

const retryable = new Set(['EBUSY', 'EMFILE', 'ENFILE', 'ENOTEMPTY', 'EPERM']);
const maximumRetries = 5;
const retryDelayMs = 100;

export async function removeSmokeDirectory(directory, remove = rm) {
  for (let attempt = 0; ; attempt += 1) {
    try {
      await remove(directory, { recursive: true, force: true });
      return;
    } catch (error) {
      if (!retryable.has(error?.code) || attempt >= maximumRetries) throw error;
      await delay((attempt + 1) * retryDelayMs);
    }
  }
}
