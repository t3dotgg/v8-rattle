// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/icu_util.cc
// What libv8.so has in another form than src/init/icu_util.rs, or alone.

use super::*;

pub unsafe extern "C" fn free_icu_data_file_c() { free_icu_data_file() }

/// Call this function to load ICU's data tables for the current process.  This
/// function should be called before ICU is used.
pub unsafe fn initialize_icu(icu_data_file: Ptr<i8>) -> bool {
    if icu_data_file.is_null() {
        return false;
    }
    // On Windows MemoryMappedFile decodes the path as UTF-8 while fopen uses the
    // ANSI code page, and on z/OS MemoryMappedFile::open mishandles a missing
    // file, so both keep reading the file into a heap buffer.

    if !(*G_ICU_DATA_FILE.p()).is_null() {
        return true;
    }
    rt::scoped!(unique_ptr<MemoryMappedFile, default_delete<MemoryMappedFile>>, file = unique_ptr::<MemoryMappedFile, default_delete<MemoryMappedFile>>::with_ptr(MemoryMappedFile::open(icu_data_file, FileMode::ReadOnly)));
    // Empty files are opened but not mapped.
    if !file.to_bool() || file.arrow().cast::<PosixMemoryMappedFile>().memory().is_null() {
        return false;
    }
    *G_ICU_DATA_FILE.p().m() = file.release();
    atexit(Some(free_icu_data_file_c));
    let data = (*G_ICU_DATA_FILE.p()).cast::<PosixMemoryMappedFile>().memory();
    let mut err = U_ZERO_ERROR;
    udata_set_common_data_78(data.raw(), err.p().raw());
    // Never try to load ICU data from files.
    udata_set_file_access_78(UDATA_ONLY_PACKAGES, err.p().raw());
    err == U_ZERO_ERROR
}
