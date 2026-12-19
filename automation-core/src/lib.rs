//! FitNesse (Slim) fixtures. Every fixture is registered under the `utils`
//! package, so wiki pages keep `|import|utils|` and `|Script|UI|`.

pub mod common;
pub mod file_util;
pub mod http;
pub mod log;
pub mod regex_util;
pub mod runtime;
pub mod ui;

use std::io::{Read, Write};

use rust_slim::SlimServer;

pub fn register_fixtures<R: Read, W: Write>(server: &mut SlimServer<R, W>) {
    server.add_fixture::<ui::Ui>();
    server.add_fixture::<http::Http>();
    server.add_fixture::<common::Common>();
    server.add_fixture::<regex_util::Regex>();
    server.add_fixture::<file_util::FileUtil>();
    server.add_fixture::<log::Log>();
}
