// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/icu_util.cc

use crate::imports::{atexit, udata_set_common_data_78, udata_set_file_access_78};
use crate::lib::memory::{UniquePtrI8Array, UniquePtrMemoryMappedFile};
use crate::lib::third_party::icu::source::common::unicode::udata::UDATA_ONLY_PACKAGES;
use crate::lib::third_party::icu::source::common::unicode::utypes::U_ZERO_ERROR;
use crate::src::base::file_utils::relative_path;
use crate::src::base::platform::platform::{FileMode, MemoryMappedFile, MemoryMappedFileVtable};
use crate::src::base::platform::platform_posix::PosixMemoryMappedFile;

pub static G_ICU_DATA_FILE: rt::Global<*mut MemoryMappedFile> =
    rt::Global::new(std::ptr::null_mut::<MemoryMappedFile>());

pub unsafe fn free_icu_data_file() {
    let p = *G_ICU_DATA_FILE.p();
    if !p.is_null() {
        ((**(p as *const *const MemoryMappedFileVtable)).delete)(p);
    }
}

/// Like above, but using the default icudt[lb].dat location if icu_data_file is
/// not specified.
pub unsafe fn initialize_icu_default_location(exec_path: *const i8, icu_data_file: *const i8) -> bool {
    if !icu_data_file.is_null() {
        return initialize_icu(icu_data_file);
    }
    rt::scoped!(UniquePtrI8Array, icu_data_file_default = relative_path(exec_path, c"icudtl.dat".as_ptr()));
    initialize_icu(icu_data_file_default.get())
}

/// Call this function to load ICU's data tables for the current process.  This
/// function should be called before ICU is used.
pub unsafe fn initialize_icu(icu_data_file: *const i8) -> bool {
    if icu_data_file.is_null() {
        return false;
    }
    // On Windows MemoryMappedFile decodes the path as UTF-8 while fopen uses the
    // ANSI code page, and on z/OS MemoryMappedFile::open mishandles a missing
    // file, so both keep reading the file into a heap buffer.

    if !(*G_ICU_DATA_FILE.p()).is_null() {
        return true;
    }
    rt::scoped!(
        UniquePtrMemoryMappedFile,
        file = UniquePtrMemoryMappedFile::with_p(MemoryMappedFile::open(icu_data_file, FileMode::ReadOnly))
    );
    // Empty files are opened but not mapped.
    if !file.to_bool()
        || ({
            let object = file.arrow() as *const MemoryMappedFile;
            PosixMemoryMappedFile::memory(object as *const PosixMemoryMappedFile)
        })
        .is_null()
    {
        return false;
    }
    *G_ICU_DATA_FILE.p() = UniquePtrMemoryMappedFile::release(&raw mut file);
    atexit(rt::c_callback(Some(free_icu_data_file as unsafe fn())));
    let object = *G_ICU_DATA_FILE.p() as *const MemoryMappedFile;
    let data = PosixMemoryMappedFile::memory(object as *const PosixMemoryMappedFile) as *const rt::c_void;
    let mut err = U_ZERO_ERROR;
    udata_set_common_data_78(data, &raw mut err);
    // Never try to load ICU data from files.
    udata_set_file_access_78(UDATA_ONLY_PACKAGES, &raw mut err);
    err == U_ZERO_ERROR
}
