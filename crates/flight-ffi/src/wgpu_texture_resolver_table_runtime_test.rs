use super::*;

// The standard texture resolver kind table lends each resolver as the `*const WgpuTextureResolver`
// the generated registration reads by value, so a C program can rebuild a state's table from it.
#[test]
fn lent_standard_resolvers_register_through_the_generated_registration_by_value() {
    let mut state = crate::stand_in_wgpu_host::create_stand_in_render_state()
        .expect("the noop wgpu backend supplies a render state");
    let table = &*flight_sdk::render_wgpu::STANDARD_WGPU_TEXTURE_RESOLVERS;
    unsafe {
        for index in 0..flight_get_standard_wgpu_texture_resolvers_len() {
            let kind = flight_get_standard_wgpu_texture_resolvers_key_at(index);
            flight_register_wgpu_texture_resolver(&mut state, kind, std::ptr::null());
            assert!(
                !flight_sdk::render_wgpu::contract::get_wgpu_render_state_runtime(&state)
                    .registries
                    .texture_resolvers
                    .entries
                    .contains_key(std::ffi::CStr::from_ptr(kind).to_str().unwrap())
            );
            let resolver = flight_get_standard_wgpu_texture_resolvers_value_at(index);
            flight_register_wgpu_texture_resolver(&mut state, kind, resolver.cast());
            let kind_text = std::ffi::CStr::from_ptr(kind).to_str().unwrap().to_string();
            let registered =
                flight_sdk::render_wgpu::contract::get_wgpu_render_state_runtime(&state)
                    .registries
                    .texture_resolvers
                    .entries[&kind_text];
            assert!(std::ptr::fn_addr_eq(registered, table.entries[&kind_text]));
            flight_free_string(kind);
        }
    }
}
