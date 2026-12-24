import type {
  HostPreferencesCapabilities,
  HostPreferencesCapability,
  HostPreferencesChangeCapability,
  HostPreferencesPersistenceQueryCapability,
  HostPreferencesPersistenceRequestCapability,
} from '@flighthq/preferences/contract';

import { webHostStorage, webHostStorageChange } from './webStorage.ts';
import { webHostStoragePersistenceQuery, webHostStoragePersistenceRequest } from './webStoragePersistence.ts';

export const webHostPreferences: {
  change: HostPreferencesChangeCapability;
  local: HostPreferencesCapability;
  persistenceQuery: HostPreferencesPersistenceQueryCapability;
  persistenceRequest: HostPreferencesPersistenceRequestCapability;
} = {
  change: webHostStorageChange,
  local: webHostStorage,
  persistenceQuery: webHostStoragePersistenceQuery,
  persistenceRequest: webHostStoragePersistenceRequest,
} satisfies HostPreferencesCapabilities;
