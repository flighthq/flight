# flight-host-native-loop

Enable `sdl` or `winit` and create a `NativeEventLoop` for that backend. Each
window created on it shares the native queue. The application drives the loop
on its creating thread and presents frames separately.

Pump the loop to dispatch once to every open window, or pump one window to
leave its siblings' events queued. An accepted close stops that window's
dispatch. Destroy each child explicitly, including closed ones, before
destroying the loop. An empty loop can accept more windows. An explicit loop
exit is sticky and leaves all window resources intact for teardown.

The loop stores weak registrations. Each window retains its parent so dropping
the Rust loop value first cannot invalidate a live backend. Explicit destruction
refuses active dispatch, outstanding host borrows and open SDL presentation frames.
