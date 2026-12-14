use flight_audio_effects::AudioEffect;
use flight_media_openal::contract::*;

mod test_support;

use test_support::*;

#[path = "openal_api_test.rs"]
mod flight_media_openal_openal_api_test;
#[path = "openal_audio_host_test.rs"]
mod flight_media_openal_openal_audio_host_test;
#[path = "openal_environment_reverb_effect_test.rs"]
mod flight_media_openal_openal_environment_reverb_effect_test;
