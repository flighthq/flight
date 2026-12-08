use std::sync::{Arc, Mutex};

use flight_buffer::{
    ArrayBufferViewKind, create_array_buffer_from_bytes, create_array_buffer_view,
    equals_array_buffer,
};
use flight_print::{
    HostPrintCapability, PrintJobStatus, add_print_job_page, create_print_job, create_print_page,
    explain_host_print_capability, get_print_job_page, get_print_job_page_count,
    get_print_page_height, get_print_page_pixels, get_print_page_width, submit_print_job,
};

#[test]
fn print_job_keeps_order_and_aliases_the_rendered_page_views() {
    let buffer = create_array_buffer_from_bytes(Box::new([7, 255, 0, 0, 255, 0, 255, 0, 255]));
    let pixels = create_array_buffer_view(&buffer, 1, 8, ArrayBufferViewKind::Uint8Array).unwrap();
    let wide = create_print_page(&pixels, 2, 1).unwrap();
    let tall = create_print_page(&pixels, 1, 2).unwrap();
    assert!(create_print_page(&pixels, 2, 2).is_none());
    assert!(create_print_job("invalid", f32::INFINITY, 200.0).is_none());

    let mut job = create_print_job("Document", 210.0, 297.0).unwrap();
    assert_eq!(submit_print_job(None, &job), PrintJobStatus::InvalidJob);
    add_print_job_page(&mut job, &wide);
    add_print_job_page(&mut job, &tall);
    assert_eq!(
        submit_print_job(None, &job),
        PrintJobStatus::CapabilityUnavailable
    );
    assert!(!explain_host_print_capability(None).is_present);
    assert!(get_print_job_page(&job, 2).is_none());

    let observed = Arc::new(Mutex::new(Vec::new()));
    let received = observed.clone();
    let capability = HostPrintCapability {
        provider: Arc::new(()),
        submit_print_job: Arc::new(move |job| {
            assert_eq!(job.title, "Document");
            let mut sizes = received.lock().unwrap();
            for index in 0..get_print_job_page_count(job) {
                let page = get_print_job_page(job, index).unwrap();
                let pixels = get_print_page_pixels(&page);
                assert!(equals_array_buffer(&buffer, &pixels.buffer));
                assert_eq!(pixels.byte_offset, 1);
                sizes.push((get_print_page_width(&page), get_print_page_height(&page)));
            }
            PrintJobStatus::Submitted
        }),
    };
    assert!(explain_host_print_capability(Some(&capability)).is_present);
    assert_eq!(
        submit_print_job(Some(&capability), &job),
        PrintJobStatus::Submitted
    );
    assert_eq!(*observed.lock().unwrap(), vec![(2, 1), (1, 2)]);
}
