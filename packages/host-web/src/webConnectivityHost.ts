import type {
  HostConnectivityChangeCapability,
  HostConnectivityReachabilityCapability,
  HostConnectivityStatusCapability,
} from '@flighthq/connectivity/contract';
import type { HostConnectivityCapabilities } from '@flighthq/host/contract';

import {
  webHostConnectivityChange,
  webHostConnectivityReachability,
  webHostConnectivityStatus,
} from './webConnectivity.ts';

export const webHostConnectivity: {
  change: HostConnectivityChangeCapability;
  reachability: HostConnectivityReachabilityCapability;
  status: HostConnectivityStatusCapability;
} = {
  change: webHostConnectivityChange,
  reachability: webHostConnectivityReachability,
  status: webHostConnectivityStatus,
} satisfies HostConnectivityCapabilities;
