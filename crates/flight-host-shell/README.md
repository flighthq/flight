# flight-host-shell

Native child-process support for Flight's shell capability seam. A host lends one process
capability backed only by `std::process`: commands receive an argument vector without shell
parsing, optional environment entries overlay the ambient environment, and an optional working
directory is applied before launch. Every child owns piped stdin, stdout, and stderr byte streams,
a shared exit status, and an idempotent termination request.

This is a native host crate. Web hosts keep the optional process capability absent.
