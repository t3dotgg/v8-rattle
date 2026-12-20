// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-module-sourcemap-unittest.cc

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1fd0_a1fd0, make_unique_T_712, unique_ptr_1e2c, unique_ptr_3c9a, unique_ptr_549b, unique_ptr_6588,
    unique_ptr_WasmModuleSourceMap,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::wasm::wasm_module_sourcemap::WasmModuleSourceMap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmModuleSourceMapTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    CmpHelperSTREQ, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_vtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTest),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTest),
    pub SetUp: unsafe fn(*mut WasmModuleSourceMapTest),
    pub TearDown: unsafe fn(*mut WasmModuleSourceMapTest),
    pub TestBody: unsafe fn(*mut WasmModuleSourceMapTest),
    pub Setup: unsafe fn(*mut WasmModuleSourceMapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmModuleSourceMapTest_VTABLE: rt::Const<(rt::VTable<WasmModuleSourceMapTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmModuleSourceMapTest_vtable {
            destroy: WasmModuleSourceMapTest::dtor,
            delete: |p0| unsafe {
                WasmModuleSourceMapTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmModuleSourceMapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const WasmModuleSourceMapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_InvalidSourceMap_Test {
    pub base: WasmModuleSourceMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_InvalidSourceMap_Test_vtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTest_InvalidSourceMap_Test),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTest_InvalidSourceMap_Test),
    pub SetUp: unsafe fn(*mut WasmModuleSourceMapTest_InvalidSourceMap_Test),
    pub TearDown: unsafe fn(*mut WasmModuleSourceMapTest_InvalidSourceMap_Test),
    pub TestBody: unsafe fn(*mut WasmModuleSourceMapTest_InvalidSourceMap_Test),
    pub Setup: unsafe fn(*mut WasmModuleSourceMapTest_InvalidSourceMap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmModuleSourceMapTest_InvalidSourceMap_Test_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTest_InvalidSourceMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmModuleSourceMapTest_InvalidSourceMap_Test_vtable {
        destroy: WasmModuleSourceMapTest_InvalidSourceMap_Test::dtor,
        delete: |p0| unsafe {
            WasmModuleSourceMapTest_InvalidSourceMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmModuleSourceMapTest_InvalidSourceMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmModuleSourceMapTest_InvalidSourceMap_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let i_isolate = WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<TestWithIsolate>,
        );
        let v8_isolate = i_isolate as *mut Isolate;
        // Incomplete source map without "sources" entry.
        let mut incomplete_src_map: [i8; 156] = const {
            rt::chars(b"{\"version\":3,\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let incomplete_src_map_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut incomplete_src_map as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_1 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_1, v8_isolate, incomplete_src_map_str);
        let mut incomplete_src_map_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_1);
        let _incomplete_src_map_ptr = rt::guard(&raw mut incomplete_src_map_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(
                    incomplete_src_map_ptr.op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        34,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"incomplete_src_map_ptr->IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        // Miswrite key "mappings" as "mapping".
        let mut wrong_key: [i8; 189] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mapping\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let wrong_key_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut wrong_key as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_6 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_6, v8_isolate, wrong_key_str);
        let mut wrong_key_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_6);
        let _wrong_key_ptr = rt::guard(&raw mut wrong_key_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(wrong_key_ptr.op_arrow())),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wrong_key_ptr->IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Wrong version number.
        let mut wrong_ver: [i8; 190] = const {
            rt::chars(b"{\"version\":2,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let wrong_ver_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut wrong_ver as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_11 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_11, v8_isolate, wrong_ver_str);
        let mut wrong_ver_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_11);
        let _wrong_ver_ptr = rt::guard(&raw mut wrong_ver_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(wrong_ver_ptr.op_arrow())),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wrong_ver_ptr->IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        // Wrong type of "version" entry.
        let mut ver_as_arr: [i8; 192] = const {
            rt::chars(b"{\"version\":[3],\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let ver_as_arr_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut ver_as_arr as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_16 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_16, v8_isolate, ver_as_arr_str);
        let mut ver_as_arr_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_16);
        let _ver_as_arr_ptr = rt::guard(&raw mut ver_as_arr_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(ver_as_arr_ptr.op_arrow())),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ver_as_arr_ptr->IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        // Wrong type of "sources" entry.
        let mut sources_as_str: [i8; 186] = const {
            rt::chars(b"{\"version\":3,\"sources\":\"./test.h,main.cpp\",\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let sources_as_str_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut sources_as_str as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_21 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_21, v8_isolate, sources_as_str_str);
        let mut sources_as_str_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_21);
        let _sources_as_str_ptr = rt::guard(&raw mut sources_as_str_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(
                    sources_as_str_ptr.op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"sources_as_str_ptr->IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // Invalid "mappings" entry.
        let mut wrong_mappings: [i8; 191] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/&BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let wrong_mappings_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut wrong_mappings as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_26 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_26, v8_isolate, wrong_mappings_str);
        let mut wrong_mappings_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_26);
        let _wrong_mappings_ptr = rt::guard(&raw mut wrong_mappings_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(
                    wrong_mappings_ptr.op_arrow(),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        94,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wrong_mappings_ptr->IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmModuleSourceMapTest::ctor(this as *mut WasmModuleSourceMapTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmModuleSourceMapTest_InvalidSourceMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmModuleSourceMapTest_InvalidSourceMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmModuleSourceMapTest_InvalidSourceMap_Test_test_info_() {
    *WasmModuleSourceMapTest_InvalidSourceMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1e2c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmModuleSourceMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidSourceMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            GetTypeId_WasmModuleSourceMapTest(),
            SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_1e2c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmModuleSourceMapTest_InvalidSourceMap_Test>>(
                    TestFactoryImpl::<WasmModuleSourceMapTest_InvalidSourceMap_Test>::internal_new_ade1c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmModuleSourceMapTest_InvalidSourceMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmModuleSourceMapTest::dtor(this as *mut WasmModuleSourceMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_HasSource_Test {
    pub base: WasmModuleSourceMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_HasSource_Test_vtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTest_HasSource_Test),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTest_HasSource_Test),
    pub SetUp: unsafe fn(*mut WasmModuleSourceMapTest_HasSource_Test),
    pub TearDown: unsafe fn(*mut WasmModuleSourceMapTest_HasSource_Test),
    pub TestBody: unsafe fn(*mut WasmModuleSourceMapTest_HasSource_Test),
    pub Setup: unsafe fn(*mut WasmModuleSourceMapTest_HasSource_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmModuleSourceMapTest_HasSource_Test_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTest_HasSource_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmModuleSourceMapTest_HasSource_Test_vtable {
        destroy: WasmModuleSourceMapTest_HasSource_Test::dtor,
        delete: |p0| unsafe {
            WasmModuleSourceMapTest_HasSource_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmModuleSourceMapTest_HasSource_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmModuleSourceMapTest_HasSource_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut src_map: [i8; 190] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let i_isolate = WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<TestWithIsolate>,
        );
        let v8_isolate = i_isolate as *mut Isolate;
        let src_map_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut src_map as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_1 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_1, v8_isolate, src_map_str);
        let mut src_map_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_1);
        let _src_map_ptr = rt::guard(&raw mut src_map_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(src_map_ptr.op_arrow())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x387,
                    0x3AF,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x387, 0x3AF)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x3B0,
                    0x3B5,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x3B0, 0x3B5)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x3B6,
                    0x3BC,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        113,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x3B6, 0x3BC)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x3BD,
                    0x3C7,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x3BD, 0x3C7)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x3C8,
                    0x3DA,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x3C8, 0x3DA)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x3DB,
                    0x414,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x3DB, 0x414)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x415,
                    0x44E,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x415, 0x44E)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x450,
                    0x4DC,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        118,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x450, 0x4DC)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x5F1,
                )),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x4DE, 0x5F1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5F3,
                    0x437A,
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5F3, 0x437A)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x437C,
                    0x5507,
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, basic_string<i8>);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x437C, 0x5507)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5508,
                    0x5557,
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5508, 0x5557)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5559,
                    0x5609,
                )),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5559, 0x5609)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x560A,
                    0x563D,
                )),
                expected_result: false,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_61, basic_string<i8>);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        124,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_61.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x560A, 0x563D)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_61.live()
                        }),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x563E,
                    0x564A,
                )),
                expected_result: false,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_65, basic_string<i8>);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_65.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x563E, 0x564A)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_65.live()
                        }),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x564B,
                    0x5656,
                )),
                expected_result: false,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_66, Message);
                    rt::temp!(t_69, basic_string<i8>);
                    rt::temp!(t_68, AssertHelper);
                    Message::ctor(t_66.p());
                    let a_67 = t_66.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        126,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_69.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x564B, 0x5656)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_69.live()
                        }),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5658,
                    0x5713,
                )),
                expected_result: false,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_73, basic_string<i8>);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_73.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5658, 0x5713)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_73.live()
                        }),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5715,
                    0x59B0,
                )),
                expected_result: false,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_77, basic_string<i8>);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_77.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5715, 0x59B0)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_77.live()
                        }),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x59B1,
                    0x59BC,
                )),
                expected_result: false,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_78, Message);
                    rt::temp!(t_81, basic_string<i8>);
                    rt::temp!(t_80, AssertHelper);
                    Message::ctor(t_78.p());
                    let a_79 = t_78.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_80.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_81.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x59B1, 0x59BC)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_81.live()
                        }),
                    );
                    AssertHelper::op_assign(t_80.live(), a_79);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x59BD,
                    0x59C6,
                )),
                expected_result: false,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_85, basic_string<i8>);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_85.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x59BD, 0x59C6)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_85.live()
                        }),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x59C7,
                    0x59D8,
                )),
                expected_result: false,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_86, Message);
                    rt::temp!(t_89, basic_string<i8>);
                    rt::temp!(t_88, AssertHelper);
                    Message::ctor(t_86.p());
                    let a_87 = t_86.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_89.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x59C7, 0x59D8)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_89.live()
                        }),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x59D9,
                    0x59E7,
                )),
                expected_result: false,
            };
            let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_93, basic_string<i8>);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_93.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x59D9, 0x59E7)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_93.live()
                        }),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x59E9,
                    0x5B50,
                )),
                expected_result: false,
            };
            let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_97, basic_string<i8>);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        133,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_97.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x59E9, 0x5B50)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_97.live()
                        }),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5B52,
                    0x5C53,
                )),
                expected_result: false,
            };
            let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_98, Message);
                    rt::temp!(t_101, basic_string<i8>);
                    rt::temp!(t_100, AssertHelper);
                    Message::ctor(t_98.p());
                    let a_99 = t_98.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_100.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_101.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5B52, 0x5C53)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_101.live()
                        }),
                    );
                    AssertHelper::op_assign(t_100.live(), a_99);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5C54,
                    0x5C57,
                )),
                expected_result: false,
            };
            let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_102, Message);
                    rt::temp!(t_105, basic_string<i8>);
                    rt::temp!(t_104, AssertHelper);
                    Message::ctor(t_102.p());
                    let a_103 = t_102.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_104.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_105.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5C54, 0x5C57)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_105.live()
                        }),
                    );
                    AssertHelper::op_assign(t_104.live(), a_103);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5C59,
                    0x5EBD,
                )),
                expected_result: false,
            };
            let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_109, basic_string<i8>);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_109.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5C59, 0x5EBD)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_109.live()
                        }),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x5EBF,
                    0x6030,
                )),
                expected_result: false,
            };
            let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_113, basic_string<i8>);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_113.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x5EBF, 0x6030)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_113.live()
                        }),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x6031,
                    0x608D,
                )),
                expected_result: false,
            };
            let _gtest_are__29 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_114, Message);
                    rt::temp!(t_117, basic_string<i8>);
                    rt::temp!(t_116, AssertHelper);
                    Message::ctor(t_114.p());
                    let a_115 = t_114.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_116.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_117.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x6031, 0x608D)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_117.live()
                        }),
                    );
                    AssertHelper::op_assign(t_116.live(), a_115);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x608E,
                    0x609E,
                )),
                expected_result: false,
            };
            let _gtest_are__30 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_121, basic_string<i8>);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_121.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x608E, 0x609E)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_121.live()
                        }),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x609F,
                    0x60B3,
                )),
                expected_result: false,
            };
            let _gtest_are__31 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_122, Message);
                    rt::temp!(t_125, basic_string<i8>);
                    rt::temp!(t_124, AssertHelper);
                    Message::ctor(t_122.p());
                    let a_123 = t_122.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_124.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_125.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x609F, 0x60B3)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_125.live()
                        }),
                    );
                    AssertHelper::op_assign(t_124.live(), a_123);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasSource(
                    src_map_ptr.op_arrow(),
                    0x60B4,
                    0x60BD,
                )),
                expected_result: false,
            };
            let _gtest_are__32 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_126, Message);
                    rt::temp!(t_129, basic_string<i8>);
                    rt::temp!(t_128, AssertHelper);
                    Message::ctor(t_126.p());
                    let a_127 = t_126.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_128.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_129.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasSource(0x60B4, 0x60BD)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_129.live()
                        }),
                    );
                    AssertHelper::op_assign(t_128.live(), a_127);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmModuleSourceMapTest::ctor(this as *mut WasmModuleSourceMapTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmModuleSourceMapTest_HasSource_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmModuleSourceMapTest_HasSource_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmModuleSourceMapTest_HasSource_Test_test_info_() {
    *WasmModuleSourceMapTest_HasSource_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_549b);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmModuleSourceMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"HasSource".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        97,
                    );
                    t_2.live()
                },
                GetTypeId_WasmModuleSourceMapTest(),
                SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                    97,
                ),
                SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                    97,
                ),
                unique_ptr_549b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmModuleSourceMapTest_HasSource_Test>>(
                        TestFactoryImpl::<WasmModuleSourceMapTest_HasSource_Test>::internal_new_7c23e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmModuleSourceMapTest_HasSource_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmModuleSourceMapTest::dtor(this as *mut WasmModuleSourceMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_HasValidEntry_Test {
    pub base: WasmModuleSourceMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_HasValidEntry_Test_vtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTest_HasValidEntry_Test),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTest_HasValidEntry_Test),
    pub SetUp: unsafe fn(*mut WasmModuleSourceMapTest_HasValidEntry_Test),
    pub TearDown: unsafe fn(*mut WasmModuleSourceMapTest_HasValidEntry_Test),
    pub TestBody: unsafe fn(*mut WasmModuleSourceMapTest_HasValidEntry_Test),
    pub Setup: unsafe fn(*mut WasmModuleSourceMapTest_HasValidEntry_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmModuleSourceMapTest_HasValidEntry_Test_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTest_HasValidEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmModuleSourceMapTest_HasValidEntry_Test_vtable {
        destroy: WasmModuleSourceMapTest_HasValidEntry_Test::dtor,
        delete: |p0| unsafe {
            WasmModuleSourceMapTest_HasValidEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmModuleSourceMapTest_HasValidEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmModuleSourceMapTest_HasValidEntry_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut src_map: [i8; 190] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let i_isolate = WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<TestWithIsolate>,
        );
        let v8_isolate = i_isolate as *mut Isolate;
        let src_map_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut src_map as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_1 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_1, v8_isolate, src_map_str);
        let mut src_map_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_1);
        let _src_map_ptr = rt::guard(&raw mut src_map_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(src_map_ptr.op_arrow())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        156,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x450,
                    0x467,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        158,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x450, 0x467)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x450,
                    0x450,
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        159,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x450, 0x450)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x450,
                    0x47A,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x450, 0x47A)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x450,
                    0x4A9,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        161,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x450, 0x4A9)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x4F5,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x4F5)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x541,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        163,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x541)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x57D,
                )),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x57D)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x5B7,
                )),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        165,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x5B7)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x4DE,
                )),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        166,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x4DE)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x500,
                )),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        167,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x500)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x521,
                )),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, basic_string<i8>);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        168,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x521)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x560,
                )),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_50, Message);
                    rt::temp!(t_53, basic_string<i8>);
                    rt::temp!(t_52, AssertHelper);
                    Message::ctor(t_50.p());
                    let a_51 = t_50.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_52.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        169,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_53.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x560)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_53.live()
                        }),
                    );
                    AssertHelper::op_assign(t_52.live(), a_51);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::HasValidEntry(
                    src_map_ptr.op_arrow(),
                    0x4DE,
                    0x597,
                )),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->HasValidEntry(0x4DE, 0x597)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmModuleSourceMapTest::ctor(this as *mut WasmModuleSourceMapTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmModuleSourceMapTest_HasValidEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmModuleSourceMapTest_HasValidEntry_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmModuleSourceMapTest_HasValidEntry_Test_test_info_() {
    *WasmModuleSourceMapTest_HasValidEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6588);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmModuleSourceMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HasValidEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            GetTypeId_WasmModuleSourceMapTest(),
            SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_6588::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmModuleSourceMapTest_HasValidEntry_Test>>(
                    TestFactoryImpl::<WasmModuleSourceMapTest_HasValidEntry_Test>::internal_new_619cd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmModuleSourceMapTest_HasValidEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmModuleSourceMapTest::dtor(this as *mut WasmModuleSourceMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_GetFilename_Test {
    pub base: WasmModuleSourceMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_GetFilename_Test_vtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTest_GetFilename_Test),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTest_GetFilename_Test),
    pub SetUp: unsafe fn(*mut WasmModuleSourceMapTest_GetFilename_Test),
    pub TearDown: unsafe fn(*mut WasmModuleSourceMapTest_GetFilename_Test),
    pub TestBody: unsafe fn(*mut WasmModuleSourceMapTest_GetFilename_Test),
    pub Setup: unsafe fn(*mut WasmModuleSourceMapTest_GetFilename_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmModuleSourceMapTest_GetFilename_Test_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTest_GetFilename_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmModuleSourceMapTest_GetFilename_Test_vtable {
        destroy: WasmModuleSourceMapTest_GetFilename_Test::dtor,
        delete: |p0| unsafe {
            WasmModuleSourceMapTest_GetFilename_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmModuleSourceMapTest_GetFilename_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmModuleSourceMapTest_GetFilename_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut src_map: [i8; 190] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let i_isolate = WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<TestWithIsolate>,
        );
        let v8_isolate = i_isolate as *mut Isolate;
        let src_map_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut src_map as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_1 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_1, v8_isolate, src_map_str);
        let mut src_map_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_1);
        let _src_map_ptr = rt::guard(&raw mut src_map_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(src_map_ptr.op_arrow())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_6, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"./test.h\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x47A).c_str()".as_ptr(),
                    c"./test.h".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_6.p(), src_map_ptr.op_arrow(), 0x47A);
                        t_6.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_10, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"./test.h\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x4A9).c_str()".as_ptr(),
                    c"./test.h".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_10.p(), src_map_ptr.op_arrow(), 0x4A9);
                        t_10.live()
                    }),
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_14, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"main.cpp\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x500).c_str()".as_ptr(),
                    c"main.cpp".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_14.p(), src_map_ptr.op_arrow(), 0x500);
                        t_14.live()
                    }),
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_18, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"main.cpp\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x521).c_str()".as_ptr(),
                    c"main.cpp".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_18.p(), src_map_ptr.op_arrow(), 0x521);
                        t_18.live()
                    }),
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_22, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"main.cpp\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x541).c_str()".as_ptr(),
                    c"main.cpp".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_22.p(), src_map_ptr.op_arrow(), 0x541);
                        t_22.live()
                    }),
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_26, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"main.cpp\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x560).c_str()".as_ptr(),
                    c"main.cpp".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_26.p(), src_map_ptr.op_arrow(), 0x560);
                        t_26.live()
                    }),
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_30, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"main.cpp\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x57D).c_str()".as_ptr(),
                    c"main.cpp".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_30.p(), src_map_ptr.op_arrow(), 0x57D);
                        t_30.live()
                    }),
                );
            }
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_34, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"main.cpp\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x597).c_str()".as_ptr(),
                    c"main.cpp".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_34.p(), src_map_ptr.op_arrow(), 0x597);
                        t_34.live()
                    }),
                );
            }
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_38, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"\"main.cpp\"".as_ptr(),
                    c"src_map_ptr->GetFilename(0x5B7).c_str()".as_ptr(),
                    c"main.cpp".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        WasmModuleSourceMap::GetFilename(t_38.p(), src_map_ptr.op_arrow(), 0x5B7);
                        t_38.live()
                    }),
                );
            }
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmModuleSourceMapTest::ctor(this as *mut WasmModuleSourceMapTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmModuleSourceMapTest_GetFilename_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmModuleSourceMapTest_GetFilename_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmModuleSourceMapTest_GetFilename_Test_test_info_() {
    *WasmModuleSourceMapTest_GetFilename_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_1fd0_a1fd0);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmModuleSourceMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetFilename".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        173,
                    );
                    t_2.live()
                },
                GetTypeId_WasmModuleSourceMapTest(),
                SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                    173,
                ),
                SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                    173,
                ),
                __Cr_unique_ptr_1fd0_a1fd0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmModuleSourceMapTest_GetFilename_Test>>(
                        TestFactoryImpl::<WasmModuleSourceMapTest_GetFilename_Test>::internal_new_9f933(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmModuleSourceMapTest_GetFilename_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmModuleSourceMapTest::dtor(this as *mut WasmModuleSourceMapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_SourceLine_Test {
    pub base: WasmModuleSourceMapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleSourceMapTest_SourceLine_Test_vtable {
    pub destroy: unsafe fn(*mut WasmModuleSourceMapTest_SourceLine_Test),
    pub delete: unsafe fn(*mut WasmModuleSourceMapTest_SourceLine_Test),
    pub SetUp: unsafe fn(*mut WasmModuleSourceMapTest_SourceLine_Test),
    pub TearDown: unsafe fn(*mut WasmModuleSourceMapTest_SourceLine_Test),
    pub TestBody: unsafe fn(*mut WasmModuleSourceMapTest_SourceLine_Test),
    pub Setup: unsafe fn(*mut WasmModuleSourceMapTest_SourceLine_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmModuleSourceMapTest_SourceLine_Test_VTABLE: rt::Const<(
    rt::VTable<WasmModuleSourceMapTest_SourceLine_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmModuleSourceMapTest_SourceLine_Test_vtable {
        destroy: WasmModuleSourceMapTest_SourceLine_Test::dtor,
        delete: |p0| unsafe {
            WasmModuleSourceMapTest_SourceLine_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmModuleSourceMapTest_SourceLine_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmModuleSourceMapTest_SourceLine_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut src_map: [i8; 190] = const {
            rt::chars(b"{\"version\":3,\"sources\":[\"./test.h\",\"main.cpp\"],\"names\":[],\"mappings\":\"6/BAGA,0DAIA,2DAIA,IAEA,+BACA,wCADA,mBAGA,4CCXA,6BACA,IACA,4BACA,gBADA,mBAIA,4BACA,QADA,mBAIA,4BACA,gBADA,mBAVA,mBAcA\"}")
        };
        let i_isolate = WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<TestWithIsolate>,
        );
        let v8_isolate = i_isolate as *mut Isolate;
        let src_map_str = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            &raw mut src_map as *const i8,
            new_string_type::kNormal,
            -1,
        ));
        let p_1 = rt::operator_new(size_of::<WasmModuleSourceMap>()) as *mut WasmModuleSourceMap;
        WasmModuleSourceMap::ctor(p_1, v8_isolate, src_map_str);
        let mut src_map_ptr = unique_ptr_WasmModuleSourceMap::new_165(p_1);
        let _src_map_ptr = rt::guard(&raw mut src_map_ptr);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(WasmModuleSourceMap::IsValid(src_map_ptr.op_arrow())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        210,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_map_ptr->IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"13ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x47A)".as_ptr(),
                &13,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x47A),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"14ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x4A9)".as_ptr(),
                &14,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x4A9),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"5ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x500)".as_ptr(),
                &5,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x500),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"7ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x521)".as_ptr(),
                &7,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x521),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"8ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x541)".as_ptr(),
                &8,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x541),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"11ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x560)".as_ptr(),
                &11,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x560),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"12ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x57D)".as_ptr(),
                &12,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x57D),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"15ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x597)".as_ptr(),
                &15,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x597),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"16ul".as_ptr(),
                c"src_map_ptr->GetSourceLine(0x5B7)".as_ptr(),
                &16,
                &WasmModuleSourceMap::GetSourceLine(src_map_ptr.op_arrow(), 0x5B7),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmModuleSourceMapTest::ctor(this as *mut WasmModuleSourceMapTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmModuleSourceMapTest_SourceLine_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmModuleSourceMapTest_SourceLine_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmModuleSourceMapTest_SourceLine_Test_test_info_() {
    *WasmModuleSourceMapTest_SourceLine_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3c9a);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WasmModuleSourceMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SourceLine".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        198,
                    );
                    t_2.live()
                },
                GetTypeId_WasmModuleSourceMapTest(),
                SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                    198,
                ),
                SuiteApiResolver::<WasmModuleSourceMapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/wasm-module-sourcemap-unittest.cc".as_ptr(),
                    198,
                ),
                unique_ptr_3c9a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmModuleSourceMapTest_SourceLine_Test>>(
                        TestFactoryImpl::<WasmModuleSourceMapTest_SourceLine_Test>::internal_new_30afc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WasmModuleSourceMapTest_SourceLine_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmModuleSourceMapTest::dtor(this as *mut WasmModuleSourceMapTest); }
}
