// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/wasm-backing-store-unittest.cc

use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_01d5, unique_ptr_78de, unique_ptr_9d93, unique_ptr_ce62, unique_ptr_e217,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::backing_store::{BackingStore, grow_mode, wasm_memory_flag};
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_BackingStoreTest;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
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
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_vtable {
    pub destroy: unsafe fn(*mut BackingStoreTest),
    pub delete: unsafe fn(*mut BackingStoreTest),
    pub SetUp: unsafe fn(*mut BackingStoreTest),
    pub TearDown: unsafe fn(*mut BackingStoreTest),
    pub TestBody: unsafe fn(*mut BackingStoreTest),
    pub Setup: unsafe fn(*mut BackingStoreTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackingStoreTest_VTABLE: rt::Const<(rt::VTable<BackingStoreTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTest_vtable {
        destroy: BackingStoreTest::dtor,
        delete: |p0| unsafe {
            BackingStoreTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackingStoreTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const BackingStoreTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_GrowWasmMemoryInPlace_Test {
    pub base: BackingStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_GrowWasmMemoryInPlace_Test_vtable {
    pub destroy: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_Test),
    pub delete: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_Test),
    pub SetUp: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_Test),
    pub TearDown: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_Test),
    pub TestBody: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_Test),
    pub Setup: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackingStoreTest_GrowWasmMemoryInPlace_Test_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTest_GrowWasmMemoryInPlace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTest_GrowWasmMemoryInPlace_Test_vtable {
        destroy: BackingStoreTest_GrowWasmMemoryInPlace_Test::dtor,
        delete: |p0| unsafe {
            BackingStoreTest_GrowWasmMemoryInPlace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackingStoreTest_GrowWasmMemoryInPlace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackingStoreTest_GrowWasmMemoryInPlace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackingStoreTest::ctor(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BackingStoreTest_GrowWasmMemoryInPlace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut backing_store = BackingStore::AllocateWasmMemory(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            1,
            2,
            wasm_memory_flag::kWasmMemory32,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        rt::check!(backing_store.to_bool(), V8_Fatal, c"backing_store");
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BackingStore::is_wasm_memory(backing_store.op_arrow())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"backing_store->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(1 * kWasmPageSize),
                &BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_capacity()".as_ptr(),
                &(2 * kWasmPageSize),
                &BackingStore::byte_capacity(backing_store.op_arrow()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let mut result = BackingStore::GrowWasmMemoryInPlace(
            backing_store.op_arrow(),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            1,
            2,
            grow_mode::kGrowBy,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    result.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"result.value()".as_ptr(),
                c"1u".as_ptr(),
                __Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut result),
                &1,
            );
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
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        28,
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
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(2 * kWasmPageSize),
                &BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static BackingStoreTest_GrowWasmMemoryInPlace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackingStoreTest_GrowWasmMemoryInPlace_Test_test_info_() {
    *BackingStoreTest_GrowWasmMemoryInPlace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_78de);
        string::ctor_0(t_1.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowWasmMemoryInPlace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_BackingStoreTest(),
            SuiteApiResolver::<BackingStoreTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<BackingStoreTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_78de::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackingStoreTest_GrowWasmMemoryInPlace_Test>>(
                    TestFactoryImpl::<BackingStoreTest_GrowWasmMemoryInPlace_Test>::internal_new_27e5a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTest_GrowWasmMemoryInPlace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackingStoreTest::dtor(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_GrowWasmMemoryInPlace_neg_Test {
    pub base: BackingStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_GrowWasmMemoryInPlace_neg_Test_vtable {
    pub destroy: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_neg_Test),
    pub delete: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_neg_Test),
    pub SetUp: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_neg_Test),
    pub TearDown: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_neg_Test),
    pub TestBody: unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_neg_Test),
    pub Setup:
        unsafe fn(*mut BackingStoreTest_GrowWasmMemoryInPlace_neg_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackingStoreTest_GrowWasmMemoryInPlace_neg_Test_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTest_GrowWasmMemoryInPlace_neg_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTest_GrowWasmMemoryInPlace_neg_Test_vtable {
        destroy: BackingStoreTest_GrowWasmMemoryInPlace_neg_Test::dtor,
        delete: |p0| unsafe {
            BackingStoreTest_GrowWasmMemoryInPlace_neg_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackingStoreTest_GrowWasmMemoryInPlace_neg_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackingStoreTest_GrowWasmMemoryInPlace_neg_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackingStoreTest::ctor(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BackingStoreTest_GrowWasmMemoryInPlace_neg_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut backing_store = BackingStore::AllocateWasmMemory(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            1,
            2,
            wasm_memory_flag::kWasmMemory32,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        rt::check!(backing_store.to_bool(), V8_Fatal, c"backing_store");
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BackingStore::is_wasm_memory(backing_store.op_arrow())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"backing_store->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(1 * kWasmPageSize),
                &BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_capacity()".as_ptr(),
                &(2 * kWasmPageSize),
                &BackingStore::byte_capacity(backing_store.op_arrow()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let result = BackingStore::GrowWasmMemoryInPlace(
            backing_store.op_arrow(),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            2,
            2,
            grow_mode::kGrowBy,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    result.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(1 * kWasmPageSize),
                &BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
            );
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
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
    }
}

pub static BackingStoreTest_GrowWasmMemoryInPlace_neg_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackingStoreTest_GrowWasmMemoryInPlace_neg_Test_test_info_() {
    *BackingStoreTest_GrowWasmMemoryInPlace_neg_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d93);
        string::ctor_0(t_1.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowWasmMemoryInPlace_neg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTypeId_BackingStoreTest(),
            SuiteApiResolver::<BackingStoreTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<BackingStoreTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                32,
            ),
            unique_ptr_9d93::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackingStoreTest_GrowWasmMemoryInPlace_neg_Test>>(
                    TestFactoryImpl::<BackingStoreTest_GrowWasmMemoryInPlace_neg_Test>::internal_new_df57e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTest_GrowWasmMemoryInPlace_neg_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackingStoreTest::dtor(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_GrowSharedWasmMemoryInPlace_Test {
    pub base: BackingStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_GrowSharedWasmMemoryInPlace_Test_vtable {
    pub destroy: unsafe fn(*mut BackingStoreTest_GrowSharedWasmMemoryInPlace_Test),
    pub delete: unsafe fn(*mut BackingStoreTest_GrowSharedWasmMemoryInPlace_Test),
    pub SetUp: unsafe fn(*mut BackingStoreTest_GrowSharedWasmMemoryInPlace_Test),
    pub TearDown: unsafe fn(*mut BackingStoreTest_GrowSharedWasmMemoryInPlace_Test),
    pub TestBody: unsafe fn(*mut BackingStoreTest_GrowSharedWasmMemoryInPlace_Test),
    pub Setup:
        unsafe fn(*mut BackingStoreTest_GrowSharedWasmMemoryInPlace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackingStoreTest_GrowSharedWasmMemoryInPlace_Test_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTest_GrowSharedWasmMemoryInPlace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTest_GrowSharedWasmMemoryInPlace_Test_vtable {
        destroy: BackingStoreTest_GrowSharedWasmMemoryInPlace_Test::dtor,
        delete: |p0| unsafe {
            BackingStoreTest_GrowSharedWasmMemoryInPlace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackingStoreTest_GrowSharedWasmMemoryInPlace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackingStoreTest_GrowSharedWasmMemoryInPlace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackingStoreTest::ctor(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BackingStoreTest_GrowSharedWasmMemoryInPlace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut backing_store = BackingStore::AllocateWasmMemory(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            2,
            3,
            wasm_memory_flag::kWasmMemory32,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        rt::check!(backing_store.to_bool(), V8_Fatal, c"backing_store");
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BackingStore::is_wasm_memory(backing_store.op_arrow())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"backing_store->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(2 * kWasmPageSize),
                &BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"3 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_capacity()".as_ptr(),
                &(3 * kWasmPageSize),
                &BackingStore::byte_capacity(backing_store.op_arrow()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let mut result = BackingStore::GrowWasmMemoryInPlace(
            backing_store.op_arrow(),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            1,
            3,
            grow_mode::kGrowBy,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    result.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        56,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"result.value()".as_ptr(),
                c"2u".as_ptr(),
                __Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut result),
                &2,
            );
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
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        57,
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
                c"3 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(3 * kWasmPageSize),
                &BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static BackingStoreTest_GrowSharedWasmMemoryInPlace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackingStoreTest_GrowSharedWasmMemoryInPlace_Test_test_info_() {
    *BackingStoreTest_GrowSharedWasmMemoryInPlace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ce62);
        string::ctor_0(t_1.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowSharedWasmMemoryInPlace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTypeId_BackingStoreTest(),
            SuiteApiResolver::<BackingStoreTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<BackingStoreTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_ce62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackingStoreTest_GrowSharedWasmMemoryInPlace_Test>>(
                    TestFactoryImpl::<BackingStoreTest_GrowSharedWasmMemoryInPlace_Test>::internal_new_7fbb3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTest_GrowSharedWasmMemoryInPlace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackingStoreTest::dtor(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_CopyWasmMemory_Test {
    pub base: BackingStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_CopyWasmMemory_Test_vtable {
    pub destroy: unsafe fn(*mut BackingStoreTest_CopyWasmMemory_Test),
    pub delete: unsafe fn(*mut BackingStoreTest_CopyWasmMemory_Test),
    pub SetUp: unsafe fn(*mut BackingStoreTest_CopyWasmMemory_Test),
    pub TearDown: unsafe fn(*mut BackingStoreTest_CopyWasmMemory_Test),
    pub TestBody: unsafe fn(*mut BackingStoreTest_CopyWasmMemory_Test),
    pub Setup: unsafe fn(*mut BackingStoreTest_CopyWasmMemory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackingStoreTest_CopyWasmMemory_Test_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTest_CopyWasmMemory_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTest_CopyWasmMemory_Test_vtable {
        destroy: BackingStoreTest_CopyWasmMemory_Test::dtor,
        delete: |p0| unsafe {
            BackingStoreTest_CopyWasmMemory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackingStoreTest_CopyWasmMemory_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackingStoreTest_CopyWasmMemory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackingStoreTest::ctor(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BackingStoreTest_CopyWasmMemory_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut bs1 = BackingStore::AllocateWasmMemory(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            1,
            2,
            wasm_memory_flag::kWasmMemory32,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        let _bs1 = rt::guard(&raw mut bs1);
        rt::check!(bs1.to_bool(), V8_Fatal, c"bs1");
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BackingStore::is_wasm_memory(bs1.op_arrow())),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        65,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bs1->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"1 * wasm::kWasmPageSize".as_ptr(),
                c"bs1->byte_length()".as_ptr(),
                &(1 * kWasmPageSize),
                &BackingStore::byte_length(bs1.op_arrow(), memory_order_relaxed),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"bs1->byte_capacity()".as_ptr(),
                &(2 * kWasmPageSize),
                &BackingStore::byte_capacity(bs1.op_arrow()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let mut bs2 = BackingStore::CopyWasmMemory(
            bs1.op_arrow(),
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            3,
            3,
            wasm_memory_flag::kWasmMemory32,
        );
        let _bs2 = rt::guard(&raw mut bs2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BackingStore::is_wasm_memory(bs2.op_arrow())),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bs2->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"3 * wasm::kWasmPageSize".as_ptr(),
                c"bs2->byte_length()".as_ptr(),
                &(3 * kWasmPageSize),
                &BackingStore::byte_length(bs2.op_arrow(), memory_order_relaxed),
            );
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
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        72,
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
                c"3 * wasm::kWasmPageSize".as_ptr(),
                c"bs2->byte_capacity()".as_ptr(),
                &(3 * kWasmPageSize),
                &BackingStore::byte_capacity(bs2.op_arrow()),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static BackingStoreTest_CopyWasmMemory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackingStoreTest_CopyWasmMemory_Test_test_info_() {
    *BackingStoreTest_CopyWasmMemory_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_01d5);
        string::ctor_0(t_1.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyWasmMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    61,
                );
                t_2.live()
            },
            GetTypeId_BackingStoreTest(),
            SuiteApiResolver::<BackingStoreTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<BackingStoreTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                61,
            ),
            unique_ptr_01d5::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<BackingStoreTest_CopyWasmMemory_Test>>(TestFactoryImpl::<
                        BackingStoreTest_CopyWasmMemory_Test,
                    >::internal_new_991cd(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTest_CopyWasmMemory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackingStoreTest::dtor(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowerThread {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    pub increment_: u32,
    pub max_: u32,
    pub backing_store_: shared_ptr<BackingStore, *mut BackingStore>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowerThread_vtable {
    pub destroy: unsafe fn(*mut GrowerThread),
    pub delete: unsafe fn(*mut GrowerThread),
    pub Run: unsafe fn(*mut GrowerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut GrowerThread),
    pub Dispatch: unsafe fn(*mut GrowerThread),
}

pub static GrowerThread_VTABLE: rt::Const<(rt::VTable<GrowerThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowerThread_vtable {
        destroy: GrowerThread::dtor,
        delete: |p0| unsafe {
            GrowerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: GrowerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl GrowerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GrowerThread_VTABLE.0.0.slots as *const rt::Table;
        shared_ptr::<BackingStore, *mut BackingStore>::dtor(&raw mut (*this).backing_store_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        increment: u32,
        max: u32,
        mut backing_store: shared_ptr<BackingStore, *mut BackingStore>,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"GrowerThread".as_ptr(), 0));
        (*this).base.vptr = &raw const GrowerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).increment_ = increment;
        (*this).max_ = max;
        (*this).backing_store_ = shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(backing_store);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let max_length = ((*this).max_ as usize).wrapping_mul(kWasmPageSize);
        loop {
            let current_length = BackingStore::byte_length((*this).backing_store_.op_arrow(), memory_order_relaxed);
            if current_length >= max_length {
                break;
            }
            let mut result = BackingStore::GrowWasmMemoryInPlace(
                (*this).backing_store_.op_arrow(),
                (*this).isolate_,
                (*this).increment_ as usize,
                (*this).max_ as usize,
                grow_mode::kGrowBy,
            );
            let new_length = BackingStore::byte_length((*this).backing_store_.op_arrow(), memory_order_relaxed);
            if result.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let _cmp = CmpLEImpl_usize_usize(
                    current_length / kWasmPageSize,
                    *__Cr_optional_15d95::<usize>::__Cr_value_f7c19(&raw mut result),
                );
                rt::check!(_cmp, V8_Fatal, c"current_length / wasm::kWasmPageSize <= result.value()");
                let _cmp = CmpGEImpl_usize_usize(new_length, current_length.wrapping_add((*this).increment_ as usize));
                rt::check!(_cmp, V8_Fatal, c"new_length >= current_length + increment_");
            } else {
                let _cmp = CmpEQImpl_usize_usize(max_length, new_length);
                rt::check!(_cmp, V8_Fatal, c"max_length == new_length");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_RacyGrowWasmMemoryInPlace_Test {
    pub base: BackingStoreTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest_RacyGrowWasmMemoryInPlace_Test_vtable {
    pub destroy: unsafe fn(*mut BackingStoreTest_RacyGrowWasmMemoryInPlace_Test),
    pub delete: unsafe fn(*mut BackingStoreTest_RacyGrowWasmMemoryInPlace_Test),
    pub SetUp: unsafe fn(*mut BackingStoreTest_RacyGrowWasmMemoryInPlace_Test),
    pub TearDown: unsafe fn(*mut BackingStoreTest_RacyGrowWasmMemoryInPlace_Test),
    pub TestBody: unsafe fn(*mut BackingStoreTest_RacyGrowWasmMemoryInPlace_Test),
    pub Setup:
        unsafe fn(*mut BackingStoreTest_RacyGrowWasmMemoryInPlace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BackingStoreTest_RacyGrowWasmMemoryInPlace_Test_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTest_RacyGrowWasmMemoryInPlace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTest_RacyGrowWasmMemoryInPlace_Test_vtable {
        destroy: BackingStoreTest_RacyGrowWasmMemoryInPlace_Test::dtor,
        delete: |p0| unsafe {
            BackingStoreTest_RacyGrowWasmMemoryInPlace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BackingStoreTest_RacyGrowWasmMemoryInPlace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BackingStoreTest_RacyGrowWasmMemoryInPlace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BackingStoreTest::ctor(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BackingStoreTest_RacyGrowWasmMemoryInPlace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumThreads: i32 = 10;
        let kMaxPages: i32 = 1024;
        rt::local!(threads, [*mut GrowerThread; 10]);
        let mut backing_store = shared_ptr::<BackingStore, *mut BackingStore>::new_BackingStore_f7ca(
            &mut rt::scoped(BackingStore::AllocateWasmMemory(
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                0,
                kMaxPages as usize,
                wasm_memory_flag::kWasmMemory32,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(true),
            ))
            .0,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        for i in 0..kNumThreads {
            let p_1 = rt::operator_new(size_of::<GrowerThread>()) as *mut GrowerThread;
            GrowerThread::ctor(
                p_1,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                kMaxPages as u32,
                shared_ptr::<BackingStore, *mut BackingStore>::__Cr_new_T_d58d3(backing_store),
            );
            *(threads as *mut *mut GrowerThread).offset(i as isize) = p_1;
            rt::check!(
                Thread::Start(*(threads as *mut *mut GrowerThread).offset(i as isize) as *mut Thread),
                V8_Fatal,
                c"threads[i]->Start()"
            );
        }
        for i in 0..kNumThreads {
            Thread::Join(*(threads as *mut *mut GrowerThread).offset(i as isize) as *mut Thread);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kMaxPages * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(1024 * kWasmPageSize),
                &BackingStore::byte_length(backing_store.op_arrow(), memory_order_relaxed),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        for i in 0..kNumThreads {
            let p_5 = *(threads as *mut *mut GrowerThread).offset(i as isize);
            if !p_5.is_null() {
                ((**(p_5 as *const *const GrowerThread_vtable)).delete)(p_5);
            }
        }
    }
}

pub static BackingStoreTest_RacyGrowWasmMemoryInPlace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BackingStoreTest_RacyGrowWasmMemoryInPlace_Test_test_info_() {
    *BackingStoreTest_RacyGrowWasmMemoryInPlace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e217);
        string::ctor_0(t_1.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RacyGrowWasmMemoryInPlace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            GetTypeId_BackingStoreTest(),
            SuiteApiResolver::<BackingStoreTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<BackingStoreTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                110,
            ),
            unique_ptr_e217::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BackingStoreTest_RacyGrowWasmMemoryInPlace_Test>>(
                    TestFactoryImpl::<BackingStoreTest_RacyGrowWasmMemoryInPlace_Test>::internal_new_da9ae(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTest_RacyGrowWasmMemoryInPlace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BackingStoreTest::dtor(this as *mut BackingStoreTest); }
}
