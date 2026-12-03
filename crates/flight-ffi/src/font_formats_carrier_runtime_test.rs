use super::*;

#[test]
fn cff_index_entry_reaches_charstring_execution() {
    unsafe {
        let bytes = [139_u8, 139, 21, 149, 139, 5, 14];
        let charstring = flight_create_cff_index_entry(0, bytes.len());
        assert!(!charstring.is_null());

        let subrs = flight_vec_cff_index_entry_create();
        assert!(!subrs.is_null());
        assert_eq!(flight_vec_cff_index_entry_len(subrs), 0);

        let path = flight_create_path(-1);
        assert!(!path.is_null());
        assert!(flight_run_cff_charstring(
            path,
            bytes.as_ptr(),
            bytes.len(),
            charstring,
            subrs,
            subrs,
        ));

        let mut commands = [0_u8; 3];
        let mut command_len = 0;
        assert!(flight_get_path_commands(
            path,
            commands.as_mut_ptr(),
            commands.len(),
            &mut command_len,
        ));
        assert_eq!(command_len, 3);
        assert_eq!(commands, [1, 2, 7]);

        flight_free_path_ref(path.cast());
        flight_vec_cff_index_entry_free(subrs);
        flight_free_cff_index_entry(charstring);
    }
}

#[test]
fn synthetic_directory_reaches_metrics_and_advance_consumers() {
    unsafe {
        let font = flight_create_synthetic_font(std::ptr::null());
        let font_len = flight_create_synthetic_font_result_len(font);
        let font_bytes = flight_create_synthetic_font_result_get(font, 0);
        let directory = flight_create_synthetic_sfnt_table_directory();
        assert!(!font.is_null());
        assert!(font_len > 0);
        assert!(!font_bytes.is_null());
        assert!(!directory.is_null());

        assert_eq!(
            flight_read_open_type_glyph_count(font_bytes, font_len, directory),
            1
        );
        assert_eq!(
            flight_read_open_type_loca_format(font_bytes, font_len, directory),
            1
        );

        let metrics = flight_read_open_type_metrics(font_bytes, font_len, directory);
        assert!(!metrics.is_null());
        assert_eq!(
            flight_get_glyph_outline_metrics_units_per_em(metrics),
            1000.0
        );

        let advances = flight_read_open_type_advances(font_bytes, font_len, directory, 1);
        assert!(!advances.is_null());
        assert_eq!(flight_read_open_type_advances_result_len(advances), 1);
        assert_eq!(*flight_read_open_type_advances_result_get(advances, 0), 500);

        flight_read_open_type_advances_result_free(advances.cast());
        flight_free_glyph_outline_metrics(metrics);
        flight_free_sfnt_table_directory(directory);
        flight_create_synthetic_font_result_free(font.cast());
    }
}

#[test]
fn glyph_bounds_reach_composite_encoder() {
    unsafe {
        let bounds = flight_create_sfnt_glyph_bounds(1.0, 2.0, 3.0, 4.0);
        assert!(!bounds.is_null());

        let encoded = flight_encode_sfnt_composite_glyph(
            std::ptr::null(),
            0,
            std::ptr::null(),
            0,
            bounds,
            false,
        );
        assert!(!encoded.is_null());
        assert_eq!(flight_encode_sfnt_composite_glyph_result_len(encoded), 10);
        let bytes = (0..10)
            .map(|index| *flight_encode_sfnt_composite_glyph_result_get(encoded, index))
            .collect::<Vec<_>>();
        assert_eq!(bytes, [0xff, 0xff, 0, 1, 0, 2, 0, 3, 0, 4]);

        flight_encode_sfnt_composite_glyph_result_free(encoded.cast());
        flight_free_sfnt_glyph_bounds(bounds);
    }
}

#[test]
fn sfnt_table_list_reaches_font_assembly() {
    unsafe {
        let data = [1_u8, 2, 3];
        let table = flight_create_sfnt_font_table(0x7465_7374, data.as_ptr(), data.len());
        assert!(!table.is_null());

        let tables = flight_vec_sfnt_font_table_create();
        assert!(!tables.is_null());
        assert!(flight_vec_sfnt_font_table_push(tables, table));
        assert_eq!(flight_vec_sfnt_font_table_len(tables), 1);
        assert!(!flight_vec_sfnt_font_table_get(tables, 0).is_null());

        let assembled = flight_assemble_sfnt_font(0x0001_0000, tables);
        assert!(!assembled.is_null());
        assert_eq!(flight_assemble_sfnt_font_result_len(assembled), 32);
        let bytes = (0..32)
            .map(|index| *flight_assemble_sfnt_font_result_get(assembled, index))
            .collect::<Vec<_>>();
        assert_eq!(&bytes[0..4], &[0, 1, 0, 0]);
        assert_eq!(&bytes[12..16], b"test");
        assert_eq!(&bytes[20..24], &[0, 0, 0, 28]);
        assert_eq!(&bytes[24..28], &[0, 0, 0, 3]);
        assert_eq!(&bytes[28..32], &[1, 2, 3, 0]);

        flight_assemble_sfnt_font_result_free(assembled.cast());
        flight_vec_sfnt_font_table_free(tables);
        flight_free_sfnt_font_table(table);
    }
}

#[test]
fn synthetic_woff2_streams_reach_reverse_transform() {
    unsafe {
        let streams = flight_create_synthetic_woff2_glyf_streams();
        assert!(!streams.is_null());
        assert_eq!(flight_get_woff2_glyf_streams_glyph_count(streams), 1);
        assert_eq!(flight_get_woff2_glyf_streams_index_format(streams), 0);

        let reversed = flight_reverse_woff2_glyf_transform(streams);
        assert!(!reversed.is_null());
        assert_eq!((*reversed).glyf.byte_length, 0);
        assert_eq!((*reversed).loca.byte_length, 4);
        let storage = flight_sdk::get_array_buffer_storage(&(*reversed).loca.buffer);
        let storage = storage.read().unwrap();
        let start = (*reversed).loca.byte_offset;
        assert_eq!(&storage[start..start + 4], &[0, 0, 0, 0]);

        flight_free_woff2_reversed_tables(reversed);
        flight_free_woff2_glyf_streams(streams);
    }
}
