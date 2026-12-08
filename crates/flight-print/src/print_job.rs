//! flight-compiler: rust-only

use std::sync::Arc;

use flight_buffer::{ArrayBufferView, get_array_buffer_byte_length};
use flight_host::{
    HostCapabilityBackend, HostCapabilityExplanation, ProviderRef, explain_host_capability_slot,
};

#[derive(Clone)]
pub struct PrintPage {
    pixels: ArrayBufferView,
    height: u32,
    width: u32,
}

#[derive(Clone)]
pub struct PrintJob {
    pub title: String,
    pub paper_width_mm: f32,
    pub paper_height_mm: f32,
    pages: Vec<PrintPage>,
}

/// Submitted means the host accepted the job for presentation to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum PrintJobStatus {
    InvalidJob = 0,
    Submitted = 1,
    CapabilityUnavailable = 2,
    Failed = 3,
}

#[derive(Clone)]
pub struct HostPrintCapability {
    pub provider: ProviderRef,
    pub submit_print_job: Arc<dyn Fn(&PrintJob) -> PrintJobStatus + Send + Sync>,
}

/// Appends a retained page in print order. The page shares its pixel allocation with the caller.
pub fn add_print_job_page(job: &mut PrintJob, page: &PrintPage) {
    job.pages.push(page.clone());
}

pub fn create_print_job(
    title: &str,
    paper_width_mm: f32,
    paper_height_mm: f32,
) -> Option<PrintJob> {
    if !is_paper_size_valid(paper_width_mm, paper_height_mm) {
        return None;
    }
    return Some(PrintJob {
        title: title.to_string(),
        paper_width_mm,
        paper_height_mm,
        pages: Vec::new(),
    });
}

/// Starts a page from tightly packed, unpremultiplied RGBA8 pixels. The view may begin at any
/// byte offset in its backing allocation. Pixels remain caller-owned and are read at submission.
pub fn create_print_page(pixels: &ArrayBufferView, width: u32, height: u32) -> Option<PrintPage> {
    let byte_length = (width as usize)
        .checked_mul(height as usize)?
        .checked_mul(4)?;
    let end = pixels.byte_offset.checked_add(byte_length)?;
    if byte_length == 0
        || byte_length != pixels.byte_length
        || end > get_array_buffer_byte_length(&pixels.buffer)
    {
        return None;
    }
    return Some(PrintPage {
        pixels: pixels.clone(),
        height,
        width,
    });
}

/// Native hosts without a print provider pass None and report capability absence.
pub fn explain_host_print_capability(
    host: Option<&HostPrintCapability>,
) -> HostCapabilityExplanation {
    return explain_host_capability_slot(
        "HostPrintCapability",
        "print",
        "job",
        host.is_some(),
        "print jobs cannot be submitted",
        "supply a print capability from the host",
        vec![HostCapabilityBackend {
            entry_point: "createWebPrintCapability".to_string(),
            package_name: "@flighthq/host-web".to_string(),
            platform: "web".to_string(),
        }],
    );
}

pub fn get_print_job_page(job: &PrintJob, index: usize) -> Option<PrintPage> {
    return job.pages.get(index).cloned();
}

pub fn get_print_job_page_count(job: &PrintJob) -> usize {
    return job.pages.len();
}

pub fn get_print_page_height(page: &PrintPage) -> u32 {
    return page.height;
}

pub fn get_print_page_pixels(page: &PrintPage) -> ArrayBufferView {
    return page.pixels.clone();
}

pub fn get_print_page_width(page: &PrintPage) -> u32 {
    return page.width;
}

pub fn submit_print_job(host: Option<&HostPrintCapability>, job: &PrintJob) -> PrintJobStatus {
    if job.pages.is_empty() || !is_paper_size_valid(job.paper_width_mm, job.paper_height_mm) {
        return PrintJobStatus::InvalidJob;
    }
    return match host {
        Some(host) => (host.submit_print_job)(job),
        None => PrintJobStatus::CapabilityUnavailable,
    };
}

fn is_paper_size_valid(width: f32, height: f32) -> bool {
    return width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0;
}
