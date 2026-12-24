import type {
  HostDirectoryOpenDialogCapability,
  HostFileOpenDialogCapability,
  HostFileSaveDialogCapability,
  HostImageOpenDialogCapability,
  HostMessageDialogCapability,
  HostPhotoCaptureDialogCapability,
  HostPromptDialogCapability,
  HostVideoCaptureDialogCapability,
} from '@flighthq/dialog/contract';
import type { HostDialogCapabilities } from '@flighthq/host/contract';

import {
  webHostDirectoryOpenDialog,
  webHostFileOpenDialog,
  webHostFileSaveDialog,
  webHostImageOpenDialog,
  webHostMessageDialog,
  webHostPhotoCaptureDialog,
  webHostPromptDialog,
  webHostVideoCaptureDialog,
} from './webDialog.ts';

export const webHostDialog: {
  directoryOpen: HostDirectoryOpenDialogCapability;
  fileOpen: HostFileOpenDialogCapability;
  fileSave: HostFileSaveDialogCapability;
  imageOpen: HostImageOpenDialogCapability;
  message: HostMessageDialogCapability;
  photoCapture: HostPhotoCaptureDialogCapability;
  prompt: HostPromptDialogCapability;
  videoCapture: HostVideoCaptureDialogCapability;
} = {
  directoryOpen: webHostDirectoryOpenDialog,
  fileOpen: webHostFileOpenDialog,
  fileSave: webHostFileSaveDialog,
  imageOpen: webHostImageOpenDialog,
  message: webHostMessageDialog,
  photoCapture: webHostPhotoCaptureDialog,
  prompt: webHostPromptDialog,
  videoCapture: webHostVideoCaptureDialog,
} satisfies HostDialogCapabilities;
