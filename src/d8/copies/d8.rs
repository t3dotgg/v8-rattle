// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8.cc, src/d8/d8.h

use crate::imports::{alloc_269, alloc_271};
use crate::include::v8_script::ScriptCompilerCompileOptions;
use crate::lib::string::basic_string;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc::PartitionAllocator;
use crate::src::d8::d8::{
    CHECK_D8_FLAG_CONTRADICTIONS, CodeCacheOptions, PAInSandboxAllocator, ShellOptionsDisallowReassignment,
    ShellOptionsDisallowReassignmentString, ShellSetOptionsClosure, ShellSetOptionsClosure_2, SourceGroup,
    report_flag_error, report_flag_warning,
};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};

impl ShellOptionsDisallowReassignmentString {
    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *const i8, value: *mut basic_string<i8>) {
        (*this).name = name;
        <basic_string<i8>>::construct_copy(&raw mut (*this).value, value);
        <basic_string<i8>>::construct_copy(&raw mut (*this).default_value, value);
        (*this).specified = false;
    }

    #[inline]
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_copy(ret, &raw const (*this).value);
    }

    #[inline]
    pub unsafe fn assign_string(this: *mut Self, value: *mut basic_string<i8>) -> *mut Self {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if (*this).specified {
                report_flag_error(c"Repeated specification of d8 flag --%s".as_ptr(), (*this).name);
            }
        }
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).value, value);
        (*this).specified = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).default_value);
        <basic_string<i8>>::destroy(&raw mut (*this).value);
    }
}

impl ShellOptionsDisallowReassignment<bool, true> {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.value }

    #[inline]
    pub unsafe fn assign_bool(this: *mut Self, value: bool) -> *mut Self {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if (*this).specified && (*this).value != value {
                report_flag_error(c"Contradictory values for d8 flag --%s".as_ptr(), (*this).name);
            }
        }
        (*this).value = value;
        (*this).specified = true;
        this
    }

    #[inline]
    pub unsafe fn was_specified_bool(self) -> bool { self.specified }

    #[inline]
    pub unsafe fn name_bool(self) -> *const i8 { self.name }
}

impl ShellOptionsDisallowReassignment<*const i8, false> {
    #[inline]
    pub unsafe fn to_str(this: *const Self) -> *const i8 { (*this).value }
}

impl ShellOptionsDisallowReassignment<i32, false> {
    #[inline]
    pub unsafe fn to_i32(this: *const Self) -> i32 { (*this).value }
}

impl ShellOptionsDisallowReassignment<usize, false> {
    #[inline]
    pub unsafe fn to_usize(this: *const Self) -> usize { (*this).value }
}

impl ShellOptionsDisallowReassignment<ScriptCompilerCompileOptions, true> {
    #[inline]
    pub unsafe fn to_compile_options(this: *const Self) -> ScriptCompilerCompileOptions { (*this).value }

    #[inline]
    pub unsafe fn assign_compile_options(this: *mut Self, value: ScriptCompilerCompileOptions) -> *mut Self {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if (*this).specified && (*this).value != value {
                report_flag_error(c"Contradictory values for d8 flag --%s".as_ptr(), (*this).name);
            }
        }
        (*this).value = value;
        (*this).specified = true;
        this
    }
}

impl ShellOptionsDisallowReassignment<CodeCacheOptions, true> {
    #[inline]
    pub unsafe fn to_code_cache_options(this: *const Self) -> CodeCacheOptions { (*this).value }

    #[inline]
    pub unsafe fn assign_code_cache_options(this: *mut Self, value: CodeCacheOptions) -> *mut Self {
        if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
            if (*this).specified && (*this).value != value {
                report_flag_error(c"Contradictory values for d8 flag --%s".as_ptr(), (*this).name);
            }
        }
        (*this).value = value;
        (*this).specified = true;
        this
    }
}

impl ShellOptionsDisallowReassignment<*mut SourceGroup, false> {
    #[inline]
    pub unsafe fn to_source_group_ptr(this: *const Self) -> *mut SourceGroup { (*this).value }
}

impl PAInSandboxAllocator {
    #[inline]
    pub unsafe fn allocate_internal_3(this: *mut Self, length: usize) -> *mut rt::c_void {
        // The V8 sandbox requires all ArrayBuffer backing stores to be allocated
        // inside the sandbox address space. This isn't guaranteed if allocation
        // override hooks (which are e.g. used by GWP-ASan) are enabled or if a
        // memory tool (e.g. ASan) overrides malloc, so disable both.
        alloc_271(PartitionAllocator::root(&raw mut (*this).partition), length, c"PAInSandboxAllocator".as_ptr())
    }

    #[inline]
    pub unsafe fn allocate_internal_return_null(this: *mut Self, length: usize) -> *mut rt::c_void {
        // The V8 sandbox requires all ArrayBuffer backing stores to be allocated
        // inside the sandbox address space. This isn't guaranteed if allocation
        // override hooks (which are e.g. used by GWP-ASan) are enabled or if a
        // memory tool (e.g. ASan) overrides malloc, so disable both.
        alloc_269(PartitionAllocator::root(&raw mut (*this).partition), length, c"PAInSandboxAllocator".as_ptr())
    }
}

impl ShellSetOptionsClosure {
    #[inline]
    pub unsafe fn call_bool(this: *const Self, flag: *mut ShellOptionsDisallowReassignment<bool, true>) {
        if !(*flag).was_specified_bool() {
            return;
        }
        if *(*this).disallow_unsafe_flags {
            if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
                report_flag_error(
                    c"Command-line provided flag --%s is prohibited by --disallow-unsafe-flags".as_ptr(),
                    (*flag).name_bool(),
                );
            } else {
                report_flag_warning(
                    c"resetting d8 flag --%s due to --disallow-unsafe-flags".as_ptr(),
                    rt::va!((*flag).name_bool()),
                );
                ShellOptionsDisallowReassignment::<bool, true>::reset(flag);
            }
        } else {
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).test_only_unsafe, true);
        }
    }
}

impl ShellSetOptionsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, flag: *mut ShellOptionsDisallowReassignment<bool, true>) {
        if !(*flag).was_specified_bool() {
            return;
        }
        if *(*this).disallow_developer_only_features {
            if *CHECK_D8_FLAG_CONTRADICTIONS.p() {
                report_flag_error(
                    c"Command-line provided flag --%s is prohibited by --disallow-developer-only-features".as_ptr(),
                    (*flag).name_bool(),
                );
            } else {
                report_flag_warning(
                    c"resetting d8 flag --%s due to --disallow-developer-only-features".as_ptr(),
                    rt::va!((*flag).name_bool()),
                );
                ShellOptionsDisallowReassignment::<bool, true>::reset(flag);
            }
        } else {
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).developer_only_features, true);
        }
    }
}
