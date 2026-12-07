// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: MPL-2.0

use windows_bindgen::Bindgen;

fn generate_windows_binding() {
    Bindgen::new()
        .filters([
            "LoadLibraryW",
            "FreeLibrary",
            "GetProcAddress",
            "RtlGetVersion",
            "OSVERSIONINFOW",
            "STATUS_SUCCESS",
        ])
        .full()
        .write();
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    generate_windows_binding();
}
