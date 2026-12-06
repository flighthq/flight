use super::*;

#[test]
fn c_narrows_a_concrete_material_back_to_its_own_handle() {
    let standard = unsafe { flight_create_standard_material() };
    let narrowed = unsafe {
        flight_get_material_of_kind__standard_material(standard, c"StandardMaterial".as_ptr())
    };
    assert_eq!(narrowed, standard as *const _);
    let mismatched = unsafe {
        flight_get_material_of_kind__standard_material(standard, c"ShadedMaterial".as_ptr())
    };
    assert!(mismatched.is_null());
    let absent = unsafe {
        flight_get_material_of_kind__standard_material(
            std::ptr::null(),
            c"StandardMaterial".as_ptr(),
        )
    };
    assert!(absent.is_null());
    let no_kind =
        unsafe { flight_get_material_of_kind__standard_material(standard, std::ptr::null()) };
    assert!(no_kind.is_null());
    unsafe { flight_free_standard_material(standard) };
}

#[test]
fn c_narrows_a_base_material_by_its_open_kind_name() {
    let material = unsafe { flight_create_material(c"acme.Toon".as_ptr()) };
    let narrowed =
        unsafe { flight_get_material_of_kind__material_fields(material, c"acme.Toon".as_ptr()) };
    assert_eq!(narrowed, material as *const _);
    let mismatched = unsafe {
        flight_get_material_of_kind__material_fields(material, c"StandardMaterial".as_ptr())
    };
    assert!(mismatched.is_null());
    unsafe { flight_free_material_fields(material) };
}
