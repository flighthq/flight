# Audio engine mapping

How the shared audio tier lands on each engine. The shared tier is the floor every engine meets; where an
engine cannot meet part of it, the gap is reported through `explain_audio_mixer_effect` or
`explain_audio_mixer_spatial` and left out, never approximated silently. Each row names the shared
concept first, then the engine's own.

## Shared tier

Effect descriptors (filter, delay, reverb, compressor, and custom kinds) live in `flight-audio-effects`
(`@flighthq/audio-effects`); `flight-media` applies them through the slots below.

| Shared concept                         | Host capability slot                                                |
| -------------------------------------- | ------------------------------------------------------------------- |
| Voice (clip channel or stream)         | `HostAudioDeviceCapability` sources, `HostAudioStreamCapability`    |
| Bus, gain, pan, fade                   | `create_bus_node`, `set_bus_node_gain`, `set_bus_node_pan`, `fade_bus_node_gain` |
| Bus feeds bus, ending at the master    | `set_bus_node_parent`                                               |
| Ordered effect chain on a bus          | `set_bus_node_effects`, `is_effect_kind_supported`                  |
| Ordered effect chain on a voice        | `set_source_effects`, `is_source_effect_kind_supported` (before the voice's gain and pan) |
| Send: a copy at a gain to another bus  | `set_bus_node_send` (after the bus's gain and pan)                  |
| Live channel or stream send            | `set_source_send` after effects, gain, pan and spatial placement |
| Listener                               | `set_graph_listener`                                                |
| Positioned emitter on a voice          | `set_source_emitter`                                                |
| Per-frame step                         | `update_mixer_graph`, run last by `update_audio_mixer`              |
| Suspend and resume                     | `suspend_device`, `resume_device`                                   |

Space is right-handed: the default listener faces -z with +y up, so +x is to its right. Emitter levels
follow three distance laws (inverse, linear, exponential) and a cone, with `max_distance` bounding only
the linear law. Panning of a positioned stereo voice is the equal-power law of a stereo input.

## Browser engine (`media-web`)

| Shared                  | Web Audio                                                                                   |
| ----------------------- | ------------------------------------------------------------------------------------------- |
| Bus                     | `GainNode` input, effect nodes, `GainNode` fader, `StereoPannerNode`                         |
| Bus feeds bus           | the bus output connects to the parent bus input instead of the graph's master `GainNode`    |
| Filter                  | `BiquadFilterNode`; low- and high-pass `Q` is converted from linear to dB                    |
| Delay                   | one or two `DelayNode`s with optional `IIRFilterNode` damping in the feedback loop                   |
| Reverb                  | `ConvolverNode` over a generated impulse (pre-delay, 60 dB decay over `decay_time`, damping) |
| Compressor              | `DynamicsCompressorNode`, parameters held to the browser's ranges                            |
| Voice effect chain      | the same effect nodes between the voice's buffer source (or stream worklet) and its `StereoPannerNode` |
| Send                    | a `GainNode` tap from the voice or bus output into the target bus input                               |
| Listener                | the context's `AudioListener`; graphs on one device share it                                 |
| Emitter                 | an equal-power `PannerNode` after the voice's gain; every distance law and the cone map 1:1 |
| Per-frame step          | none needed                                                                                 |

## Built-in engine (`flight-media-mixer`)

The software mixer supports bus and live source sends alongside the main route. Each source and target
pair has one gain. Setting it to zero removes the send. A newly created source starts without sends.
The built-in processor registry includes filters, stereo delay, a damped four-line reverb and a stereo-linked
compressor. Positive left and right delay times override the common time in seconds. Damping smooths
the feedback signal so the first repeat retains the original tone.

## Opt-in positional engine (`flight-media-openal`, OpenAL Soft)

OpenAL Soft is loaded at run time, so building Flight never needs it; the engine reports itself
unavailable through `explain_openal_api` and `explain_openal_audio_device`.

| Shared            | OpenAL Soft                                                                                                   |
| ----------------- | ------------------------------------------------------------------------------------------------------------- |
| Voice             | a source over a 32-bit float buffer; a stream is a source fed by queued buffers, refilled by the pump         |
| Bus and bus tree  | no submix: each voice is mixed at the sum, over every path from its bus to the master, of the gains it passes, set through its direct filter; OpenAL holds a voice's final level at unity |
| Bus pan           | added to the pans of the voices routed up through the bus; an emitter replaces a voice's pan                  |
| Effect chain      | one effect per bus, in an auxiliary effect slot fed by each voice's send; a path meets at most one effect bus, and the graph's effect buses fit the device's auxiliary sends, or the change is refused |
| Filter            | reported unsupported: EFX filters set gains at a fixed reference frequency, with no cutoff                    |
| Delay             | reported unsupported: the echo effect cannot hold a general delay                                             |
| Reverb            | EAX reverb: decay time, pre-delay as the reflections delay up to 0.3 s, damping as the high-frequency decay ratio, mix as the send and direct shares |
| Environment       | the engine's own `OpenAlEnvironmentReverbEffect`: the full EAX room, adding its tail to the whole dry signal |
| Compressor        | reported unsupported: the compressor effect is on or off only                                                 |
| Voice effect chain | absent: a source has one direct filter and its effects on auxiliary sends                                    |
| Send              | the target bus's path added to the voice's direct level, and its effect fed through the voice's send          |
| Listener          | listener position and orientation (forward then up); graphs on one device share it                           |
| Emitter           | source position, direction, cones, reference and maximum distance and rolloff with per-source clamped distance models; the inverse and exponential laws are clamped only at an unreachable distance; a stereo voice is positioned through the spatialize property, which folds it to mono |
| Per-frame step    | `update_mixer_graph` advances bus fades; `pump_openal_audio_host` also refills streams and runs listeners    |
| Suspend and resume| the device pause extension; the clock is the device clock extension's                                         |
| Output selection  | the device the engine opens, listed by `list_openal_output_devices`                                           |

## Commercial engine (FMOD Core)

Written ahead of the SDK so the shared tier is checked against it now.

| Shared            | FMOD Core                                                                                                    |
| ----------------- | ------------------------------------------------------------------------------------------------------------ |
| Engine and device | the system object, which opens its own output; the output driver is chosen before initialisation            |
| Voice             | a channel from playing a sound; a stream is a user-created sound read through its PCM read callback          |
| Bus               | a channel group; gain and pan on the group; fades through the group's fade points                            |
| Bus feeds bus     | a child channel group added to its parent group; the master is the system's master channel group             |
| Effect chain      | DSP units added to a channel group's DSP chain in order, ahead of its fader                                  |
| Filter            | the multiband equaliser unit, whose bands offer every shared filter type                                     |
| Delay             | the echo unit: delay, feedback, and dry and wet levels                                                       |
| Reverb            | the SFX reverb unit: decay time, early delay for pre-delay, high-frequency decay ratio for damping, wet and dry levels |
| Compressor        | the compressor unit: threshold, ratio, attack and release; it has no knee, so a non-zero knee is a reported gap |
| Voice effect chain | DSP units added to the channel's own DSP chain, ahead of its fader                                          |
| Send              | a send unit at the tail of the source group (after its fader) targeting a return unit on the target group, with the send level |
| Listener          | the system's first listener's 3D attributes: position, forward and up; the system is initialised right-handed |
| Emitter           | the channel in 3D mode: position, minimum distance for `reference_distance`, maximum distance, cone orientation and cone settings; with a `rolloff` of 1, the linear law maps to the linear roll-off mode and the inverse law to the inverse mode with its maximum distance set beyond reach (the engine's inverse law stops falling at the maximum, the shared one does not); the exponential law, and any other `rolloff`, map to a custom roll-off curve built from the shared law, since the engine's roll-off scale is per system |
| Per-frame step    | the system update, which `update_mixer_graph` runs once per frame                                          |
| Suspend and resume| the system's mixer suspend and resume                                                                         |
| Loader            | sounds opened from loader bytes in memory                                                                     |
| Native objects    | the system, channel group and channel behind Flight's graph, bus and source handles                          |

Authoring-tool concepts (banks, events, snapshots, authored parameters) belong to that engine's own
package, not to the shared tier.
