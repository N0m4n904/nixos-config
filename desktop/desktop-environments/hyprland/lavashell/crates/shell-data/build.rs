// SPDX-License-Identifier: GPL-3.0-only
use std::env::{self, VarError};
use std::fs;
use std::io;
use std::path::PathBuf;

const PROTOCOLS: &str = "LAVASHELL_HYPRLAND_PROTOCOLS";
const TOPLEVEL_MAPPING: &str =
    "share/hyprland-protocols/protocols/hyprland-toplevel-mapping-v1.xml";

fn main() -> Result<(), ProtocolError> {
    println!("cargo::rerun-if-env-changed={PROTOCOLS}");
    let package = env::var(PROTOCOLS).map_err(ProtocolError::Unset)?;
    let file = PathBuf::from(package).join(TOPLEVEL_MAPPING);
    let protocol =
        fs::canonicalize(&file).map_err(|source| ProtocolError::Find { file, source })?;
    println!("cargo::rerun-if-changed={}", protocol.display());
    let path = protocol
        .to_str()
        .ok_or_else(|| ProtocolError::NotUtf8(protocol.clone()))?;
    let output = PathBuf::from(env::var_os("OUT_DIR").ok_or(ProtocolError::NoOutputDirectory)?);
    let write = |name: &str, macro_name: &str| {
        let code = format!("wayland_scanner::{macro_name}!({path:?});\n");
        fs::write(output.join(name), code).map_err(ProtocolError::Write)
    };
    write("toplevel_mapping_interfaces.rs", "generate_interfaces")?;
    write("toplevel_mapping_client.rs", "generate_client_code")
}

#[derive(Debug, thiserror::Error)]
enum ProtocolError {
    #[error("{PROTOCOLS} must name the hyprland-protocols package")]
    Unset(#[source] VarError),
    #[error("the toplevel mapping protocol is not at {}", .file.display())]
    Find {
        file: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("the path {} is not UTF-8, which wayland-scanner needs", .0.display())]
    NotUtf8(PathBuf),
    #[error("cargo did not name an output directory")]
    NoOutputDirectory,
    #[error("the toplevel mapping protocol code could not be written")]
    Write(#[source] io::Error),
}
