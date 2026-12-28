//! Lets AI agents see the apps of this machine and ask to publish them. It only listens on this machine, and needs a token.

mod access;
mod approvals;
mod server;
mod tools;

pub use access::Access;
pub use approvals::{Approval, Approvals};
pub use server::{Server, PORT};
