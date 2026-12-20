// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/icu_util.cc

use crate::imports::{atexit, udata_setCommonData_78, udata_setFileAccess_78};
use crate::lib::third_party::icu::source::common::unicode::udata::UDATA_ONLY_PACKAGES;
use crate::lib::third_party::icu::source::common::unicode::utypes::{UErrorCode, U_ZERO_ERROR};
use crate::src::base::file_utils::RelativePath;
use crate::src::base::platform::platform::{
    OS_MemoryMappedFile, OS_MemoryMappedFile_vtable, os_memory_mapped_file_file_mode,
};
use crate::src::base::platform::platform_posix::PosixMemoryMappedFile;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_MemoryMappedFile;

pub static g_icu_data_file: rt::Global<*mut OS_MemoryMappedFile> =
    rt::Global::new(std::ptr::null_mut::<OS_MemoryMappedFile>());

pub unsafe fn free_icu_data_file() {
    let p_1 = *g_icu_data_file.p();
    if !p_1.is_null() {
        ((**(p_1 as *const *const OS_MemoryMappedFile_vtable)).delete)(p_1);
    }
}

pub unsafe fn InitializeICUDefaultLocation(exec_path: *const i8, icu_data_file: *const i8) -> bool {
    if !icu_data_file.is_null() {
        return InitializeICU(icu_data_file);
    }
    let mut icu_data_file_default = RelativePath(exec_path, c"icudtl.dat".as_ptr());
    let _icu_data_file_default = rt::guard(&raw mut icu_data_file_default);
    InitializeICU(icu_data_file_default.get())
}

pub unsafe fn InitializeICU(icu_data_file: *const i8) -> bool {
    if icu_data_file.is_null() {
        return false;
    }
    if !(*g_icu_data_file.p()).is_null() {
        return true;
    }
    let mut file = unique_ptr_MemoryMappedFile::new_ad07(OS_MemoryMappedFile::open(
        icu_data_file,
        os_memory_mapped_file_file_mode::kReadOnly,
    ));
    let _file = rt::guard(&raw mut file);
    // Empty files are opened but not mapped.
    if !file.to_bool()
        || ({
            let this_1 = file.op_arrow() as *const OS_MemoryMappedFile;
            PosixMemoryMappedFile::memory(this_1 as *const PosixMemoryMappedFile)
        })
        .is_null()
    {
        return false;
    }
    *g_icu_data_file.p() = unique_ptr_MemoryMappedFile::release(&raw mut file);
    atexit(rt::c_callback(Some(free_icu_data_file as unsafe fn())));
    let this_2 = *g_icu_data_file.p() as *const OS_MemoryMappedFile;
    let data = PosixMemoryMappedFile::memory(this_2 as *const PosixMemoryMappedFile) as *const rt::c_void;
    let mut err: UErrorCode = U_ZERO_ERROR;
    udata_setCommonData_78(data, &raw mut err);
    udata_setFileAccess_78(UDATA_ONLY_PACKAGES, &raw mut err);
    err == U_ZERO_ERROR
}
