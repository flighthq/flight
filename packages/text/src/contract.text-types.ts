// Acyclic build entry selected by contract-only projects through the `.text-types` module suffix. The
// published @flighthq/text/contract entry remains contract.ts, which adds the runtime barrel.
export type {
  NativeText,
  NativeTextData,
  NativeTextRuntime,
  NativeTextStyle,
  RichText,
  RichTextData,
  RichTextRuntime,
  TextFieldChangeEvent,
  TextFieldLinkEvent,
  TextFieldScrollEvent,
  TextFieldSignals,
  TextInputHistoryEntry,
  TextInputOptions,
  TextInputState,
  TextLabel,
  TextLabelContentExplanation,
  TextLabelData,
  TextLabelRuntime,
  TextRasterScaleMode,
} from './types.ts';
