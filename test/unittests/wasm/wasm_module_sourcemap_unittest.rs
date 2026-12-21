// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-module-sourcemap-unittest.cc

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_primitive::{NewStringType, String};
use crate::lib::memory::{
    UniquePtrWasmModuleSourceMapTestGetFilenameTest, UniquePtrWasmModuleSourceMapTestHasSourceTest,
    UniquePtrWasmModuleSourceMapTestHasValidEntryTest, UniquePtrWasmModuleSourceMapTestInvalidSourceMapTest,
    UniquePtrWasmModuleSourceMapTestSourceLineTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_module_source_map_test;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{cmp_helper_streq, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(WasmModuleSourceMapTest, base: TestWithIsolateAndZone);

impl WasmModuleSourceMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_MODULE_SOURCE_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestVtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTest),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTest),
    pub set_up: unsafe fn(*mut WasmModuleSourceMapTest),
    pub tear_down: unsafe fn(*mut WasmModuleSourceMapTest),
    pub test_body: unsafe fn(*mut WasmModuleSourceMapTest),
    pub setup: unsafe fn(*mut WasmModuleSourceMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MODULE_SOURCE_MAP_TEST_VTABLE: rt::Const<(rt::VTable<WasmModuleSourceMapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmModuleSourceMapTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestInvalidSourceMapTest {
    pub base: WasmModuleSourceMapTest,
}

rt::derives!(WasmModuleSourceMapTestInvalidSourceMapTest, base: WasmModuleSourceMapTest);

impl WasmModuleSourceMapTestInvalidSourceMapTest {
    pub unsafe fn test_body(&self) {
        let i_isolate = InternalTestWithIsolate::isolate(self);
        let v8_isolate = i_isolate.cast::<Isolate>();
        // Incomplete source map without "sources" entry.
        let mut incomplete_src_map: [i8; 156] = const {
            rt::chars(b"{\"version\":3,\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let incomplete_src_map_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, incomplete_src_map.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p.construct(v8_isolate, incomplete_src_map_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, incomplete_src_map_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p));
        expect_false!(
            incomplete_src_map_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"incomplete_src_map_ptr->IsValid()",
            34
        );
        // Miswrite key "mappings" as "mapping".
        let mut wrong_key: [i8; 189] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mapping\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let wrong_key_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, wrong_key.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p_2 = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p_2.construct(v8_isolate, wrong_key_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, wrong_key_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p_2));
        expect_false!(
            wrong_key_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"wrong_key_ptr->IsValid()",
            46
        );
        // Wrong version number.
        let mut wrong_ver: [i8; 190] = const {
            rt::chars(b"{\"version\":2,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let wrong_ver_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, wrong_ver.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p_3 = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p_3.construct(v8_isolate, wrong_ver_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, wrong_ver_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p_3));
        expect_false!(
            wrong_ver_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"wrong_ver_ptr->IsValid()",
            58
        );
        // Wrong type of "version" entry.
        let mut ver_as_arr: [i8; 192] = const {
            rt::chars(b"{\"version\":[3],\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let ver_as_arr_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, ver_as_arr.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p_4 = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p_4.construct(v8_isolate, ver_as_arr_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, ver_as_arr_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p_4));
        expect_false!(
            ver_as_arr_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"ver_as_arr_ptr->IsValid()",
            70
        );
        // Wrong type of "sources" entry.
        let mut sources_as_str: [i8; 186] = const {
            rt::chars(b"{\"version\":3,\"sources\":\"./test.h,main.cpp\",\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let sources_as_str_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, sources_as_str.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p_5 = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p_5.construct(v8_isolate, sources_as_str_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, sources_as_str_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p_5));
        expect_false!(
            sources_as_str_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"sources_as_str_ptr->IsValid()",
            82
        );
        // Invalid "mappings" entry.
        let mut wrong_mappings: [i8; 191] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/&BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let wrong_mappings_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, wrong_mappings.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p_6 = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p_6.construct(v8_isolate, wrong_mappings_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, wrong_mappings_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p_6));
        expect_false_2!(
            wrong_mappings_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"wrong_mappings_ptr->IsValid()",
            94
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmModuleSourceMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidSourceMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 21)).0), get_type_id_wasm_module_source_map_test(), SuiteApiResolver::<WasmModuleSourceMapTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 21), SuiteApiResolver::<WasmModuleSourceMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 21), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmModuleSourceMapTestInvalidSourceMapTest>(TestFactoryImpl::<WasmModuleSourceMapTestInvalidSourceMapTest>::new_wasm_module_source_map_test_invalid_source_map_test())).0).release().cast())
    };
}

impl WasmModuleSourceMapTestInvalidSourceMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmModuleSourceMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_MODULE_SOURCE_MAP_TEST_INVALID_SOURCE_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmModuleSourceMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestInvalidSourceMapTestVtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTestInvalidSourceMapTest),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTestInvalidSourceMapTest),
    pub set_up: unsafe fn(*mut WasmModuleSourceMapTestInvalidSourceMapTest),
    pub tear_down: unsafe fn(*mut WasmModuleSourceMapTestInvalidSourceMapTest),
    pub test_body: unsafe fn(*mut WasmModuleSourceMapTestInvalidSourceMapTest),
    pub setup: unsafe fn(*mut WasmModuleSourceMapTestInvalidSourceMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MODULE_SOURCE_MAP_TEST_INVALID_SOURCE_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTestInvalidSourceMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmModuleSourceMapTestInvalidSourceMapTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestHasSourceTest {
    pub base: WasmModuleSourceMapTest,
}

rt::derives!(WasmModuleSourceMapTestHasSourceTest, base: WasmModuleSourceMapTest);

impl WasmModuleSourceMapTestHasSourceTest {
    pub unsafe fn test_body(&self) {
        let mut src_map: [i8; 190] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let i_isolate = InternalTestWithIsolate::isolate(self);
        let v8_isolate = i_isolate.cast::<Isolate>();
        let src_map_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, src_map.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p.construct(v8_isolate, src_map_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, src_map_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p));
        expect_true!(
            src_map_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->IsValid()",
            109
        );
        expect_false!(
            src_map_ptr.has_source(0x387, 0x3AF),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x387, 0x3AF)",
            111
        );
        expect_false!(
            src_map_ptr.has_source(0x3B0, 0x3B5),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x3B0, 0x3B5)",
            112
        );
        expect_false!(
            src_map_ptr.has_source(0x3B6, 0x3BC),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x3B6, 0x3BC)",
            113
        );
        expect_false!(
            src_map_ptr.has_source(0x3BD, 0x3C7),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x3BD, 0x3C7)",
            114
        );
        expect_false!(
            src_map_ptr.has_source(0x3C8, 0x3DA),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x3C8, 0x3DA)",
            115
        );
        expect_true!(
            src_map_ptr.has_source(0x3DB, 0x414),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x3DB, 0x414)",
            116
        );
        expect_true!(
            src_map_ptr.has_source(0x415, 0x44E),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x415, 0x44E)",
            117
        );
        expect_true!(
            src_map_ptr.has_source(0x450, 0x4DC),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x450, 0x4DC)",
            118
        );
        expect_true!(
            src_map_ptr.has_source(0x4DE, 0x5F1),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x4DE, 0x5F1)",
            119
        );
        expect_false!(
            src_map_ptr.has_source(0x5F3, 0x437A),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5F3, 0x437A)",
            120
        );
        expect_false!(
            src_map_ptr.has_source(0x437C, 0x5507),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x437C, 0x5507)",
            121
        );
        expect_false!(
            src_map_ptr.has_source(0x5508, 0x5557),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5508, 0x5557)",
            122
        );
        expect_false!(
            src_map_ptr.has_source(0x5559, 0x5609),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5559, 0x5609)",
            123
        );
        expect_false!(
            src_map_ptr.has_source(0x560A, 0x563D),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x560A, 0x563D)",
            124
        );
        expect_false!(
            src_map_ptr.has_source(0x563E, 0x564A),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x563E, 0x564A)",
            125
        );
        expect_false!(
            src_map_ptr.has_source(0x564B, 0x5656),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x564B, 0x5656)",
            126
        );
        expect_false!(
            src_map_ptr.has_source(0x5658, 0x5713),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5658, 0x5713)",
            127
        );
        expect_false!(
            src_map_ptr.has_source(0x5715, 0x59B0),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5715, 0x59B0)",
            128
        );
        expect_false!(
            src_map_ptr.has_source(0x59B1, 0x59BC),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x59B1, 0x59BC)",
            129
        );
        expect_false!(
            src_map_ptr.has_source(0x59BD, 0x59C6),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x59BD, 0x59C6)",
            130
        );
        expect_false!(
            src_map_ptr.has_source(0x59C7, 0x59D8),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x59C7, 0x59D8)",
            131
        );
        expect_false!(
            src_map_ptr.has_source(0x59D9, 0x59E7),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x59D9, 0x59E7)",
            132
        );
        expect_false!(
            src_map_ptr.has_source(0x59E9, 0x5B50),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x59E9, 0x5B50)",
            133
        );
        expect_false!(
            src_map_ptr.has_source(0x5B52, 0x5C53),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5B52, 0x5C53)",
            134
        );
        expect_false!(
            src_map_ptr.has_source(0x5C54, 0x5C57),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5C54, 0x5C57)",
            135
        );
        expect_false!(
            src_map_ptr.has_source(0x5C59, 0x5EBD),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5C59, 0x5EBD)",
            136
        );
        expect_false!(
            src_map_ptr.has_source(0x5EBF, 0x6030),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x5EBF, 0x6030)",
            137
        );
        expect_false!(
            src_map_ptr.has_source(0x6031, 0x608D),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x6031, 0x608D)",
            138
        );
        expect_false!(
            src_map_ptr.has_source(0x608E, 0x609E),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x608E, 0x609E)",
            139
        );
        expect_false!(
            src_map_ptr.has_source(0x609F, 0x60B3),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x609F, 0x60B3)",
            140
        );
        expect_false_2!(
            src_map_ptr.has_source(0x60B4, 0x60BD),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasSource(0x60B4, 0x60BD)",
            141
        );
    }
}

pub static WASM_MODULE_SOURCE_MAP_TEST_HAS_SOURCE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_module_source_map_test_has_source_test_test_info() {
    *WASM_MODULE_SOURCE_MAP_TEST_HAS_SOURCE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmModuleSourceMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HasSource".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_wasm_module_source_map_test(), SuiteApiResolver::<WasmModuleSourceMapTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 97), SuiteApiResolver::<WasmModuleSourceMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmModuleSourceMapTestHasSourceTest>(TestFactoryImpl::<WasmModuleSourceMapTestHasSourceTest>::new_wasm_module_source_map_test_has_source_test())).0).release().cast())
    };
}

impl WasmModuleSourceMapTestHasSourceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmModuleSourceMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_MODULE_SOURCE_MAP_TEST_HAS_SOURCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmModuleSourceMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestHasSourceTestVtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTestHasSourceTest),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTestHasSourceTest),
    pub set_up: unsafe fn(*mut WasmModuleSourceMapTestHasSourceTest),
    pub tear_down: unsafe fn(*mut WasmModuleSourceMapTestHasSourceTest),
    pub test_body: unsafe fn(*mut WasmModuleSourceMapTestHasSourceTest),
    pub setup: unsafe fn(*mut WasmModuleSourceMapTestHasSourceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MODULE_SOURCE_MAP_TEST_HAS_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTestHasSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmModuleSourceMapTestHasSourceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestHasValidEntryTest {
    pub base: WasmModuleSourceMapTest,
}

rt::derives!(WasmModuleSourceMapTestHasValidEntryTest, base: WasmModuleSourceMapTest);

impl WasmModuleSourceMapTestHasValidEntryTest {
    pub unsafe fn test_body(&self) {
        let mut src_map: [i8; 190] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let i_isolate = InternalTestWithIsolate::isolate(self);
        let v8_isolate = i_isolate.cast::<Isolate>();
        let src_map_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, src_map.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p.construct(v8_isolate, src_map_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, src_map_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p));
        expect_true!(
            src_map_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->IsValid()",
            156
        );
        expect_false!(
            src_map_ptr.has_valid_entry(0x450, 0x467),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x450, 0x467)",
            158
        );
        expect_false!(
            src_map_ptr.has_valid_entry(0x450, 0x450),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x450, 0x450)",
            159
        );
        expect_true!(
            src_map_ptr.has_valid_entry(0x450, 0x47A),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x450, 0x47A)",
            160
        );
        expect_true!(
            src_map_ptr.has_valid_entry(0x450, 0x4A9),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x450, 0x4A9)",
            161
        );
        expect_false!(
            src_map_ptr.has_valid_entry(0x4DE, 0x4F5),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x4F5)",
            162
        );
        expect_true!(
            src_map_ptr.has_valid_entry(0x4DE, 0x541),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x541)",
            163
        );
        expect_true!(
            src_map_ptr.has_valid_entry(0x4DE, 0x57D),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x57D)",
            164
        );
        expect_true!(
            src_map_ptr.has_valid_entry(0x4DE, 0x5B7),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x5B7)",
            165
        );
        expect_false!(
            src_map_ptr.has_valid_entry(0x4DE, 0x4DE),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x4DE)",
            166
        );
        expect_true!(
            src_map_ptr.has_valid_entry(0x4DE, 0x500),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x500)",
            167
        );
        expect_true!(
            src_map_ptr.has_valid_entry(0x4DE, 0x521),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x521)",
            168
        );
        expect_true!(
            src_map_ptr.has_valid_entry(0x4DE, 0x560),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x560)",
            169
        );
        expect_true_2!(
            src_map_ptr.has_valid_entry(0x4DE, 0x597),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->HasValidEntry(0x4DE, 0x597)",
            170
        );
    }
}

pub static WASM_MODULE_SOURCE_MAP_TEST_HAS_VALID_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_module_source_map_test_has_valid_entry_test_test_info() {
    *WASM_MODULE_SOURCE_MAP_TEST_HAS_VALID_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmModuleSourceMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"HasValidEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 144)).0), get_type_id_wasm_module_source_map_test(), SuiteApiResolver::<WasmModuleSourceMapTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 144), SuiteApiResolver::<WasmModuleSourceMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 144), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmModuleSourceMapTestHasValidEntryTest>(TestFactoryImpl::<WasmModuleSourceMapTestHasValidEntryTest>::new_wasm_module_source_map_test_has_valid_entry_test())).0).release().cast())
    };
}

impl WasmModuleSourceMapTestHasValidEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmModuleSourceMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_MODULE_SOURCE_MAP_TEST_HAS_VALID_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmModuleSourceMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestHasValidEntryTestVtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTestHasValidEntryTest),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTestHasValidEntryTest),
    pub set_up: unsafe fn(*mut WasmModuleSourceMapTestHasValidEntryTest),
    pub tear_down: unsafe fn(*mut WasmModuleSourceMapTestHasValidEntryTest),
    pub test_body: unsafe fn(*mut WasmModuleSourceMapTestHasValidEntryTest),
    pub setup: unsafe fn(*mut WasmModuleSourceMapTestHasValidEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MODULE_SOURCE_MAP_TEST_HAS_VALID_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTestHasValidEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmModuleSourceMapTestHasValidEntryTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestGetFilenameTest {
    pub base: WasmModuleSourceMapTest,
}

rt::derives!(WasmModuleSourceMapTestGetFilenameTest, base: WasmModuleSourceMapTest);

impl WasmModuleSourceMapTestGetFilenameTest {
    pub unsafe fn test_body(&self) {
        let mut src_map: [i8; 190] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let i_isolate = InternalTestWithIsolate::isolate(self);
        let v8_isolate = i_isolate.cast::<Isolate>();
        let src_map_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, src_map.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p.construct(v8_isolate, src_map_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, src_map_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p));
        expect_true!(
            src_map_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->IsValid()",
            185
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                src_map_ptr.get_filename(t.p(), 0x47A);
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"./test.h\"".p(),
                    c"src_map_ptr->GetFilename(0x47A).c_str()".p(),
                    c"./test.h".p(),
                    t.live().c_str(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                        187,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                src_map_ptr.get_filename(t.p(), 0x4A9);
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"./test.h\"".p(),
                    c"src_map_ptr->GetFilename(0x4A9).c_str()".p(),
                    c"./test.h".p(),
                    t.live().c_str(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                        188,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                src_map_ptr.get_filename(t.p(), 0x500);
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"main.cpp\"".p(),
                    c"src_map_ptr->GetFilename(0x500).c_str()".p(),
                    c"main.cpp".p(),
                    t.live().c_str(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                        189,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                src_map_ptr.get_filename(t.p(), 0x521);
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"main.cpp\"".p(),
                    c"src_map_ptr->GetFilename(0x521).c_str()".p(),
                    c"main.cpp".p(),
                    t.live().c_str(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                        190,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                src_map_ptr.get_filename(t.p(), 0x541);
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"main.cpp\"".p(),
                    c"src_map_ptr->GetFilename(0x541).c_str()".p(),
                    c"main.cpp".p(),
                    t.live().c_str(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                        191,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                src_map_ptr.get_filename(t.p(), 0x560);
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"main.cpp\"".p(),
                    c"src_map_ptr->GetFilename(0x560).c_str()".p(),
                    c"main.cpp".p(),
                    t.live().c_str(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                        192,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                src_map_ptr.get_filename(t.p(), 0x57D);
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"main.cpp\"".p(),
                    c"src_map_ptr->GetFilename(0x57D).c_str()".p(),
                    c"main.cpp".p(),
                    t.live().c_str(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                        193,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                src_map_ptr.get_filename(t.p(), 0x597);
                cmp_helper_streq(
                    gtest_ar.p(),
                    c"\"main.cpp\"".p(),
                    c"src_map_ptr->GetFilename(0x597).c_str()".p(),
                    c"main.cpp".p(),
                    t.live().c_str(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                        194,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            src_map_ptr.get_filename(t.p(), 0x5B7);
            cmp_helper_streq(
                gtest_ar.p(),
                c"\"main.cpp\"".p(),
                c"src_map_ptr->GetFilename(0x5B7).c_str()".p(),
                c"main.cpp".p(),
                t.live().c_str(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(),
                    195,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static WASM_MODULE_SOURCE_MAP_TEST_GET_FILENAME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_module_source_map_test_get_filename_test_test_info() {
    *WASM_MODULE_SOURCE_MAP_TEST_GET_FILENAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmModuleSourceMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetFilename".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 173)).0), get_type_id_wasm_module_source_map_test(), SuiteApiResolver::<WasmModuleSourceMapTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 173), SuiteApiResolver::<WasmModuleSourceMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 173), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmModuleSourceMapTestGetFilenameTest>(TestFactoryImpl::<WasmModuleSourceMapTestGetFilenameTest>::new_wasm_module_source_map_test_get_filename_test())).0).release().cast())
    };
}

impl WasmModuleSourceMapTestGetFilenameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmModuleSourceMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_MODULE_SOURCE_MAP_TEST_GET_FILENAME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmModuleSourceMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestGetFilenameTestVtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTestGetFilenameTest),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTestGetFilenameTest),
    pub set_up: unsafe fn(*mut WasmModuleSourceMapTestGetFilenameTest),
    pub tear_down: unsafe fn(*mut WasmModuleSourceMapTestGetFilenameTest),
    pub test_body: unsafe fn(*mut WasmModuleSourceMapTestGetFilenameTest),
    pub setup: unsafe fn(*mut WasmModuleSourceMapTestGetFilenameTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MODULE_SOURCE_MAP_TEST_GET_FILENAME_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTestGetFilenameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmModuleSourceMapTestGetFilenameTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestSourceLineTest {
    pub base: WasmModuleSourceMapTest,
}

rt::derives!(WasmModuleSourceMapTestSourceLineTest, base: WasmModuleSourceMapTest);

impl WasmModuleSourceMapTestSourceLineTest {
    pub unsafe fn test_body(&self) {
        let mut src_map: [i8; 190] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let i_isolate = InternalTestWithIsolate::isolate(self);
        let v8_isolate = i_isolate.cast::<Isolate>();
        let src_map_str =
            Ptr::to(&mut String::new_from_utf8(v8_isolate, src_map.p().cast(), NewStringType::Normal, -1))
                .to_local_checked();
        let p = rt::operator_new(size_of::<WasmModuleSourceMap>()).cast::<WasmModuleSourceMap>();
        p.construct(v8_isolate, src_map_str);
        rt::scoped!(unique_ptr<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>, src_map_ptr = unique_ptr::<WasmModuleSourceMap, default_delete<WasmModuleSourceMap>>::with_ptr(p));
        expect_true!(
            src_map_ptr.is_valid(),
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            c"src_map_ptr->IsValid()",
            210
        );
        expect_eq!(
            Ptr::to(&mut 13),
            Ptr::to(&mut src_map_ptr.get_source_line(0x47A)),
            usize,
            usize,
            c"13ul",
            c"src_map_ptr->GetSourceLine(0x47A)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            212
        );
        expect_eq!(
            Ptr::to(&mut 14),
            Ptr::to(&mut src_map_ptr.get_source_line(0x4A9)),
            usize,
            usize,
            c"14ul",
            c"src_map_ptr->GetSourceLine(0x4A9)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            213
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut src_map_ptr.get_source_line(0x500)),
            usize,
            usize,
            c"5ul",
            c"src_map_ptr->GetSourceLine(0x500)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            214
        );
        expect_eq!(
            Ptr::to(&mut 7),
            Ptr::to(&mut src_map_ptr.get_source_line(0x521)),
            usize,
            usize,
            c"7ul",
            c"src_map_ptr->GetSourceLine(0x521)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            215
        );
        expect_eq!(
            Ptr::to(&mut 8),
            Ptr::to(&mut src_map_ptr.get_source_line(0x541)),
            usize,
            usize,
            c"8ul",
            c"src_map_ptr->GetSourceLine(0x541)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            216
        );
        expect_eq!(
            Ptr::to(&mut 11),
            Ptr::to(&mut src_map_ptr.get_source_line(0x560)),
            usize,
            usize,
            c"11ul",
            c"src_map_ptr->GetSourceLine(0x560)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            217
        );
        expect_eq!(
            Ptr::to(&mut 12),
            Ptr::to(&mut src_map_ptr.get_source_line(0x57D)),
            usize,
            usize,
            c"12ul",
            c"src_map_ptr->GetSourceLine(0x57D)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            218
        );
        expect_eq!(
            Ptr::to(&mut 15),
            Ptr::to(&mut src_map_ptr.get_source_line(0x597)),
            usize,
            usize,
            c"15ul",
            c"src_map_ptr->GetSourceLine(0x597)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            219
        );
        expect_eq_2!(
            Ptr::to(&mut 16),
            Ptr::to(&mut src_map_ptr.get_source_line(0x5B7)),
            usize,
            usize,
            c"16ul",
            c"src_map_ptr->GetSourceLine(0x5B7)",
            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc",
            220
        );
    }
}

pub static WASM_MODULE_SOURCE_MAP_TEST_SOURCE_LINE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_wasm_module_source_map_test_source_line_test_test_info() {
    *WASM_MODULE_SOURCE_MAP_TEST_SOURCE_LINE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmModuleSourceMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SourceLine".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 198)).0), get_type_id_wasm_module_source_map_test(), SuiteApiResolver::<WasmModuleSourceMapTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 198), SuiteApiResolver::<WasmModuleSourceMapTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".p(), 198), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmModuleSourceMapTestSourceLineTest>(TestFactoryImpl::<WasmModuleSourceMapTestSourceLineTest>::new_wasm_module_source_map_test_source_line_test())).0).release().cast())
    };
}

impl WasmModuleSourceMapTestSourceLineTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmModuleSourceMapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WASM_MODULE_SOURCE_MAP_TEST_SOURCE_LINE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmModuleSourceMapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTestSourceLineTestVtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTestSourceLineTest),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTestSourceLineTest),
    pub set_up: unsafe fn(*mut WasmModuleSourceMapTestSourceLineTest),
    pub tear_down: unsafe fn(*mut WasmModuleSourceMapTestSourceLineTest),
    pub test_body: unsafe fn(*mut WasmModuleSourceMapTestSourceLineTest),
    pub setup: unsafe fn(*mut WasmModuleSourceMapTestSourceLineTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_MODULE_SOURCE_MAP_TEST_SOURCE_LINE_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTestSourceLineTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmModuleSourceMapTestSourceLineTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
