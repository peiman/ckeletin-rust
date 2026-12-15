// Import only the command library. A private or missing item would fail
// even if the public crate were allowed to depend on that library.
// Use the Cargo library name here. Omit this case for a binary-only CLI.

use commands as _;

fn main() {}
