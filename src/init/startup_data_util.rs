// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/startup-data-util.cc

use crate::imports::{atexit, fseek, ftell, rewind, stderr};
use crate::include::v8_initialization::V8;
use crate::include::v8_snapshot::StartupData;
use crate::lib::memory::UniquePtrArray_2;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::base::file_utils::relative_path;
use crate::src::base::logging::check_2;
use crate::src::base::platform::wrappers::{fclose, fopen};
use crate::src::utils::utils::print_f_io_file;

pub static G_SNAPSHOT: rt::Global<StartupData> = rt::Global::zeroed();

pub unsafe fn clear_startup_data(data: *mut StartupData) {
    (*data).data = std::ptr::null::<i8>();
    (*data).raw_size = 0;
}

pub unsafe fn delete_startup_data(data: *mut StartupData) {
    if !((*data).data as *mut i8).is_null() {
        rt::operator_delete_array((*data).data as *mut rt::c_void);
    }
    clear_startup_data(data);
}

pub unsafe fn free_startup_data() { delete_startup_data(G_SNAPSHOT.p()); }

pub unsafe fn load(
    blob_file: *const i8,
    startup_data: *mut StartupData,
    setter_fn: Option<unsafe fn(*mut StartupData)>,
) {
    clear_startup_data(startup_data);
    check_2!(blob_file, c"blob_file");
    let file = fopen(blob_file, c"rb".as_ptr());
    if file.is_null() {
        print_f_io_file(*stderr.p(), c"Failed to open startup resource '%s'.\n".as_ptr(), rt::va!(blob_file));
        return;
    }
    fseek(file, 0, 2);
    (*startup_data).raw_size = ftell(file) as i32;
    rewind(file);
    (*startup_data).data =
        rt::operator_new_array(rt::array_size::<i8>((*startup_data).raw_size as usize, 0)) as *const i8;
    let read_size = fread((*startup_data).data as *mut rt::c_void, 1, (*startup_data).raw_size as usize, file) as i32;
    fclose(file);
    if (*startup_data).raw_size == read_size {
        rt::known(setter_fn)(startup_data);
    } else {
        print_f_io_file(*stderr.p(), c"Corrupted startup resource '%s'.\n".as_ptr(), rt::va!(blob_file));
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn load_from_file(snapshot_blob: *const i8) {
    load(snapshot_blob, G_SNAPSHOT.p(), Some(V8::set_snapshot_data_blob));
    atexit(rt::c_callback(Some(free_startup_data as unsafe fn())));
}

// Helper functions to load external startup data.
//
// This is meant as a convenience for stand-alone binaries like d8, cctest,
// unittest. A V8 embedder would likely either handle startup data on their
// own or just disable the feature if they don't want to handle it at all,
// while tools like cctest need to work in either configuration.

pub unsafe fn initialize_external_startup_data(directory_path: *const i8) {
    let snapshot_name: *const i8 = c"snapshot_blob.bin".as_ptr();
    rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, snapshot = relative_path(directory_path, snapshot_name));
    load_from_file(snapshot.get());
}

pub unsafe fn initialize_external_startup_data_from_file(snapshot_blob: *const i8) { load_from_file(snapshot_blob); }

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/init/startup_data_util.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
