// Copyright 2008 Google Inc.
// All Rights Reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-param-util.h

use crate::lib::string::string;
use crate::lib::unordered_map::unordered_map_string_usize;
use crate::test_::common::copies::lib::__vector::vector::vector_4200;
use crate::test_::common::copies::lib::map::map_string_1d64;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::CodeLocation;

// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
//
// ParameterizedTestSuiteInfoBase is a generic interface
// to ParameterizedTestSuiteInfo classes. ParameterizedTestSuiteInfoBase
// accumulates test information provided by TEST_P macro invocations
// and generators provided by INSTANTIATE_TEST_SUITE_P macro invocations
// and uses that information to register all resulting test instances
// in RegisterTests method. The ParameterizeTestSuiteRegistry class holds
// a collection of pointers to the ParameterizedTestSuiteInfo objects
// and calls RegisterTests() on each of them when asked.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoBase_vtable {
    pub destroy: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
    pub delete: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
    pub GetTestSuiteName: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const string,
    pub GetTestSuiteTypeId: unsafe fn(*const ParameterizedTestSuiteInfoBase) -> *const rt::c_void,
    pub RegisterTests: unsafe fn(*mut ParameterizedTestSuiteInfoBase),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteInfoBase {
    pub vptr: *const rt::Table,
}

pub static ParameterizedTestSuiteInfoBase_VTABLE: rt::Const<(rt::VTable<ParameterizedTestSuiteInfoBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParameterizedTestSuiteInfoBase_vtable {
            destroy: ParameterizedTestSuiteInfoBase::dtor,
            delete: |p0| unsafe {
                ParameterizedTestSuiteInfoBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetTestSuiteName: |p0| rt::pure_virtual(),
            GetTestSuiteTypeId: |p0| rt::pure_virtual(),
            RegisterTests: |p0| rt::pure_virtual(),
        },
    },));

impl ParameterizedTestSuiteInfoBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ParameterizedTestSuiteInfoBase_VTABLE.0.0.slots as *const rt::Table }
    }
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
//
// Report a the name of a test_suit as safe to ignore
// as the side effect of construction of this type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkAsIgnored {
    pub _empty: u8,
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
//
// ParameterizedTestSuiteRegistry contains a map of
// ParameterizedTestSuiteInfoBase classes accessed by test suite names. TEST_P
// and INSTANTIATE_TEST_SUITE_P macros use it to locate their corresponding
// ParameterizedTestSuiteInfo descriptors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterizedTestSuiteRegistry {
    pub test_suite_infos_: vector_4200,
    pub suite_name_to_info_index_: unordered_map_string_usize,
}

impl ParameterizedTestSuiteRegistry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { test_suite_infos_: vector_4200::new(), suite_name_to_info_index_: unordered_map_string_usize::new() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        for test_suite_info in rt::each(
            vector_4200::begin(&raw mut (*this).test_suite_infos_).__i_,
            vector_4200::end(&raw mut (*this).test_suite_infos_).__i_,
        ) {
            if !(*test_suite_info).is_null() {
                ((**(*test_suite_info as *const *const ParameterizedTestSuiteInfoBase_vtable)).delete)(
                    *test_suite_info,
                );
            }
        }
        unordered_map_string_usize::__Cr_dtor_ced6f(&raw mut (*this).suite_name_to_info_index_);
        vector_4200::dtor(&raw mut (*this).test_suite_infos_);
    }

    #[inline]
    pub unsafe fn RegisterTests(this: *mut Self) {
        for test_suite_info in rt::each(
            vector_4200::begin(&raw mut (*this).test_suite_infos_).__i_,
            vector_4200::end(&raw mut (*this).test_suite_infos_).__i_,
        ) {
            ((**(*test_suite_info as *const *const ParameterizedTestSuiteInfoBase_vtable)).RegisterTests)(
                *test_suite_info,
            );
        }
    }
}

// Keep track of what type-parameterized test suite are defined and
// where as well as which are intatiated. This allows susequently
// identifying suits that are defined but never used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestSuiteRegistry {
    pub suites_: map_string_1d64,
}

impl TypeParameterizedTestSuiteRegistry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { map_string_1d64::ctor(&raw mut (*this).suites_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_string_1d64::dtor(&raw mut (*this).suites_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo {
    pub code_location: CodeLocation,
    pub instantiated: bool,
}

impl rt::Destroy for TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo) {
        TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::dtor(this)
    }
}

impl TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo {
    #[inline]
    pub unsafe fn internal_ctor_TypeParameterizedTestSuiteInfo_ref_2f68d(this: *mut Self, p1: *const Self) {
        CodeLocation::internal_ctor_CodeLocation_ref_6ea72(
            &raw mut (*this).code_location,
            &raw const (*p1).code_location,
        );
        (*this).instantiated = (*p1).instantiated;
    }

    #[inline]
    pub unsafe fn internal_ctor_TypeParameterizedTestSuiteInfo_ref_4cca3(this: *mut Self, p1: *mut Self) {
        CodeLocation::internal_ctor_CodeLocation_ref_1344c(
            &raw mut (*this).code_location,
            &raw mut (*p1).code_location,
        );
        (*this).instantiated = (*p1).instantiated;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeLocation::dtor(&raw mut (*this).code_location); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, c: *mut CodeLocation) {
        CodeLocation::internal_ctor_CodeLocation_ref_1344c(&raw mut (*this).code_location, c);
        (*this).instantiated = false;
    }
}
