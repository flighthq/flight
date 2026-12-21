//! flight-compiler: rust-only
//! Verifies the native form-factor getters.

use flight_useragent::*;

mod device_form_factor_car {
    use super::*;

    #[test]
    fn returns_the_exact_label() {
        assert_eq!(device_form_factor_car(), DEVICE_FORM_FACTOR_CAR);
        assert_eq!(device_form_factor_car(), "Car");
    }
}

mod device_form_factor_desktop {
    use super::*;

    #[test]
    fn returns_the_exact_label() {
        assert_eq!(device_form_factor_desktop(), DEVICE_FORM_FACTOR_DESKTOP);
        assert_eq!(device_form_factor_desktop(), "Desktop");
    }
}

mod device_form_factor_phone {
    use super::*;

    #[test]
    fn returns_the_exact_label() {
        assert_eq!(device_form_factor_phone(), DEVICE_FORM_FACTOR_PHONE);
        assert_eq!(device_form_factor_phone(), "Phone");
    }
}

mod device_form_factor_tablet {
    use super::*;

    #[test]
    fn returns_the_exact_label() {
        assert_eq!(device_form_factor_tablet(), DEVICE_FORM_FACTOR_TABLET);
        assert_eq!(device_form_factor_tablet(), "Tablet");
    }
}

mod device_form_factor_tv {
    use super::*;

    #[test]
    fn returns_the_exact_label() {
        assert_eq!(device_form_factor_tv(), DEVICE_FORM_FACTOR_TV);
        assert_eq!(device_form_factor_tv(), "TV");
    }
}

mod device_form_factor_unknown {
    use super::*;

    #[test]
    fn returns_the_exact_label() {
        assert_eq!(device_form_factor_unknown(), DEVICE_FORM_FACTOR_UNKNOWN);
        assert_eq!(device_form_factor_unknown(), "Unknown");
    }
}

mod device_form_factor_watch {
    use super::*;

    #[test]
    fn returns_the_exact_label() {
        assert_eq!(device_form_factor_watch(), DEVICE_FORM_FACTOR_WATCH);
        assert_eq!(device_form_factor_watch(), "Watch");
    }
}
