// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/wasm-backing-store-unittest.cc

use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::memory::{
    UniquePtrBackingStoreTestCopyWasmMemoryTest, UniquePtrBackingStoreTestGrowSharedWasmMemoryInPlaceTest,
    UniquePtrBackingStoreTestGrowWasmMemoryInPlaceNegTest, UniquePtrBackingStoreTestGrowWasmMemoryInPlaceTest,
    UniquePtrBackingStoreTestRacyGrowWasmMemoryInPlaceTest, UniquePtrBackingStore_2, allocator, make_unique,
    shared_ptr,
};
use crate::lib::optional::optional;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{check, check_eq_3, check_ge_2, check_le, v8_fatal};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::backing_store::{BackingStore, GrowMode, WasmMemoryFlag};
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_backing_store_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl BackingStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const BACKING_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTest),
    pub delete: unsafe fn(*mut BackingStoreTest),
    pub set_up: unsafe fn(*mut BackingStoreTest),
    pub tear_down: unsafe fn(*mut BackingStoreTest),
    pub test_body: unsafe fn(*mut BackingStoreTest),
    pub setup: unsafe fn(*mut BackingStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_VTABLE: rt::Const<(rt::VTable<BackingStoreTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTestVtable {
        destroy: BackingStoreTest::destroy,
        delete: |p0| unsafe {
            BackingStoreTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowWasmMemoryInPlaceTest {
    pub base: BackingStoreTest,
}

impl BackingStoreTestGrowWasmMemoryInPlaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrBackingStore_2,
            backing_store = BackingStore::allocate_wasm_memory(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                1,
                2,
                WasmMemoryFlag::WasmMemory32,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::check!(backing_store.to_bool(), v8_fatal, c"backing_store");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BackingStore::is_wasm_memory(backing_store.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"backing_store->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"1 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(1 * WASM_PAGE_SIZE),
                &BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_capacity()".as_ptr(),
                &(2 * WASM_PAGE_SIZE),
                &BackingStore::byte_capacity(backing_store.arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut result = BackingStore::grow_wasm_memory_in_place(
            backing_store.arrow(),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            2,
            GrowMode::GrowBy,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"result.value()".as_ptr(),
                c"1u".as_ptr(),
                optional::<usize>::value_mut(&raw mut result),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(2 * WASM_PAGE_SIZE),
                &BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBackingStoreTestGrowWasmMemoryInPlaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GrowWasmMemoryInPlace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_backing_store_test(),
            SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrBackingStoreTestGrowWasmMemoryInPlaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BackingStoreTestGrowWasmMemoryInPlaceTest>>(TestFactoryImplVtable::<BackingStoreTestGrowWasmMemoryInPlaceTest>::new_backing_store_test_grow_wasm_memory_in_place_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTestGrowWasmMemoryInPlaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackingStoreTest::construct(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BackingStoreTest::destroy(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowWasmMemoryInPlaceTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub delete: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub set_up: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub test_body: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest),
    pub setup: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestGrowWasmMemoryInPlaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTestGrowWasmMemoryInPlaceTestVtable {
        destroy: BackingStoreTestGrowWasmMemoryInPlaceTest::destroy,
        delete: |p0| unsafe {
            BackingStoreTestGrowWasmMemoryInPlaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackingStoreTestGrowWasmMemoryInPlaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowWasmMemoryInPlaceNegTest {
    pub base: BackingStoreTest,
}

impl BackingStoreTestGrowWasmMemoryInPlaceNegTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrBackingStore_2,
            backing_store = BackingStore::allocate_wasm_memory(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                1,
                2,
                WasmMemoryFlag::WasmMemory32,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::check!(backing_store.to_bool(), v8_fatal, c"backing_store");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BackingStore::is_wasm_memory(backing_store.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"backing_store->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        expect_eq_4!(
            &(1 * WASM_PAGE_SIZE),
            &BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
            c"1 * wasm::kWasmPageSize",
            c"backing_store->byte_length()",
            c"../../test/unittests/objects/wasm-backing-store-unittest.cc"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_capacity()".as_ptr(),
                &(2 * WASM_PAGE_SIZE),
                &BackingStore::byte_capacity(backing_store.arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result = BackingStore::grow_wasm_memory_in_place(
            backing_store.arrow(),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            2,
            2,
            GrowMode::GrowBy,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.base.base.base.base.base.has_value()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"1 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(1 * WASM_PAGE_SIZE),
                &BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_NEG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_backing_store_test_grow_wasm_memory_in_place_neg_test_test_info() {
    *BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_NEG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBackingStoreTestGrowWasmMemoryInPlaceNegTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GrowWasmMemoryInPlace_neg".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_backing_store_test(),
            SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrBackingStoreTestGrowWasmMemoryInPlaceNegTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BackingStoreTestGrowWasmMemoryInPlaceNegTest>>(TestFactoryImplVtable::<BackingStoreTestGrowWasmMemoryInPlaceNegTest>::new_backing_store_test_grow_wasm_memory_in_place_neg_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTestGrowWasmMemoryInPlaceNegTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackingStoreTest::construct(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_NEG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BackingStoreTest::destroy(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowWasmMemoryInPlaceNegTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub delete: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub set_up: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub test_body: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest),
    pub setup: unsafe fn(*mut BackingStoreTestGrowWasmMemoryInPlaceNegTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_GROW_WASM_MEMORY_IN_PLACE_NEG_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestGrowWasmMemoryInPlaceNegTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTestGrowWasmMemoryInPlaceNegTestVtable {
        destroy: BackingStoreTestGrowWasmMemoryInPlaceNegTest::destroy,
        delete: |p0| unsafe {
            BackingStoreTestGrowWasmMemoryInPlaceNegTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackingStoreTestGrowWasmMemoryInPlaceNegTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowSharedWasmMemoryInPlaceTest {
    pub base: BackingStoreTest,
}

impl BackingStoreTestGrowSharedWasmMemoryInPlaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrBackingStore_2,
            backing_store = BackingStore::allocate_wasm_memory(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                2,
                3,
                WasmMemoryFlag::WasmMemory32,
                StrongAlias::<SharedFlagTag, bool>::from_move(true)
            )
        );
        rt::check!(backing_store.to_bool(), v8_fatal, c"backing_store");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BackingStore::is_wasm_memory(backing_store.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"backing_store->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(2 * WASM_PAGE_SIZE),
                &BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"3 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_capacity()".as_ptr(),
                &(3 * WASM_PAGE_SIZE),
                &BackingStore::byte_capacity(backing_store.arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut result = BackingStore::grow_wasm_memory_in_place(
            backing_store.arrow(),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            1,
            3,
            GrowMode::GrowBy,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.base.base.base.base.base.has_value()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        56,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"result.value()".as_ptr(),
                c"2u".as_ptr(),
                optional::<usize>::value_mut(&raw mut result),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"3 * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(3 * WASM_PAGE_SIZE),
                &BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BACKING_STORE_TEST_GROW_SHARED_WASM_MEMORY_IN_PLACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_backing_store_test_grow_shared_wasm_memory_in_place_test_test_info() {
    *BACKING_STORE_TEST_GROW_SHARED_WASM_MEMORY_IN_PLACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBackingStoreTestGrowSharedWasmMemoryInPlaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GrowSharedWasmMemoryInPlace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_backing_store_test(),
            SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrBackingStoreTestGrowSharedWasmMemoryInPlaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BackingStoreTestGrowSharedWasmMemoryInPlaceTest>>(TestFactoryImplVtable::<BackingStoreTestGrowSharedWasmMemoryInPlaceTest>::new_backing_store_test_grow_shared_wasm_memory_in_place_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTestGrowSharedWasmMemoryInPlaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackingStoreTest::construct(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BACKING_STORE_TEST_GROW_SHARED_WASM_MEMORY_IN_PLACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BackingStoreTest::destroy(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestGrowSharedWasmMemoryInPlaceTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub delete: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub set_up: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub test_body: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest),
    pub setup: unsafe fn(*mut BackingStoreTestGrowSharedWasmMemoryInPlaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_GROW_SHARED_WASM_MEMORY_IN_PLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestGrowSharedWasmMemoryInPlaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTestGrowSharedWasmMemoryInPlaceTestVtable {
        destroy: BackingStoreTestGrowSharedWasmMemoryInPlaceTest::destroy,
        delete: |p0| unsafe {
            BackingStoreTestGrowSharedWasmMemoryInPlaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackingStoreTestGrowSharedWasmMemoryInPlaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestCopyWasmMemoryTest {
    pub base: BackingStoreTest,
}

impl BackingStoreTestCopyWasmMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrBackingStore_2,
            bs1 = BackingStore::allocate_wasm_memory(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                1,
                2,
                WasmMemoryFlag::WasmMemory32,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        rt::check!(bs1.to_bool(), v8_fatal, c"bs1");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BackingStore::is_wasm_memory(bs1.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        65,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bs1->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"1 * wasm::kWasmPageSize".as_ptr(),
                c"bs1->byte_length()".as_ptr(),
                &(1 * WASM_PAGE_SIZE),
                &BackingStore::byte_length(bs1.arrow(), MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"2 * wasm::kWasmPageSize".as_ptr(),
                c"bs1->byte_capacity()".as_ptr(),
                &(2 * WASM_PAGE_SIZE),
                &BackingStore::byte_capacity(bs1.arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(
            UniquePtrBackingStore_2,
            bs2 = BackingStore::copy_wasm_memory(
                bs1.arrow(),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                3,
                3,
                WasmMemoryFlag::WasmMemory32
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BackingStore::is_wasm_memory(bs2.arrow())),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bs2->is_wasm_memory()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"3 * wasm::kWasmPageSize".as_ptr(),
                c"bs2->byte_length()".as_ptr(),
                &(3 * WASM_PAGE_SIZE),
                &BackingStore::byte_length(bs2.arrow(), MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"3 * wasm::kWasmPageSize".as_ptr(),
                c"bs2->byte_capacity()".as_ptr(),
                &(3 * WASM_PAGE_SIZE),
                &BackingStore::byte_capacity(bs2.arrow()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BACKING_STORE_TEST_COPY_WASM_MEMORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_backing_store_test_copy_wasm_memory_test_test_info() {
    *BACKING_STORE_TEST_COPY_WASM_MEMORY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBackingStoreTestCopyWasmMemoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CopyWasmMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_backing_store_test(),
            SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                61,
            ),
            SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                61,
            ),
            UniquePtrBackingStoreTestCopyWasmMemoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BackingStoreTestCopyWasmMemoryTest>>(TestFactoryImplVtable::<BackingStoreTestCopyWasmMemoryTest>::new_backing_store_test_copy_wasm_memory_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTestCopyWasmMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackingStoreTest::construct(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BACKING_STORE_TEST_COPY_WASM_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BackingStoreTest::destroy(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestCopyWasmMemoryTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub delete: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub set_up: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub test_body: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest),
    pub setup: unsafe fn(*mut BackingStoreTestCopyWasmMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_COPY_WASM_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestCopyWasmMemoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTestCopyWasmMemoryTestVtable {
        destroy: BackingStoreTestCopyWasmMemoryTest::destroy,
        delete: |p0| unsafe {
            BackingStoreTestCopyWasmMemoryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackingStoreTestCopyWasmMemoryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowerThread {
    pub base: Thread,
    pub isolate: *mut Isolate,
    pub increment: u32,
    pub max: u32,
    pub backing_store: shared_ptr<BackingStore>,
}

impl GrowerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const GROWER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        <shared_ptr<BackingStore>>::destroy(&raw mut (*this).backing_store);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        increment: u32,
        max: u32,
        mut backing_store: shared_ptr<BackingStore>,
    ) {
        let _backing_store = rt::guard(&raw mut backing_store);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"GrowerThread".as_ptr(), 0));
        (*this).base.vptr = &raw const GROWER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).increment = increment;
        (*this).max = max;
        (*this).backing_store = <shared_ptr<BackingStore>>::new_copy(backing_store);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let max_length = (*this).max as usize * WASM_PAGE_SIZE;
        loop {
            let current_length = BackingStore::byte_length((*this).backing_store.arrow(), MEMORY_ORDER_RELAXED);
            if current_length >= max_length {
                break;
            }
            let mut result = BackingStore::grow_wasm_memory_in_place(
                (*this).backing_store.arrow(),
                (*this).isolate,
                (*this).increment as usize,
                (*this).max as usize,
                GrowMode::GrowBy,
            );
            let new_length = BackingStore::byte_length((*this).backing_store.arrow(), MEMORY_ORDER_RELAXED);
            if result.base.base.base.base.base.has_value() {
                check_le!(
                    current_length / WASM_PAGE_SIZE,
                    *optional::<usize>::value_mut(&raw mut result),
                    c"current_length / wasm::kWasmPageSize <= result.value()"
                );
                check_ge_2!(
                    new_length,
                    current_length + (*this).increment as usize,
                    c"new_length >= current_length + increment_"
                );
            } else {
                check_eq_3!(max_length, new_length, c"max_length == new_length");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowerThreadVtable {
    pub destroy: unsafe fn(*mut GrowerThread),
    pub delete: unsafe fn(*mut GrowerThread),
    pub run: unsafe fn(*mut GrowerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut GrowerThread),
    pub dispatch: unsafe fn(*mut GrowerThread),
}

pub static GROWER_THREAD_VTABLE: rt::Const<(rt::VTable<GrowerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowerThreadVtable {
        destroy: GrowerThread::destroy,
        delete: |p0| unsafe {
            GrowerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: GrowerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestRacyGrowWasmMemoryInPlaceTest {
    pub base: BackingStoreTest,
}

impl BackingStoreTestRacyGrowWasmMemoryInPlaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let num_threads: i32 = 10;
        let max_pages: i32 = 1024;
        rt::local!(threads, [*mut GrowerThread; 10]);
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = <shared_ptr<BackingStore>>::from_unique_ptr(
                &mut rt::scoped(BackingStore::allocate_wasm_memory(
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    0,
                    max_pages as usize,
                    WasmMemoryFlag::WasmMemory32,
                    StrongAlias::<SharedFlagTag, bool>::from_move(true)
                ))
                .0
            )
        );
        for i in 0..num_threads {
            let p = rt::operator_new(size_of::<GrowerThread>()) as *mut GrowerThread;
            GrowerThread::construct(
                p,
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                1,
                max_pages as u32,
                <shared_ptr<BackingStore>>::new_copy(backing_store),
            );
            *(threads as *mut *mut GrowerThread).offset(i as isize) = p;
            check!(
                Thread::start(*(threads as *mut *mut GrowerThread).offset(i as isize) as *mut Thread),
                c"threads[i]->Start()"
            );
        }
        for i in 0..num_threads {
            Thread::join(*(threads as *mut *mut GrowerThread).offset(i as isize) as *mut Thread);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kMaxPages * wasm::kWasmPageSize".as_ptr(),
                c"backing_store->byte_length()".as_ptr(),
                &(1024 * WASM_PAGE_SIZE),
                &BackingStore::byte_length(backing_store.arrow(), MEMORY_ORDER_RELAXED),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for i in 0..num_threads {
            let p = *(threads as *mut *mut GrowerThread).offset(i as isize);
            if !p.is_null() {
                ((**(p as *const *const GrowerThreadVtable)).delete)(p);
            }
        }
    }
}

pub static BACKING_STORE_TEST_RACY_GROW_WASM_MEMORY_IN_PLACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_backing_store_test_racy_grow_wasm_memory_in_place_test_test_info() {
    *BACKING_STORE_TEST_RACY_GROW_WASM_MEMORY_IN_PLACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBackingStoreTestRacyGrowWasmMemoryInPlaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BackingStoreTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RacyGrowWasmMemoryInPlace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_backing_store_test(),
            SuiteApiResolver::<BackingStoreTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<BackingStoreTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/wasm-backing-store-unittest.cc".as_ptr(),
                110,
            ),
            UniquePtrBackingStoreTestRacyGrowWasmMemoryInPlaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BackingStoreTestRacyGrowWasmMemoryInPlaceTest>>(TestFactoryImplVtable::<BackingStoreTestRacyGrowWasmMemoryInPlaceTest>::new_backing_store_test_racy_grow_wasm_memory_in_place_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BackingStoreTestRacyGrowWasmMemoryInPlaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BackingStoreTest::construct(this as *mut BackingStoreTest);
        *(this as *mut *const rt::Table) =
            &raw const BACKING_STORE_TEST_RACY_GROW_WASM_MEMORY_IN_PLACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BackingStoreTest::destroy(this as *mut BackingStoreTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreTestRacyGrowWasmMemoryInPlaceTestVtable {
    pub destroy: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub delete: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub set_up: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub tear_down: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub test_body: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest),
    pub setup: unsafe fn(*mut BackingStoreTestRacyGrowWasmMemoryInPlaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BACKING_STORE_TEST_RACY_GROW_WASM_MEMORY_IN_PLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<BackingStoreTestRacyGrowWasmMemoryInPlaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BackingStoreTestRacyGrowWasmMemoryInPlaceTestVtable {
        destroy: BackingStoreTestRacyGrowWasmMemoryInPlaceTest::destroy,
        delete: |p0| unsafe {
            BackingStoreTestRacyGrowWasmMemoryInPlaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BackingStoreTestRacyGrowWasmMemoryInPlaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
