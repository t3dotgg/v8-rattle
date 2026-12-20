// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/strong-root-allocator-unittest.cc

use crate::include::v8_data::FixedArray;
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, LocalVector};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::lib::list::list;
use crate::lib::memory::{
    UniquePtrStrongRootAllocatorTestAddressRetainedTest, UniquePtrStrongRootAllocatorTestListNotRetainedTest,
    UniquePtrStrongRootAllocatorTestLocalVectorTest, UniquePtrStrongRootAllocatorTestSetNotRetainedTest,
    UniquePtrStrongRootAllocatorTestStructNotRetainedTest,
    UniquePtrStrongRootAllocatorTestVectorOfStructNotRetainedTest, UniquePtrStrongRootAllocatorTestVectorRetainedTest,
    allocator, make_unique,
};
use crate::lib::set::SetUsizeStrongRootAllocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::{vector, vector_2};
use crate::src::api::api::Utils;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, StrongRootAllocatorUsize};
use crate::src::objects::fixed_array;
use crate::src::objects::heap_object::HeapObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithPlatform, WithInternalIsolateMixinWithCppHeap, WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestAddressRetainedTest {
    pub base: TestWithHeapInternals,
}

impl StrongRootAllocatorTestAddressRetainedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let mut allocator =
            StrongRootAllocatorUsize::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let allocated = StrongRootAllocatorUsize::allocate(&raw mut allocator, 10);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let h = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                10,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            *allocated.add(7) = HeapObject::ptr(h.arrow().arrow().arrow() as *const HeapObject);
            let l = Utils::fixed_array_to_local_direct_handle(h);
            PersistentBase::<FixedArray>::reset_with_isolate(
                &raw mut weak.base,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::set_weak(&raw mut weak.base);
        }
        {
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                        40,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
        StrongRootAllocatorUsize::deallocate(&raw mut allocator, allocated, 10);
        {
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                        48,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AddressRetained".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 19)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 19), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 19), UniquePtrStrongRootAllocatorTestAddressRetainedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StrongRootAllocatorTestAddressRetainedTest>, UniquePtrStrongRootAllocatorTestAddressRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestAddressRetainedTest>::new_strong_root_allocator_test_address_retained_test())).0) as *mut TestFactoryBase)
    };
}

impl StrongRootAllocatorTestAddressRetainedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(STRONG_ROOT_ALLOCATOR_TEST_ADDRESS_RETAINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestAddressRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestAddressRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_ADDRESS_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestAddressRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTestAddressRetainedTestVtable {
        destroy: StrongRootAllocatorTestAddressRetainedTest::destroy,
        delete: |p0| unsafe {
            StrongRootAllocatorTestAddressRetainedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StrongRootAllocatorTestAddressRetainedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestStructNotRetainedTest {
    pub base: TestWithHeapInternals,
}

impl StrongRootAllocatorTestStructNotRetainedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let mut allocator = StrongRootAllocator::<StrongRootAllocatorTestStructNotRetainedTestTestBodyWrapped>::new(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let allocated = allocator::<StrongRootAllocatorTestStructNotRetainedTestTestBodyWrapped>::allocate(
            &raw mut allocator as *mut allocator<StrongRootAllocatorTestStructNotRetainedTestTestBodyWrapped>,
            10,
        );
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let h = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                10,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            (*allocated.add(7)).content = HeapObject::ptr(h.arrow().arrow().arrow() as *const HeapObject);
            let l = Utils::fixed_array_to_local_direct_handle(h);
            PersistentBase::<FixedArray>::reset_with_isolate(
                &raw mut weak.base,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::set_weak(&raw mut weak.base);
        }
        {
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                        76,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
        allocator::<StrongRootAllocatorTestStructNotRetainedTestTestBodyWrapped>::deallocate(
            &raw mut allocator as *mut allocator<StrongRootAllocatorTestStructNotRetainedTestTestBodyWrapped>,
            allocated,
            10,
        );
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_STRUCT_NOT_RETAINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_struct_not_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_STRUCT_NOT_RETAINED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StructNotRetained".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 51)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 51), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 51), UniquePtrStrongRootAllocatorTestStructNotRetainedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StrongRootAllocatorTestStructNotRetainedTest>, UniquePtrStrongRootAllocatorTestStructNotRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestStructNotRetainedTest>::new_strong_root_allocator_test_struct_not_retained_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestStructNotRetainedTestTestBodyWrapped {
    pub content: usize,
}

impl StrongRootAllocatorTestStructNotRetainedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(STRONG_ROOT_ALLOCATOR_TEST_STRUCT_NOT_RETAINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestStructNotRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestStructNotRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_STRUCT_NOT_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestStructNotRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTestStructNotRetainedTestVtable {
        destroy: StrongRootAllocatorTestStructNotRetainedTest::destroy,
        delete: |p0| unsafe {
            StrongRootAllocatorTestStructNotRetainedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StrongRootAllocatorTestStructNotRetainedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestVectorRetainedTest {
    pub base: TestWithHeapInternals,
}

impl StrongRootAllocatorTestVectorRetainedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        {
            let allocator =
                StrongRootAllocatorUsize::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
            rt::object!(v = vector_2::<usize, StrongRootAllocatorUsize>::construct(10, allocator));
            {
                let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                    WithCppHeap<TestWithPlatform>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                )));
                let h = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ) as *mut FactoryBase<Factory>,
                    10,
                    AllocationType::Old,
                    AllocationHint::new(),
                ));
                *vector_2::<usize, StrongRootAllocatorUsize>::index(v, 7) =
                    HeapObject::ptr(h.arrow().arrow().arrow() as *const HeapObject);
                let l = Utils::fixed_array_to_local_direct_handle(h);
                PersistentBase::<FixedArray>::reset_with_isolate(
                    &raw mut weak.base,
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                    &raw const l,
                );
                PersistentBase::<FixedArray>::set_weak(&raw mut weak.base);
            }
            {
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                        TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                    )
                );
                TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                            103,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak.IsEmpty()".as_ptr(),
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
        }
        {
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                        110,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_VECTOR_RETAINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_vector_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_VECTOR_RETAINED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VectorRetained".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 81)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 81), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 81), UniquePtrStrongRootAllocatorTestVectorRetainedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StrongRootAllocatorTestVectorRetainedTest>, UniquePtrStrongRootAllocatorTestVectorRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestVectorRetainedTest>::new_strong_root_allocator_test_vector_retained_test())).0) as *mut TestFactoryBase)
    };
}

impl StrongRootAllocatorTestVectorRetainedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(STRONG_ROOT_ALLOCATOR_TEST_VECTOR_RETAINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestVectorRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestVectorRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_VECTOR_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestVectorRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTestVectorRetainedTestVtable {
        destroy: StrongRootAllocatorTestVectorRetainedTest::destroy,
        delete: |p0| unsafe {
            StrongRootAllocatorTestVectorRetainedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StrongRootAllocatorTestVectorRetainedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestVectorOfStructNotRetainedTest {
    pub base: TestWithHeapInternals,
}

impl StrongRootAllocatorTestVectorOfStructNotRetainedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let allocator = StrongRootAllocator::<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>::new(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        rt::scoped!(vector<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped, StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>, v = vector::<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped, StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>>::with_n_and_a(10, allocator));
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let h = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                10,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            (*vector::<
                StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped,
                StrongRootAllocator<StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped>,
            >::index_mut(&raw mut v, 7))
            .content = HeapObject::ptr(h.arrow().arrow().arrow() as *const HeapObject);
            let l = Utils::fixed_array_to_local_direct_handle(h);
            PersistentBase::<FixedArray>::reset_with_isolate(
                &raw mut weak.base,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::set_weak(&raw mut weak.base);
        }
        {
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                        138,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_VECTOR_OF_STRUCT_NOT_RETAINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_vector_of_struct_not_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_VECTOR_OF_STRUCT_NOT_RETAINED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"VectorOfStructNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                113,
            ))
            .0,
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrStrongRootAllocatorTestVectorOfStructNotRetainedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<StrongRootAllocatorTestVectorOfStructNotRetainedTest>,
                    UniquePtrStrongRootAllocatorTestVectorOfStructNotRetainedTest,
                >(TestFactoryImpl::<
                    StrongRootAllocatorTestVectorOfStructNotRetainedTest,
                >::new_strong_root_allocator_test_vector_of_struct_not_retained_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestVectorOfStructNotRetainedTestTestBodyWrapped {
    pub content: usize,
}

impl StrongRootAllocatorTestVectorOfStructNotRetainedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            rt::table!(STRONG_ROOT_ALLOCATOR_TEST_VECTOR_OF_STRUCT_NOT_RETAINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestVectorOfStructNotRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest),
    pub setup:
        unsafe fn(*mut StrongRootAllocatorTestVectorOfStructNotRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_VECTOR_OF_STRUCT_NOT_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestVectorOfStructNotRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTestVectorOfStructNotRetainedTestVtable {
        destroy: StrongRootAllocatorTestVectorOfStructNotRetainedTest::destroy,
        delete: |p0| unsafe {
            StrongRootAllocatorTestVectorOfStructNotRetainedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StrongRootAllocatorTestVectorOfStructNotRetainedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestListNotRetainedTest {
    pub base: TestWithHeapInternals,
}

impl StrongRootAllocatorTestListNotRetainedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let allocator =
            StrongRootAllocatorUsize::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        rt::object!(list = list::<usize, StrongRootAllocatorUsize>::construct_with_a(&raw const allocator));
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let h = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                10,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            list::<usize, StrongRootAllocatorUsize>::push_back(
                list,
                &mut HeapObject::ptr(h.arrow().arrow().arrow() as *const HeapObject),
            );
            let l = Utils::fixed_array_to_local_direct_handle(h);
            PersistentBase::<FixedArray>::reset_with_isolate(
                &raw mut weak.base,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::set_weak(&raw mut weak.base);
        }
        {
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                        162,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_LIST_NOT_RETAINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_list_not_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_LIST_NOT_RETAINED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ListNotRetained".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 141)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 141), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 141), UniquePtrStrongRootAllocatorTestListNotRetainedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StrongRootAllocatorTestListNotRetainedTest>, UniquePtrStrongRootAllocatorTestListNotRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestListNotRetainedTest>::new_strong_root_allocator_test_list_not_retained_test())).0) as *mut TestFactoryBase)
    };
}

impl StrongRootAllocatorTestListNotRetainedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(STRONG_ROOT_ALLOCATOR_TEST_LIST_NOT_RETAINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestListNotRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestListNotRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_LIST_NOT_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestListNotRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTestListNotRetainedTestVtable {
        destroy: StrongRootAllocatorTestListNotRetainedTest::destroy,
        delete: |p0| unsafe {
            StrongRootAllocatorTestListNotRetainedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StrongRootAllocatorTestListNotRetainedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestSetNotRetainedTest {
    pub base: TestWithHeapInternals,
}

impl StrongRootAllocatorTestSetNotRetainedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        let allocator =
            StrongRootAllocatorUsize::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        rt::object!(
            SetUsizeStrongRootAllocator,
            s = SetUsizeStrongRootAllocator::construct_with_a::<*const StrongRootAllocatorUsize>(&raw const allocator)
        );
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let h = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                10,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            SetUsizeStrongRootAllocator::insert_usize(
                s,
                &mut HeapObject::ptr(h.arrow().arrow().arrow() as *const HeapObject),
            );
            let l = Utils::fixed_array_to_local_direct_handle(h);
            PersistentBase::<FixedArray>::reset_with_isolate(
                &raw mut weak.base,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::set_weak(&raw mut weak.base);
        }
        {
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                        187,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_SET_NOT_RETAINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_set_not_retained_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_SET_NOT_RETAINED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SetNotRetained".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 165)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 165), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 165), UniquePtrStrongRootAllocatorTestSetNotRetainedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StrongRootAllocatorTestSetNotRetainedTest>, UniquePtrStrongRootAllocatorTestSetNotRetainedTest>(TestFactoryImpl::<StrongRootAllocatorTestSetNotRetainedTest>::new_strong_root_allocator_test_set_not_retained_test())).0) as *mut TestFactoryBase)
    };
}

impl StrongRootAllocatorTestSetNotRetainedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(STRONG_ROOT_ALLOCATOR_TEST_SET_NOT_RETAINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestSetNotRetainedTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestSetNotRetainedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_SET_NOT_RETAINED_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestSetNotRetainedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTestSetNotRetainedTestVtable {
        destroy: StrongRootAllocatorTestSetNotRetainedTest::destroy,
        delete: |p0| unsafe {
            StrongRootAllocatorTestSetNotRetainedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StrongRootAllocatorTestSetNotRetainedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestLocalVectorTest {
    pub base: TestWithHeapInternals,
}

impl StrongRootAllocatorTestLocalVectorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        rt::scoped!(Global<FixedArray>, weak = Global::<FixedArray>::new());
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            // LocalVector uses the StrongRootAllocator for its backing store.
            rt::scoped!(
                LocalVector<FixedArray>,
                v = LocalVector::<FixedArray>::with_n(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    10
                )
            );
            {
                rt::object!(
                    inner_scope = EscapableHandleScope::construct(WithIsolateMixin::<
                        WithCppHeap<TestWithPlatform>,
                        { CountersMode::NoCounters as u32 },
                    >::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ))
                );
                let h = DirectHandle::<fixed_array::FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ) as *mut FactoryBase<Factory>,
                    10,
                    AllocationType::Old,
                    AllocationHint::new(),
                ));
                let l = Utils::fixed_array_to_local_direct_handle(h);
                PersistentBase::<FixedArray>::reset_with_isolate(
                    &raw mut weak.base,
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                    &raw const l,
                );
                PersistentBase::<FixedArray>::set_weak(&raw mut weak.base);
                *LocalVector::<FixedArray>::index(&raw mut v, 7) =
                    EscapableHandleScope::escape::<FixedArray>(inner_scope, l);
            }
            {
                rt::object!(
                    no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                        TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                    )
                );
                TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                            213,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak.IsEmpty()".as_ptr(),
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
        }
        {
            rt::object!(
                no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals)
                )
            );
            TestWithHeapInternals::invoke_major_gc(this as *mut TestWithHeapInternals);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(weak.base.base.is_empty()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/strong-root-allocator-unittest.cc"),
                        220,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static STRONG_ROOT_ALLOCATOR_TEST_LOCAL_VECTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_strong_root_allocator_test_local_vector_test_test_info() {
    *STRONG_ROOT_ALLOCATOR_TEST_LOCAL_VECTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LocalVector".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 190)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 190), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(), 190), UniquePtrStrongRootAllocatorTestLocalVectorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<StrongRootAllocatorTestLocalVectorTest>, UniquePtrStrongRootAllocatorTestLocalVectorTest>(TestFactoryImpl::<StrongRootAllocatorTestLocalVectorTest>::new_strong_root_allocator_test_local_vector_test())).0) as *mut TestFactoryBase)
    };
}

impl StrongRootAllocatorTestLocalVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(STRONG_ROOT_ALLOCATOR_TEST_LOCAL_VECTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTestLocalVectorTestVtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub delete: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub set_up: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub tear_down: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub test_body: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest),
    pub setup: unsafe fn(*mut StrongRootAllocatorTestLocalVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STRONG_ROOT_ALLOCATOR_TEST_LOCAL_VECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTestLocalVectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTestLocalVectorTestVtable {
        destroy: StrongRootAllocatorTestLocalVectorTest::destroy,
        delete: |p0| unsafe {
            StrongRootAllocatorTestLocalVectorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StrongRootAllocatorTestLocalVectorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
