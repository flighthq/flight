//! flight-compiler: rust-only

use flight_mediasession::{
    MediaSessionArtwork, MediaSessionPositionState, append_media_session_artwork,
    create_media_session_metadata, create_media_session_position_state,
};

mod append_media_session_artwork {
    use super::*;

    #[test]
    fn appends_artwork_in_order_and_preserves_optional_fields() {
        let mut metadata = create_media_session_metadata("Track", "Artist", "Album");
        append_media_session_artwork(&mut metadata, "small.png", Some("96x96"), Some("image/png"));
        append_media_session_artwork(&mut metadata, "large.png", None, None);

        assert_eq!(
            metadata.artwork,
            vec![
                MediaSessionArtwork {
                    src: "small.png".to_string(),
                    sizes: Some("96x96".to_string()),
                    type_: Some("image/png".to_string()),
                },
                MediaSessionArtwork {
                    src: "large.png".to_string(),
                    sizes: None,
                    type_: None,
                },
            ]
        );
    }
}

mod create_media_session_metadata {
    use super::*;

    #[test]
    fn creates_owned_metadata_with_an_empty_artwork_list() {
        let title = String::from("Track");
        let metadata = create_media_session_metadata(&title, "Artist", "Album");
        drop(title);

        assert_eq!(metadata.title, "Track");
        assert_eq!(metadata.artist, "Artist");
        assert_eq!(metadata.album, "Album");
        assert!(metadata.artwork.is_empty());
    }
}

mod create_media_session_position_state {
    use super::*;

    #[test]
    fn preserves_the_payload_for_validation_at_submission() {
        assert_eq!(
            create_media_session_position_state(10.0, 1.5, 12.0),
            MediaSessionPositionState {
                duration: 10.0,
                playback_rate: 1.5,
                position: 12.0,
            }
        );
    }
}
