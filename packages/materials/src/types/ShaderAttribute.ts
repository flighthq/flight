// One named float stream a custom shader reads per element of a batch: one record per quad on a
// QuadBatch, one per vertex on a TriangleBatch. `components` (1 to 4) floats make one record, so
// element i reads `values[i * components .. (i + 1) * components)`. The stream belongs to the geometry,
// not the material, so one material can shade many batches that each carry their own values. Only a
// renderer for CustomShaderMaterial reads streams; the stock renderers never look at them.
export interface ShaderAttribute {
  components: number;
  values: Float32Array;
}
