import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { createNode } from '@flighthq/node/contract';
import type { NodeRef } from '@flighthq/node/contract';

import * as selection from './index.ts';

describe('Selection compatibility surface', () => {
  it('preserves the exact public value export set', () => {
    expect(Object.keys(selection).sort()).toEqual([
      'addLassoSelectionPoint',
      'addNodeToSelection',
      'applyPointerSelectionPolicy',
      'applyPointerUpSelectionPolicy',
      'beginLassoSelection',
      'beginMarqueeSelection',
      'clearSelection',
      'createLassoSelection',
      'createMarqueeSelection',
      'createSelectionState',
      'endLassoSelection',
      'endMarqueeSelection',
      'findNodesInLassoSelection',
      'findNodesInMarqueeSelection',
      'getActiveNode',
      'getLassoSelectionPath',
      'getMarqueeRectangle',
      'getSelectedNodes',
      'getSelectionCount',
      'getSelectionSignals',
      'hasSelection',
      'isNodeSelected',
      'removeNodeFromSelection',
      'selectAllNodes',
      'selectNode',
      'toggleNodeSelection',
      'updateMarqueeSelection',
    ]);
  });

  it('keeps private gesture and selection state outside the raw entity records', () => {
    const lasso = selection.createLassoSelection();
    const marquee = selection.createMarqueeSelection();
    const state = selection.createSelectionState();

    for (const raw of [lasso, marquee, state]) {
      const record = raw as Record<PropertyKey, unknown>;
      expect(record[EntityRuntimeKey]).toBeUndefined();
      expect(Object.keys(raw)).toEqual([]);
      expect(Object.getOwnPropertyDescriptor(raw, EntityRuntimeKey)).toMatchObject({
        enumerable: true,
        value: undefined,
      });
      expect(record.state).toBeUndefined();
    }
  });
});
