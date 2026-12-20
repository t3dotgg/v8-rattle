// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/startup-data-util.cc

use crate::imports::{atexit, fseek, ftell, rewind, stderr};
use crate::include::v8_initialization::V8;
use crate::include::v8_snapshot::StartupData;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::base::file_utils::RelativePath;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::wrappers::{Fclose, Fopen};
use crate::src::utils::utils::PrintF__IO_FILE_ptr;

pub static g_snapshot: rt::Global<StartupData> = rt::Global::zeroed();

pub unsafe fn ClearStartupData(data: *mut StartupData) {
    (*data).data = std::ptr::null::<i8>();
    (*data).raw_size = 0;
}

pub unsafe fn DeleteStartupData(data: *mut StartupData) {
    if !((*data).data as *mut i8).is_null() {
        rt::operator_delete((*data).data as *mut rt::c_void);
    }
    ClearStartupData(data);
}

pub unsafe fn FreeStartupData() { DeleteStartupData(g_snapshot.p()); }

pub unsafe fn Load(
    blob_file: *const i8,
    startup_data: *mut StartupData,
    setter_fn: Option<unsafe fn(*mut StartupData)>,
) {
    ClearStartupData(startup_data);
    rt::check!(!blob_file.is_null(), V8_Fatal, c"blob_file");
    let file = Fopen(blob_file, c"rb".as_ptr());
    if file.is_null() {
        PrintF__IO_FILE_ptr(*stderr.p(), c"Failed to open startup resource '%s'.\n".as_ptr(), rt::va!(blob_file));
        return;
    }
    fseek(file, 0, 2);
    (*startup_data).raw_size = ftell(file) as i32;
    rewind(file);
    (*startup_data).data = rt::operator_new(rt::array_size::<i8>((*startup_data).raw_size as usize, 0)) as *const i8;
    let read_size = fread((*startup_data).data as *mut rt::c_void, 1, (*startup_data).raw_size as usize, file) as i32;
    Fclose(file);
    if (*startup_data).raw_size == read_size {
        rt::known(setter_fn)(startup_data);
    } else {
        PrintF__IO_FILE_ptr(*stderr.p(), c"Corrupted startup resource '%s'.\n".as_ptr(), rt::va!(blob_file));
    }
}

pub unsafe fn LoadFromFile(snapshot_blob: *const i8) {
    Load(snapshot_blob, g_snapshot.p(), Some(V8::SetSnapshotDataBlob));
    atexit(rt::c_callback(Some(FreeStartupData as unsafe fn())));
}

// Helper functions to load external startup data.
//
// This is meant as a convenience for stand-alone binaries like d8, cctest,
// unittest. A V8 embedder would likely either handle startup data on their
// own or just disable the feature if they don't want to handle it at all,
// while tools like cctest need to work in either configuration.

pub unsafe fn InitializeExternalStartupData(directory_path: *const i8) {
    let snapshot_name: *const i8 = c"snapshot_blob.bin".as_ptr();
    let mut snapshot = RelativePath(directory_path, snapshot_name);
    let _snapshot = rt::guard(&raw mut snapshot);
    LoadFromFile(snapshot.get());
}

pub unsafe fn InitializeExternalStartupDataFromFile(snapshot_blob: *const i8) { LoadFromFile(snapshot_blob); }
