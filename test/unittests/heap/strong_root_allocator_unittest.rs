// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/strong-root-allocator-unittest.cc

use crate::include::v8_data::FixedArray;
use crate::include::v8_internal::StrongRootAllocator;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, LocalVector};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3836_33836, __Cr_unique_ptr_f213_495cdcc4136bf213, __Cr_unique_ptr_f5d1_ef5d1, make_unique_T_712,
    unique_ptr_3aab, unique_ptr_6d50, unique_ptr_7bfc, unique_ptr_b4e7,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{__Cr_vector_e8887, vector_Wrapped_574a};
use crate::lib::list::__Cr_list_f801f;
use crate::lib::set::set_usize_less_usize_85da;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, StrongRootAllocator_usize};
use crate::src::objects::heap_object::HeapObject;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternals;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct StrongRootAllocatorTest_AddressRetained_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_AddressRetained_Test_vtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTest_AddressRetained_Test),
    pub delete: unsafe fn(*mut StrongRootAllocatorTest_AddressRetained_Test),
    pub SetUp: unsafe fn(*mut StrongRootAllocatorTest_AddressRetained_Test),
    pub TearDown: unsafe fn(*mut StrongRootAllocatorTest_AddressRetained_Test),
    pub TestBody: unsafe fn(*mut StrongRootAllocatorTest_AddressRetained_Test),
    pub Setup: unsafe fn(*mut StrongRootAllocatorTest_AddressRetained_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StrongRootAllocatorTest_AddressRetained_Test_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTest_AddressRetained_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTest_AddressRetained_Test_vtable {
        destroy: StrongRootAllocatorTest_AddressRetained_Test::dtor,
        delete: |p0| unsafe {
            StrongRootAllocatorTest_AddressRetained_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StrongRootAllocatorTest_AddressRetained_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StrongRootAllocatorTest_AddressRetained_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_AddressRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut weak = Global::<FixedArray>::new();
        let _weak = rt::guard(&raw mut weak);
        let mut allocator =
            StrongRootAllocator_usize::new_Heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let allocated = StrongRootAllocator_usize::allocate(&raw mut allocator, 10);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 10, allocation_type::kOld, AllocationHint::new()));
            *allocated.add(7) =
                HeapObject::ptr(h.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase::<FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::SetWeak(&raw mut weak.base);
        }
        {
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        40,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        StrongRootAllocator_usize::deallocate(&raw mut allocator, allocated, 10);
        {
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning_2 = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        48,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static StrongRootAllocatorTest_AddressRetained_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StrongRootAllocatorTest_AddressRetained_Test_test_info_() {
    *StrongRootAllocatorTest_AddressRetained_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f213_495cdcc4136bf213);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddressRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                19,
            ),
            __Cr_unique_ptr_f213_495cdcc4136bf213::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StrongRootAllocatorTest_AddressRetained_Test>>(
                    TestFactoryImpl::<StrongRootAllocatorTest_AddressRetained_Test>::internal_new_8d367(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_AddressRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_StructNotRetained_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_StructNotRetained_Test_vtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTest_StructNotRetained_Test),
    pub delete: unsafe fn(*mut StrongRootAllocatorTest_StructNotRetained_Test),
    pub SetUp: unsafe fn(*mut StrongRootAllocatorTest_StructNotRetained_Test),
    pub TearDown: unsafe fn(*mut StrongRootAllocatorTest_StructNotRetained_Test),
    pub TestBody: unsafe fn(*mut StrongRootAllocatorTest_StructNotRetained_Test),
    pub Setup:
        unsafe fn(*mut StrongRootAllocatorTest_StructNotRetained_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StrongRootAllocatorTest_StructNotRetained_Test_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTest_StructNotRetained_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTest_StructNotRetained_Test_vtable {
        destroy: StrongRootAllocatorTest_StructNotRetained_Test::dtor,
        delete: |p0| unsafe {
            StrongRootAllocatorTest_StructNotRetained_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StrongRootAllocatorTest_StructNotRetained_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StrongRootAllocatorTest_StructNotRetained_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_StructNotRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut weak = Global::<FixedArray>::new();
        let _weak = rt::guard(&raw mut weak);
        let mut allocator = StrongRootAllocator::<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>::new(
            TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
        );
        let allocated =
            allocator::<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>::__Cr_allocate_usize_4c8a3(
                &raw mut allocator as *mut allocator<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>,
                10,
            );
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 10, allocation_type::kOld, AllocationHint::new()));
            (*allocated.add(7)).content =
                HeapObject::ptr(h.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase::<FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::SetWeak(&raw mut weak.base);
        }
        {
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
        allocator::<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>::__Cr_deallocate_T_usize_9d1a1(
            &raw mut allocator as *mut allocator<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>,
            allocated,
            10,
        );
    }
}

pub static StrongRootAllocatorTest_StructNotRetained_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StrongRootAllocatorTest_StructNotRetained_Test_test_info_() {
    *StrongRootAllocatorTest_StructNotRetained_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f5d1_ef5d1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StructNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                51,
            ),
            __Cr_unique_ptr_f5d1_ef5d1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StrongRootAllocatorTest_StructNotRetained_Test>>(
                    TestFactoryImpl::<StrongRootAllocatorTest_StructNotRetained_Test>::internal_new_2092a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_StructNotRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped {
    pub content: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_VectorRetained_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_VectorRetained_Test_vtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTest_VectorRetained_Test),
    pub delete: unsafe fn(*mut StrongRootAllocatorTest_VectorRetained_Test),
    pub SetUp: unsafe fn(*mut StrongRootAllocatorTest_VectorRetained_Test),
    pub TearDown: unsafe fn(*mut StrongRootAllocatorTest_VectorRetained_Test),
    pub TestBody: unsafe fn(*mut StrongRootAllocatorTest_VectorRetained_Test),
    pub Setup: unsafe fn(*mut StrongRootAllocatorTest_VectorRetained_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StrongRootAllocatorTest_VectorRetained_Test_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTest_VectorRetained_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTest_VectorRetained_Test_vtable {
        destroy: StrongRootAllocatorTest_VectorRetained_Test::dtor,
        delete: |p0| unsafe {
            StrongRootAllocatorTest_VectorRetained_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StrongRootAllocatorTest_VectorRetained_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StrongRootAllocatorTest_VectorRetained_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_VectorRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut weak = Global::<FixedArray>::new();
        let _weak = rt::guard(&raw mut weak);
        {
            let allocator =
                StrongRootAllocator_usize::new_Heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
            rt::local!(v, __Cr_vector_e8887<usize, StrongRootAllocator_usize>);
            __Cr_vector_e8887::<usize, StrongRootAllocator_usize>::ctor_StrongRootAllocator_usize_ref(v, 10, allocator);
            let _v = rt::guard(v);
            {
                let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
                let h =
                    DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(
                        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                            WithInternalIsolateMixin::<
                                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                            >::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                                this as *const WithInternalIsolateMixin<
                                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                                >,
                            ) as *mut FactoryBase<Factory>,
                            10,
                            allocation_type::kOld,
                            AllocationHint::new(),
                        ),
                    );
                *__Cr_vector_e8887::<usize, StrongRootAllocator_usize>::op_index(v, 7) =
                    HeapObject::ptr(h.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
                let l = Utils::FixedArrayToLocal(h);
                PersistentBase::<FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
                    &raw mut weak.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    &raw const l,
                );
                PersistentBase::<FixedArray>::SetWeak(&raw mut weak.base);
            }
            {
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    no_stack_scanning,
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                );
                let _no_stack_scanning = rt::guard(no_stack_scanning);
                TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                                __size_: 59,
                                _of: std::marker::PhantomData,
                            },
                            103,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning_2 = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static StrongRootAllocatorTest_VectorRetained_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StrongRootAllocatorTest_VectorRetained_Test_test_info_() {
    *StrongRootAllocatorTest_VectorRetained_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3aab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_3aab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StrongRootAllocatorTest_VectorRetained_Test>>(
                    TestFactoryImpl::<StrongRootAllocatorTest_VectorRetained_Test>::internal_new_f76fc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_VectorRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_VectorOfStructNotRetained_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_VectorOfStructNotRetained_Test_vtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test),
    pub delete: unsafe fn(*mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test),
    pub SetUp: unsafe fn(*mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test),
    pub TearDown: unsafe fn(*mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test),
    pub TestBody: unsafe fn(*mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test),
    pub Setup: unsafe fn(
        *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StrongRootAllocatorTest_VectorOfStructNotRetained_Test_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTest_VectorOfStructNotRetained_Test_vtable {
        destroy: StrongRootAllocatorTest_VectorOfStructNotRetained_Test::dtor,
        delete: |p0| unsafe {
            StrongRootAllocatorTest_VectorOfStructNotRetained_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StrongRootAllocatorTest_VectorOfStructNotRetained_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StrongRootAllocatorTest_VectorOfStructNotRetained_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_VectorOfStructNotRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut weak = Global::<FixedArray>::new();
        let _weak = rt::guard(&raw mut weak);
        let allocator =
            StrongRootAllocator::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>::new(
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
        rt::local!(v, vector_Wrapped_574a);
        vector_Wrapped_574a::ctor_usize_StrongRootAllocator_Wrapped_ref(v, 10, allocator);
        let _v = rt::guard(v);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 10, allocation_type::kOld, AllocationHint::new()));
            (*vector_Wrapped_574a::op_index(v, 7)).content =
                HeapObject::ptr(h.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase::<FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::SetWeak(&raw mut weak.base);
        }
        {
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static StrongRootAllocatorTest_VectorOfStructNotRetained_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StrongRootAllocatorTest_VectorOfStructNotRetained_Test_test_info_() {
    *StrongRootAllocatorTest_VectorOfStructNotRetained_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b4e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorOfStructNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_b4e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StrongRootAllocatorTest_VectorOfStructNotRetained_Test>>(
                    TestFactoryImpl::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test>::internal_new_4dfb7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_VectorOfStructNotRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped {
    pub content: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_ListNotRetained_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_ListNotRetained_Test_vtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTest_ListNotRetained_Test),
    pub delete: unsafe fn(*mut StrongRootAllocatorTest_ListNotRetained_Test),
    pub SetUp: unsafe fn(*mut StrongRootAllocatorTest_ListNotRetained_Test),
    pub TearDown: unsafe fn(*mut StrongRootAllocatorTest_ListNotRetained_Test),
    pub TestBody: unsafe fn(*mut StrongRootAllocatorTest_ListNotRetained_Test),
    pub Setup: unsafe fn(*mut StrongRootAllocatorTest_ListNotRetained_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StrongRootAllocatorTest_ListNotRetained_Test_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTest_ListNotRetained_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTest_ListNotRetained_Test_vtable {
        destroy: StrongRootAllocatorTest_ListNotRetained_Test::dtor,
        delete: |p0| unsafe {
            StrongRootAllocatorTest_ListNotRetained_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StrongRootAllocatorTest_ListNotRetained_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StrongRootAllocatorTest_ListNotRetained_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_ListNotRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut weak = Global::<FixedArray>::new();
        let _weak = rt::guard(&raw mut weak);
        let allocator =
            StrongRootAllocator_usize::new_Heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        rt::local!(list, __Cr_list_f801f<usize, StrongRootAllocator_usize>);
        __Cr_list_f801f::<usize, StrongRootAllocator_usize>::ctor_StrongRootAllocator_usize_ref(
            list,
            &raw const allocator,
        );
        let _list = rt::guard(list);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 10, allocation_type::kOld, AllocationHint::new()));
            __Cr_list_f801f::<usize, StrongRootAllocator_usize>::push_back_usize_ref(
                list,
                &mut HeapObject::ptr(h.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            );
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase::<FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::SetWeak(&raw mut weak.base);
        }
        {
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static StrongRootAllocatorTest_ListNotRetained_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StrongRootAllocatorTest_ListNotRetained_Test_test_info_() {
    *StrongRootAllocatorTest_ListNotRetained_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bfc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ListNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_7bfc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StrongRootAllocatorTest_ListNotRetained_Test>>(
                    TestFactoryImpl::<StrongRootAllocatorTest_ListNotRetained_Test>::internal_new_3e830(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_ListNotRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_SetNotRetained_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_SetNotRetained_Test_vtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTest_SetNotRetained_Test),
    pub delete: unsafe fn(*mut StrongRootAllocatorTest_SetNotRetained_Test),
    pub SetUp: unsafe fn(*mut StrongRootAllocatorTest_SetNotRetained_Test),
    pub TearDown: unsafe fn(*mut StrongRootAllocatorTest_SetNotRetained_Test),
    pub TestBody: unsafe fn(*mut StrongRootAllocatorTest_SetNotRetained_Test),
    pub Setup: unsafe fn(*mut StrongRootAllocatorTest_SetNotRetained_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StrongRootAllocatorTest_SetNotRetained_Test_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTest_SetNotRetained_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTest_SetNotRetained_Test_vtable {
        destroy: StrongRootAllocatorTest_SetNotRetained_Test::dtor,
        delete: |p0| unsafe {
            StrongRootAllocatorTest_SetNotRetained_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StrongRootAllocatorTest_SetNotRetained_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StrongRootAllocatorTest_SetNotRetained_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_SetNotRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut weak = Global::<FixedArray>::new();
        let _weak = rt::guard(&raw mut weak);
        let allocator =
            StrongRootAllocator_usize::new_Heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        rt::local!(s, set_usize_less_usize_85da);
        set_usize_less_usize_85da::ctor_StrongRootAllocator_usize_ref(s, &raw const allocator);
        let _s = rt::guard(s);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, 10, allocation_type::kOld, AllocationHint::new()));
            set_usize_less_usize_85da::__Cr_insert_usize_ref_be524(
                s,
                &mut HeapObject::ptr(h.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            );
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase::<FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase::<FixedArray>::SetWeak(&raw mut weak.base);
        }
        {
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        187,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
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
    }
}

pub static StrongRootAllocatorTest_SetNotRetained_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StrongRootAllocatorTest_SetNotRetained_Test_test_info_() {
    *StrongRootAllocatorTest_SetNotRetained_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d50);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                165,
            ),
            unique_ptr_6d50::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StrongRootAllocatorTest_SetNotRetained_Test>>(
                    TestFactoryImpl::<StrongRootAllocatorTest_SetNotRetained_Test>::internal_new_fd516(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_SetNotRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_LocalVector_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorTest_LocalVector_Test_vtable {
    pub destroy: unsafe fn(*mut StrongRootAllocatorTest_LocalVector_Test),
    pub delete: unsafe fn(*mut StrongRootAllocatorTest_LocalVector_Test),
    pub SetUp: unsafe fn(*mut StrongRootAllocatorTest_LocalVector_Test),
    pub TearDown: unsafe fn(*mut StrongRootAllocatorTest_LocalVector_Test),
    pub TestBody: unsafe fn(*mut StrongRootAllocatorTest_LocalVector_Test),
    pub Setup: unsafe fn(*mut StrongRootAllocatorTest_LocalVector_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StrongRootAllocatorTest_LocalVector_Test_VTABLE: rt::Const<(
    rt::VTable<StrongRootAllocatorTest_LocalVector_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StrongRootAllocatorTest_LocalVector_Test_vtable {
        destroy: StrongRootAllocatorTest_LocalVector_Test::dtor,
        delete: |p0| unsafe {
            StrongRootAllocatorTest_LocalVector_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StrongRootAllocatorTest_LocalVector_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StrongRootAllocatorTest_LocalVector_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_LocalVector_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let mut weak = Global::<FixedArray>::new();
        let _weak = rt::guard(&raw mut weak);
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            // LocalVector uses the StrongRootAllocator for its backing store.
            rt::local!(v, LocalVector<FixedArray>);
            LocalVector::<FixedArray>::ctor_Isolate_ptr(
                v,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                10,
            );
            let _v = rt::guard(v);
            {
                rt::local!(inner_scope, EscapableHandleScope);
                EscapableHandleScope::ctor(
                    inner_scope,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                );
                let _inner_scope = rt::guard(inner_scope);
                let h =
                    DirectHandle::<crate::src::objects::fixed_array::FixedArray>::internal_new_T_674_f08ef(
                        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                            WithInternalIsolateMixin::<
                                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                            >::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(
                                this as *const WithInternalIsolateMixin<
                                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                                >,
                            ) as *mut FactoryBase<Factory>,
                            10,
                            allocation_type::kOld,
                            AllocationHint::new(),
                        ),
                    );
                let l = Utils::FixedArrayToLocal(h);
                PersistentBase::<FixedArray>::v8_Reset_Isolate_ptr_T_465_379b9(
                    &raw mut weak.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    &raw const l,
                );
                PersistentBase::<FixedArray>::SetWeak(&raw mut weak.base);
                *LocalVector::<FixedArray>::op_index(v, 7) = EscapableHandleScope::Escape::<FixedArray>(inner_scope, l);
            }
            {
                rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    no_stack_scanning,
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                );
                let _no_stack_scanning = rt::guard(no_stack_scanning);
                TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                                __size_: 59,
                                _of: std::marker::PhantomData,
                            },
                            213,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning_2 = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(weak.base.base.IsEmpty()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        220,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static StrongRootAllocatorTest_LocalVector_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StrongRootAllocatorTest_LocalVector_Test_test_info_() {
    *StrongRootAllocatorTest_LocalVector_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_3836_33836);
            <basic_string<i8>>::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LocalVector".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        190,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithHeapInternals(),
                SuiteApiResolver::<TestWithHeapInternals>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                    190,
                ),
                SuiteApiResolver::<TestWithHeapInternals>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                    190,
                ),
                __Cr_unique_ptr_3836_33836::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<StrongRootAllocatorTest_LocalVector_Test>>(
                        TestFactoryImpl::<StrongRootAllocatorTest_LocalVector_Test>::internal_new_499d4(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl StrongRootAllocatorTest_LocalVector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}
