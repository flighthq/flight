#[path = "native_platform_host_test.rs"]
mod flight_host_platform_native_native_platform_host_test;

#[test]
fn theme_observer_only_reports_changes_while_subscribed() {
    use flight_host_platform_native::desktop::{
        DesktopTheme::{Dark, Light},
        ThemeObserver,
    };
    use std::{cell::RefCell, rc::Rc};
    let mut observer = ThemeObserver::default();
    let reports = Rc::new(RefCell::new(Vec::new()));
    let output = reports.clone();
    assert!(!observer.listen(None, Some(Box::new(|_| panic!()))));
    assert!(observer.listen(
        Some(Light),
        Some(Box::new(move |theme| output.borrow_mut().push(theme)))
    ));
    for value in [Light, Dark, Dark, Light] {
        observer.update(value);
    }
    assert!(observer.listen(Some(Light), None));
    observer.update(Dark);
    assert_eq!(*reports.borrow(), [Dark, Light]);
}
