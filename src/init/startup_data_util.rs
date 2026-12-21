// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/startup-data-util.cc

use crate::imports::{atexit, stderr};
use crate::include::v8_initialization::V8;
use crate::include::v8_snapshot::StartupData;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::src::base::file_utils::relative_path;
use crate::src::base::logging::check_2;
use crate::src::base::platform::platform::{FileMode, MemoryMappedFile};
use crate::src::base::platform::platform_posix::PosixMemoryMappedFile;
use crate::src::utils::utils::printf_io_file;
use rt::{Place as _, Ptr, Text as _};

pub static G_SNAPSHOT: rt::Global<StartupData> = rt::Global::zeroed();

pub static G_SNAPSHOT_FILE: rt::Global<Ptr<MemoryMappedFile>> = rt::Global::new(Ptr::null());

pub unsafe fn clear_startup_data(data: Ptr<StartupData>) {
    data.m().data = Ptr::null();
    data.m().raw_size = 0;
}

pub unsafe fn free_startup_data() {
    clear_startup_data(G_SNAPSHOT.p());
    let p = *G_SNAPSHOT_FILE.p();
    if !p.is_null() {
        p.delete();
    }
    *G_SNAPSHOT_FILE.p().m() = Ptr::null();
}

/// The file is mapped, not read: nobody writes to the data, so it needs no
/// memory of its own, and parts that nobody reads aren't loaded.
pub unsafe fn load(blob_file: Ptr<i8>, startup_data: Ptr<StartupData>, setter_fn: Option<unsafe fn(*mut StartupData)>) {
    free_startup_data();
    check_2!(blob_file, c"blob_file");
    *G_SNAPSHOT_FILE.p().m() = MemoryMappedFile::open(blob_file, FileMode::ReadOnly);
    if (*G_SNAPSHOT_FILE.p()).is_null() {
        printf_io_file(*stderr.p(), c"Failed to open startup resource '%s'.\n".p(), rt::va!(blob_file));
        return;
    }
    startup_data.m().data = (*G_SNAPSHOT_FILE.p()).cast::<PosixMemoryMappedFile>().memory().cast();
    startup_data.m().raw_size = (*G_SNAPSHOT_FILE.p()).cast::<PosixMemoryMappedFile>().size() as i32;
    rt::known(setter_fn)(startup_data.raw());
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn load_from_file(snapshot_blob: Ptr<i8>) {
    load(snapshot_blob, G_SNAPSHOT.p(), Some(V8::set_snapshot_data_blob_plain));
    atexit(rt::c_callback(Some(free_startup_data as unsafe fn())));
}

// Helper functions to load external startup data.
//
// This is meant as a convenience for stand-alone binaries like d8, cctest,
// unittest. A V8 embedder would likely either handle startup data on their
// own or just disable the feature if they don't want to handle it at all,
// while tools like cctest need to work in either configuration.

pub unsafe fn initialize_external_startup_data(directory_path: Ptr<i8>) {
    let snapshot_name = c"snapshot_blob.bin".p();
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        snapshot = relative_path(directory_path, snapshot_name)
    );
    load_from_file(snapshot.get());
}

pub unsafe fn initialize_external_startup_data_from_file(snapshot_blob: Ptr<i8>) { load_from_file(snapshot_blob); }

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/init/startup_data_util.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
