export enum AppearanceFlags {
  None = 0,
  Visible = 1 << 0,
  Alpha = 1 << 1,
  BlendMode = 1 << 2,
  Clip = 1 << 3,

  Any = 1 << 31,
}
