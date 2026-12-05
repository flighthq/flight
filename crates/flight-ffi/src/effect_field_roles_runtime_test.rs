use super::*;

fn vignette(color: u32) -> flight_sdk::Ref<flight_sdk::VignetteEffect> {
    let effect = flight_sdk::create_vignette_effect();
    effect.write().unwrap().color = Some(color);
    return effect;
}

// Lerps vignette color halfway from black to opaque red under the given roles run.
fn lerped_color(roles_ptr: *const flight_sdk::EffectKindFieldRoles, roles_len: usize) -> u32 {
    let a: flight_sdk::EffectRef = vignette(0x0000_00ff);
    let b: flight_sdk::EffectRef = vignette(0xff00_00ff);
    let out = vignette(0);
    let out_ref: flight_sdk::EffectRef = out.clone();
    assert!(unsafe { flight_lerp_effect(&a, &b, 0.5, &out_ref, roles_ptr, roles_len) });
    return out.read().unwrap().color.unwrap();
}

#[test]
fn lerp_effect_takes_the_sdk_role_table_or_a_run_of_its_rows() {
    let mut len = 0;
    let table = unsafe { flight_get_effect_field_roles(&mut len) };
    assert_eq!(len, flight_sdk::EFFECT_FIELD_ROLES.len());
    let rows = unsafe { std::slice::from_raw_parts(table, len) };
    let kinds = |rows: &[flight_sdk::EffectKindFieldRoles]| -> Vec<&str> {
        rows.iter().map(|row| row.kind).collect()
    };
    assert_eq!(kinds(rows), kinds(flight_sdk::EFFECT_FIELD_ROLES));
    assert!(!unsafe { flight_get_effect_field_roles(std::ptr::null_mut()) }.is_null());

    let packed = lerped_color(std::ptr::null(), 0);
    assert_eq!(
        lerped_color(table, len),
        packed,
        "NULL roles apply the SDK table"
    );
    assert!(
        (1..0xff).contains(&(packed >> 24)),
        "the packed red channel lands between its endpoints"
    );
    assert_eq!(packed & 0xff, 0xff);

    let vignette_row = flight_sdk::EFFECT_FIELD_ROLES
        .iter()
        .position(|row| row.kind == "VignetteEffect")
        .unwrap();
    assert_eq!(lerped_color(unsafe { table.add(vignette_row) }, 1), packed);
    assert_ne!(
        lerped_color(table, 0),
        packed,
        "an empty run lerps the color as a number"
    );
}
