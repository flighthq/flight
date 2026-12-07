# Print jobs

Create a job with a title and paper dimensions in millimetres. Render each image or scene to
tightly packed, unpremultiplied RGBA8 pixels. Create a print page with that byte view and its
pixel dimensions, then add the pages to the job in order. Each page reads its view when the job
is submitted. The web host scales its image within the paper without stretching it.

Create the browser capability with `createWebPrintCapability(document)` from
`@flighthq/host-web`. Submit the job from the user's print action. The browser owns the dialog and
any eventual print or PDF output. `Submitted` means the host accepted the job.

Native hosts can supply a print callback over the same portable job. A native host without a
provider reports `CapabilityUnavailable`. Use `explainHostPrintCapability` or
`explain_host_print_capability` to inspect availability.
