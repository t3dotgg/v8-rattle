// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/strong-root-allocator-unittest.cc

use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope};
use crate::include::v8_persistent_handle::{Global_FixedArray, PersistentBase_FixedArray};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::copies::lib::__vector::vector::vector_usize_StrongRootAllocator_usize;
use crate::src::handles::handles::DirectHandle_FixedArray;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, StrongRootAllocator_usize};
use crate::src::objects::heap_object::HeapObject;
use crate::test_::unittests::copies::include::v8_internal::{
    internal_StrongRootAllocator_Wrapped_5b13c, internal_StrongRootAllocator_Wrapped_5e260,
};
use crate::test_::unittests::copies::include::v8_local_handle::LocalVector_FixedArray;
use crate::test_::unittests::copies::lib::__memory::allocator::__Cr_allocator_Wrapped_828e5;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3836_33836, __Cr_unique_ptr_f213_495cdcc4136bf213, __Cr_unique_ptr_f5d1_ef5d1, make_unique_28c5,
    make_unique_593c, make_unique_8b77, make_unique_d824, make_unique_dd5e, make_unique_eac8, make_unique_f1a8,
    unique_ptr_3aab, unique_ptr_6d50, unique_ptr_7bfc, unique_ptr_b4e7,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Wrapped_574a;
use crate::test_::unittests::copies::lib::list::list_usize_StrongRootAllocator_usize;
use crate::test_::unittests::copies::lib::set::set_usize_less_usize_85da;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternals, SuiteApiResolver_TestWithHeapInternals,
};
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin_091f, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin_0583,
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
    CodeLocation, TestFactoryBase,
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
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_AddressRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut weak = Global_FixedArray::new();
        let _weak = rt::guard(&raw mut weak);
        let mut allocator =
            StrongRootAllocator_usize::new_Heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let allocated = StrongRootAllocator_usize::allocate(&raw mut allocator, 10);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            *allocated.add(7) = HeapObject::ptr(&raw const (*h.op_arrow().op_arrow().op_arrow()).base.base.base);
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase_FixedArray::SetWeak(&raw mut weak.base);
        }
        {
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        40,
                        string::to_string_view({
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
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning_2 = rt::guard(&raw mut no_stack_scanning);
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
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        48,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f213_495cdcc4136bf213);
        string::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddressRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                19,
            ),
            __Cr_unique_ptr_f213_495cdcc4136bf213::release({
                *t_4.p() = make_unique_eac8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_AddressRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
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
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_StructNotRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut weak = Global_FixedArray::new();
        let _weak = rt::guard(&raw mut weak);
        let mut allocator = internal_StrongRootAllocator_Wrapped_5b13c::new_Heap(TestWithHeapInternals::heap(
            this as *const TestWithHeapInternals,
        ));
        let allocated =
            __Cr_allocator_Wrapped_828e5::allocate(&raw mut allocator as *mut __Cr_allocator_Wrapped_828e5, 10);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            (*allocated.add(7)).content =
                HeapObject::ptr(&raw const (*h.op_arrow().op_arrow().op_arrow()).base.base.base);
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase_FixedArray::SetWeak(&raw mut weak.base);
        }
        {
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        76,
                        string::to_string_view({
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
        __Cr_allocator_Wrapped_828e5::deallocate(
            &raw mut allocator as *mut __Cr_allocator_Wrapped_828e5,
            allocated,
            10,
        );
    }
}

pub static StrongRootAllocatorTest_StructNotRetained_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StrongRootAllocatorTest_StructNotRetained_Test_test_info_() {
    *StrongRootAllocatorTest_StructNotRetained_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f5d1_ef5d1);
        string::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StructNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                51,
            ),
            __Cr_unique_ptr_f5d1_ef5d1::release({
                *t_4.p() = make_unique_dd5e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_StructNotRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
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
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_VectorRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut weak = Global_FixedArray::new();
        let _weak = rt::guard(&raw mut weak);
        {
            let allocator =
                StrongRootAllocator_usize::new_Heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
            let mut v = rt::room!(vector_usize_StrongRootAllocator_usize);
            vector_usize_StrongRootAllocator_usize::ctor(&raw mut v, 10, allocator);
            let _v = rt::guard(&raw mut v);
            {
                let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )));
                let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                    WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                        as *mut FactoryBase_Factory,
                    10,
                    allocation_type::kOld,
                    AllocationHint::new(),
                ));
                *vector_usize_StrongRootAllocator_usize::op_index(&raw mut v, 7) =
                    HeapObject::ptr(&raw const (*h.op_arrow().op_arrow().op_arrow()).base.base.base);
                let l = Utils::FixedArrayToLocal(h);
                PersistentBase_FixedArray::Reset_FixedArray(
                    &raw mut weak.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    &raw const l,
                );
                PersistentBase_FixedArray::SetWeak(&raw mut weak.base);
            }
            {
                let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    &raw mut no_stack_scanning,
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                );
                let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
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
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                                __size_: 59,
                            },
                            103,
                            string::to_string_view({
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
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning_2 = rt::guard(&raw mut no_stack_scanning);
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
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        110,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3aab);
        string::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_3aab::release({
                *t_4.p() = make_unique_593c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_VectorRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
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
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_VectorOfStructNotRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut weak = Global_FixedArray::new();
        let _weak = rt::guard(&raw mut weak);
        let allocator = internal_StrongRootAllocator_Wrapped_5e260::new_Heap(TestWithHeapInternals::heap(
            this as *const TestWithHeapInternals,
        ));
        let mut v = rt::room!(vector_Wrapped_574a);
        vector_Wrapped_574a::ctor(&raw mut v, 10, allocator);
        let _v = rt::guard(&raw mut v);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            (*vector_Wrapped_574a::op_index(&raw mut v, 7)).content =
                HeapObject::ptr(&raw const (*h.op_arrow().op_arrow().op_arrow()).base.base.base);
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase_FixedArray::SetWeak(&raw mut weak.base);
        }
        {
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        138,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b4e7);
        string::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VectorOfStructNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_b4e7::release({
                *t_4.p() = make_unique_d824();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_VectorOfStructNotRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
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
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_ListNotRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut weak = Global_FixedArray::new();
        let _weak = rt::guard(&raw mut weak);
        let allocator =
            StrongRootAllocator_usize::new_Heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let mut list = rt::room!(list_usize_StrongRootAllocator_usize);
        list_usize_StrongRootAllocator_usize::ctor(&raw mut list, &raw const allocator);
        let _list = rt::guard(&raw mut list);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            list_usize_StrongRootAllocator_usize::push_back(
                &raw mut list,
                &mut HeapObject::ptr(&raw const (*h.op_arrow().op_arrow().op_arrow()).base.base.base),
            );
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase_FixedArray::SetWeak(&raw mut weak.base);
        }
        {
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        162,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7bfc);
        string::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ListNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_7bfc::release({
                *t_4.p() = make_unique_f1a8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_ListNotRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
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
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_SetNotRetained_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut weak = Global_FixedArray::new();
        let _weak = rt::guard(&raw mut weak);
        let allocator =
            StrongRootAllocator_usize::new_Heap(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let mut s = rt::room!(set_usize_less_usize_85da);
        set_usize_less_usize_85da::ctor(&raw mut s, &raw const allocator);
        let _s = rt::guard(&raw mut s);
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                10,
                allocation_type::kOld,
                AllocationHint::new(),
            ));
            set_usize_less_usize_85da::insert(
                &raw mut s,
                &mut HeapObject::ptr(&raw const (*h.op_arrow().op_arrow().op_arrow()).base.base.base),
            );
            let l = Utils::FixedArrayToLocal(h);
            PersistentBase_FixedArray::Reset_FixedArray(
                &raw mut weak.base,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const l,
            );
            PersistentBase_FixedArray::SetWeak(&raw mut weak.base);
        }
        {
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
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
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        187,
                        string::to_string_view({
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d50);
        string::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetNotRetained".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                165,
            ),
            unique_ptr_6d50::release({
                *t_4.p() = make_unique_8b77();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_SetNotRetained_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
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
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const StrongRootAllocatorTest_LocalVector_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(
            &raw mut manual_gc_scope,
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let mut weak = Global_FixedArray::new();
        let _weak = rt::guard(&raw mut weak);
        {
            let _outer_scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            // LocalVector uses the StrongRootAllocator for its backing store.
            let mut v = rt::room!(LocalVector_FixedArray);
            LocalVector_FixedArray::ctor(
                &raw mut v,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                10,
            );
            let _v = rt::guard(&raw mut v);
            {
                let mut inner_scope = rt::room!(EscapableHandleScope);
                EscapableHandleScope::ctor(
                    &raw mut inner_scope,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                );
                let _inner_scope = rt::guard(&raw mut inner_scope);
                let h = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                    WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                        as *mut FactoryBase_Factory,
                    10,
                    allocation_type::kOld,
                    AllocationHint::new(),
                ));
                let l = Utils::FixedArrayToLocal(h);
                PersistentBase_FixedArray::Reset_FixedArray(
                    &raw mut weak.base,
                    WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                        this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    ),
                    &raw const l,
                );
                PersistentBase_FixedArray::SetWeak(&raw mut weak.base);
                *LocalVector_FixedArray::op_index(&raw mut v, 7) =
                    EscapableHandleScope::Escape_FixedArray(&raw mut inner_scope, l);
            }
            {
                let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    &raw mut no_stack_scanning,
                    TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
                );
                let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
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
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                                __size_: 59,
                            },
                            213,
                            string::to_string_view({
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
            let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                &raw mut no_stack_scanning,
                TestWithHeapInternals::heap(this as *const TestWithHeapInternals),
            );
            let _no_stack_scanning_2 = rt::guard(&raw mut no_stack_scanning);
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
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            __size_: 59,
                        },
                        220,
                        string::to_string_view({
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
    *StrongRootAllocatorTest_LocalVector_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3836_33836);
        string::ctor_0(t_1.p(), c"StrongRootAllocatorTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LocalVector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    190,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                190,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/strong-root-allocator-unittest.cc".as_ptr(),
                190,
            ),
            __Cr_unique_ptr_3836_33836::release({
                *t_4.p() = make_unique_28c5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StrongRootAllocatorTest_LocalVector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}
