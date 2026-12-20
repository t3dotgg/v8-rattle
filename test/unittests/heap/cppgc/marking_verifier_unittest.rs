// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/marking-verifier-unittest.cc

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::{BasicMember_9364, BasicMember_GCed_3332, BasicMember_GCed_adc7};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_742d_4742d, __Cr_unique_ptr_dcc9_fdcc9, make_unique_T_712, unique_ptr_17cd, unique_ptr_24e4,
    unique_ptr_304a, unique_ptr_89c3, unique_ptr_DeathTest, unique_ptr_cfd2, unique_ptr_e0dd,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{GCConfig, collection_type};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::marking_verifier::{MarkingVerifier, MarkingVerifierBase};
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_08f4, MakeGarbageCollected_Holder_GCedWithCallbackAndChild,
    cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_a75de,
    cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_0472d, __Cr_source_location___impl_value_363b4,
    __Cr_source_location___impl_value_57e1f, __Cr_source_location___impl_value_73391,
    __Cr_source_location___impl_value_b6791,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_MarkingVerifierDeathTest, GetTypeId_MarkingVerifierTest,
};
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTest),
    pub delete: unsafe fn(*mut MarkingVerifierTest),
    pub SetUp: unsafe fn(*mut MarkingVerifierTest),
    pub TearDown: unsafe fn(*mut MarkingVerifierTest),
    pub TestBody: unsafe fn(*mut MarkingVerifierTest),
    pub Setup: unsafe fn(*mut MarkingVerifierTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierTest_VTABLE: rt::Const<(rt::VTable<MarkingVerifierTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingVerifierTest_vtable {
            destroy: MarkingVerifierTest::dtor,
            delete: |p0| unsafe {
                MarkingVerifierTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MarkingVerifierTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const MarkingVerifierTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }

    #[inline(never)]
    pub unsafe fn VerifyMarking(
        this: *mut Self,
        heap: *mut HeapBase,
        stack_state: EmbedderStackState,
        expected_marked_bytes: usize,
    ) {
        ObjectAllocator::ResetLinearAllocationBuffers(HeapBase::object_allocator(Heap::internal_From_Heap_ptr_ec67b(
            TestWithHeap::GetHeap(this as *const TestWithHeap),
        ) as *mut HeapBase));
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_2b9ab(
            HeapBase::stack(
                Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(this as *const TestWithHeap)) as *mut HeapBase
            ),
            MarkingVerifierTest_VerifyMarking_Lambda { heap, stack_state, expected_marked_bytes },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_VerifyMarking_Lambda {
    pub heap: *mut HeapBase,
    pub stack_state: EmbedderStackState,
    pub expected_marked_bytes: usize,
}

impl MarkingVerifierTest_VerifyMarking_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::local!(verifier, MarkingVerifier);
        MarkingVerifier::ctor(verifier, (*this).heap, collection_type::kMajor);
        let _verifier = rt::guard(verifier);
        MarkingVerifierBase::Run(
            verifier as *mut MarkingVerifierBase,
            (*this).stack_state,
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd((*this).expected_marked_bytes),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub child_: BasicMember_GCed_3332,
    pub weak_child_: BasicMember_GCed_adc7,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            child_: BasicMember_GCed_3332::internal_new_0c6a5(),
            weak_child_: BasicMember_GCed_adc7::internal_new_0c6a5(),
        }
    }

    #[inline]
    pub unsafe fn SetChild(this: *mut Self, child: *mut Self) {
        BasicMember_GCed_3332::internal_op_assign_T_b2b1d(&raw mut (*this).child_, child);
    }

    #[inline]
    pub unsafe fn SetWeakChild(this: *mut Self, child: *mut Self) {
        BasicMember_GCed_adc7::internal_op_assign_T_b2b1d(&raw mut (*this).weak_child_, child);
    }

    #[inline]
    pub unsafe fn child(this: *const Self) -> *mut Self {
        BasicMember_GCed_3332::internal_Get_const_8bca7(&raw const (*this).child_)
    }

    #[inline]
    pub unsafe fn weak_child(this: *const Self) -> *mut Self {
        BasicMember_GCed_adc7::internal_Get_const_8bca7(&raw const (*this).weak_child_)
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_3332_ref(visitor, &raw const (*this).child_);
        Visitor::Trace_GCed_BasicMember_GCed_adc7_ref(visitor, &raw const (*this).weak_child_);
    }
}

#[inline(never)]
pub unsafe fn access_GCed_ptr(t: *const *mut GCed) -> *mut GCed { rt::load_volatile::<*mut GCed>(t) }

pub unsafe fn MarkHeader(header: *mut HeapObjectHeader) -> bool {
    if HeapObjectHeader::TryMarkAtomic(header) {
        BasePage::IncrementMarkedBytes(
            BasePage::internal_FromPayload_void_ptr_18f29(header as *mut rt::c_void),
            HeapObjectHeader::AllocatedSize_0(header),
        );
        return true;
    }
    false
}

// Following tests should not crash.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test {
    pub base: MarkingVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test),
    pub delete: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test),
    pub SetUp: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test),
    pub TearDown: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test),
    pub TestBody: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test),
    pub Setup: unsafe fn(
        *mut MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test_vtable {
        destroy: MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test::dtor,
        delete: |p0| unsafe {
            MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierTest::ctor(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test_VTABLE.0.0.slots as *const rt::Table;
        // Following tests should not crash.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkHeader(header)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        72,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        MarkingVerifierTest::VerifyMarking(
            this as *mut MarkingVerifierTest,
            Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base))),
            embedder_stack_state::kMayContainHeapPointers,
            HeapObjectHeader::AllocatedSize_0(header),
        );
        access_GCed_ptr(&raw const object);
    }
}

pub static MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test_test_info_() {
    *MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_24e4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoesNotDieOnMarkedOnStackReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTypeId_MarkingVerifierTest(),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_24e4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test>,
                >(TestFactoryImpl::<
                    MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test,
                >::internal_new_874e8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierTest_DoesNotDieOnMarkedOnStackReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierTest::dtor(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnMarkedMember_Test {
    pub base: MarkingVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnMarkedMember_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedMember_Test),
    pub delete: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedMember_Test),
    pub SetUp: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedMember_Test),
    pub TearDown: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedMember_Test),
    pub TestBody: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedMember_Test),
    pub Setup:
        unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedMember_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierTest_DoesNotDieOnMarkedMember_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTest_DoesNotDieOnMarkedMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTest_DoesNotDieOnMarkedMember_Test_vtable {
        destroy: MarkingVerifierTest_DoesNotDieOnMarkedMember_Test::dtor,
        delete: |p0| unsafe {
            MarkingVerifierTest_DoesNotDieOnMarkedMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVerifierTest_DoesNotDieOnMarkedMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVerifierTest_DoesNotDieOnMarkedMember_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierTest::ctor(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVerifierTest_DoesNotDieOnMarkedMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_e0dd2(
            parent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_73391.p() }),
        );
        let _parent = rt::guard(parent);
        let parent_header =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                BasicPersistent::<GCed, StrongPersistentPolicy>::internal_Get_const_4bcfd(parent) as *mut rt::c_void,
            );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkHeader(parent_header)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(parent_header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        GCed::SetChild(
            BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        let child_header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(GCed::child(BasicPersistent::<
            GCed,
            StrongPersistentPolicy,
        >::op_arrow(parent))
            as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkHeader(child_header)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(child_header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        MarkingVerifierTest::VerifyMarking(
            this as *mut MarkingVerifierTest,
            Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base))),
            embedder_stack_state::kNoHeapPointers,
            HeapObjectHeader::AllocatedSize_0(parent_header)
                .wrapping_add(HeapObjectHeader::AllocatedSize_0(child_header)),
        );
    }
}

pub static MarkingVerifierTest_DoesNotDieOnMarkedMember_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVerifierTest_DoesNotDieOnMarkedMember_Test_test_info_() {
    *MarkingVerifierTest_DoesNotDieOnMarkedMember_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17cd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoesNotDieOnMarkedMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_MarkingVerifierTest(),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_17cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingVerifierTest_DoesNotDieOnMarkedMember_Test>>(
                    TestFactoryImpl::<MarkingVerifierTest_DoesNotDieOnMarkedMember_Test>::internal_new_a5d12(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierTest_DoesNotDieOnMarkedMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierTest::dtor(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test {
    pub base: MarkingVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test),
    pub delete: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test),
    pub SetUp: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test),
    pub TearDown: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test),
    pub TestBody: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test),
    pub Setup: unsafe fn(
        *mut MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test_vtable {
        destroy: MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test::dtor,
        delete: |p0| unsafe {
            MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierTest::ctor(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_e0dd2(
            parent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_363b4.p() }),
        );
        let _parent = rt::guard(parent);
        let parent_header =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                BasicPersistent::<GCed, StrongPersistentPolicy>::internal_Get_const_4bcfd(parent) as *mut rt::c_void,
            );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkHeader(parent_header)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(parent_header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        GCed::SetWeakChild(
            BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
        );
        let child_header =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(GCed::weak_child(BasicPersistent::<
                GCed,
                StrongPersistentPolicy,
            >::op_arrow(parent)) as *mut rt::c_void);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkHeader(child_header)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"MarkHeader(child_header)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        MarkingVerifierTest::VerifyMarking(
            this as *mut MarkingVerifierTest,
            Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base))),
            embedder_stack_state::kNoHeapPointers,
            HeapObjectHeader::AllocatedSize_0(parent_header)
                .wrapping_add(HeapObjectHeader::AllocatedSize_0(child_header)),
        );
    }
}

pub static MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test_test_info_() {
    *MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dcc9_fdcc9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoesNotDieOnMarkedWeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_MarkingVerifierTest(),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                89,
            ),
            __Cr_unique_ptr_dcc9_fdcc9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test>>(
                    TestFactoryImpl::<MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test>::internal_new_44dc6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierTest_DoesNotDieOnMarkedWeakMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierTest::dtor(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallback {
    pub _empty: u8,
}

impl GCedWithCallback {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        callback: MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda,
    ) {
        MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda::call(&raw const callback, this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test {
    pub base: MarkingVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test),
    pub delete: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test),
    pub SetUp: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test),
    pub TearDown: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test),
    pub TestBody: unsafe fn(*mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test),
    pub Setup: unsafe fn(
        *mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_vtable {
        destroy: MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test::dtor,
        delete: |p0| unsafe {
            MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierTest::ctor(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_a75de(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda { this_: this },
        );
    }
}

pub static MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_test_info_() {
    *MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_304a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoesNotDieOnInConstructionOnObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTypeId_MarkingVerifierTest(),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_304a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test>,
                >(TestFactoryImpl::<
                    MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test,
                >::internal_new_a7cb9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierTest::dtor(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda {
    pub this_: *mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test,
}

impl MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallback) {
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(obj as *mut rt::c_void);
        rt::check!(MarkHeader(header), V8_Fatal, c"MarkHeader(header)");
        MarkingVerifierTest::VerifyMarking(
            (*this).this_ as *mut MarkingVerifierTest,
            Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                &raw const (*(*this).this_).base.base,
            ))),
            embedder_stack_state::kMayContainHeapPointers,
            HeapObjectHeader::AllocatedSize_0(header),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithCallbackAndChild {
    pub child_: BasicMember_GCed_3332,
}

impl GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn ctor_Lambda(
        this: *mut Self,
        gced: *mut GCed,
        callback: MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda,
    ) {
        BasicMember_GCed_3332::internal_ctor_T_5f805(&raw mut (*this).child_, gced);
        MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda::call(
            &raw const callback,
            this,
        );
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCed_BasicMember_GCed_3332_ref(visitor, &raw const (*this).child_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Holder_GCedWithCallbackAndChild {
    pub object: BasicMember_9364,
}

impl Holder_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { object: BasicMember_9364::internal_new_mutrtcvoid_9c509(std::ptr::null_mut::<rt::c_void>()) }
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_GCedWithCallbackAndChild(visitor, &raw const (*this).object);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test {
    pub base: MarkingVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test),
    pub delete: unsafe fn(*mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test),
    pub SetUp: unsafe fn(*mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test),
    pub TearDown: unsafe fn(*mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test),
    pub TestBody: unsafe fn(*mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test),
    pub Setup: unsafe fn(
        *mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_vtable {
        destroy: MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test::dtor,
        delete: |p0| unsafe {
            MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierTest::ctor(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test: https://crbug.com/v8/10989.
        // GCedWithCallbackAndChild is marked by write barrier and then discarded by
        // FlushNotFullyConstructedObjects because it is already marked.
        rt::local!(persistent, BasicPersistent<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>);
        BasicPersistent::<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>::ctor_Holder_GCedWithCallbackAndChild_ptr(persistent, MakeGarbageCollected_Holder_GCedWithCallbackAndChild(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0472d.p() }));
        let _persistent = rt::guard(persistent);
        let config = GCConfig::PreciseIncrementalConfig();
        Heap::StartIncrementalGarbageCollection(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            config,
        );
        MakeGarbageCollected_08f4(
            TestWithHeap::GetAllocationHandle(&raw const (*this).base.base),
            &mut cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            &mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda {
                persistent,
            },
        );
        MarkerBase::IncrementalMarkingStepForTesting(
            (*TestWithHeap::GetMarkerRef(&raw mut (*this).base.base)).op_arrow(),
            embedder_stack_state::kNoHeapPointers,
        );
        Heap::FinalizeIncrementalGarbageCollectionIfRunning(
            Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base)),
            config,
        );
    }
}

pub static MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_test_info_() {
    *MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0dd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingVerifierTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoesntDieOnInConstructionObjectWithWriteBarrier".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    146,
                );
                t_2.live()
            },
            GetTypeId_MarkingVerifierTest(),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                146,
            ),
            SuiteApiResolver::<MarkingVerifierTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                146,
            ),
            unique_ptr_e0dd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test>,
                >(TestFactoryImpl::<
                    MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test,
                >::internal_new_8db68());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierTest::dtor(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda {
    pub persistent: *mut BasicPersistent<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>,
}

impl MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, obj: *mut GCedWithCallbackAndChild) {
        BasicMember_9364::internal_op_assign_T_b2b1d(
            &raw mut (*BasicPersistent::<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>::op_arrow(
                (*this).persistent,
            ))
            .object,
            obj,
        );
    }
}

// Death tests.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest {
    pub base: MarkingVerifierTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierDeathTest),
    pub delete: unsafe fn(*mut MarkingVerifierDeathTest),
    pub SetUp: unsafe fn(*mut MarkingVerifierDeathTest),
    pub TearDown: unsafe fn(*mut MarkingVerifierDeathTest),
    pub TestBody: unsafe fn(*mut MarkingVerifierDeathTest),
    pub Setup: unsafe fn(*mut MarkingVerifierDeathTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierDeathTest_VTABLE: rt::Const<(rt::VTable<MarkingVerifierDeathTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingVerifierDeathTest_vtable {
            destroy: MarkingVerifierDeathTest::dtor,
            delete: |p0| unsafe {
                MarkingVerifierDeathTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MarkingVerifierDeathTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierTest::ctor(this as *mut MarkingVerifierTest);
        *(this as *mut *const rt::Table) = &raw const MarkingVerifierDeathTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierTest::dtor(this as *mut MarkingVerifierTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test {
    pub base: MarkingVerifierDeathTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test),
    pub delete: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test),
    pub SetUp: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test),
    pub TearDown: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test),
    pub TestBody: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test),
    pub Setup: unsafe fn(
        *mut MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test_vtable {
        destroy: MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test::dtor,
        delete: |p0| unsafe {
            MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierDeathTest::ctor(this as *mut MarkingVerifierDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let object = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base.base,
        ));
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kMayContainHeapPointers, header.AllocatedSize())".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 183, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                MarkingVerifierTest::VerifyMarking(
                                    &raw mut (*this).base.base,
                                    Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                                        &raw const (*this).base.base.base,
                                    ))),
                                    embedder_stack_state::kMayContainHeapPointers,
                                    HeapObjectHeader::AllocatedSize_0(header),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                        183,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
        access_GCed_ptr(&raw const object);
    }
}

pub static MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test_test_info_() {
    *MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_742d_4742d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingVerifierDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DieOnUnmarkedOnStackReference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    176,
                );
                t_2.live()
            },
            GetTypeId_MarkingVerifierDeathTest(),
            SuiteApiResolver::<MarkingVerifierDeathTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<MarkingVerifierDeathTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                176,
            ),
            __Cr_unique_ptr_742d_4742d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test>,
                >(TestFactoryImpl::<
                    MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test,
                >::internal_new_73326());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierDeathTest_DieOnUnmarkedOnStackReference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierDeathTest::dtor(this as *mut MarkingVerifierDeathTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest_DieOnUnmarkedMember_Test {
    pub base: MarkingVerifierDeathTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest_DieOnUnmarkedMember_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedMember_Test),
    pub delete: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedMember_Test),
    pub SetUp: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedMember_Test),
    pub TearDown: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedMember_Test),
    pub TestBody: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedMember_Test),
    pub Setup:
        unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedMember_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierDeathTest_DieOnUnmarkedMember_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierDeathTest_DieOnUnmarkedMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierDeathTest_DieOnUnmarkedMember_Test_vtable {
        destroy: MarkingVerifierDeathTest_DieOnUnmarkedMember_Test::dtor,
        delete: |p0| unsafe {
            MarkingVerifierDeathTest_DieOnUnmarkedMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVerifierDeathTest_DieOnUnmarkedMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVerifierDeathTest_DieOnUnmarkedMember_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierDeathTest::ctor(this as *mut MarkingVerifierDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVerifierDeathTest_DieOnUnmarkedMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_e0dd2(
            parent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b6791.p() }),
        );
        let _parent = rt::guard(parent);
        let parent_header =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(parent) as *mut rt::c_void,
            );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(parent_header)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        190,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parent_header.TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        GCed::SetChild(
            BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base.base,
            )),
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_5, Matcher_string_ref);
                    !DeathTest::Create(c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kNoHeapPointers, parent_header.AllocatedSize())".as_ptr(), {
                        MakeDeathTestMatcher(t_5.p(), rt::EMPTY.as_ptr());
                        t_5.live()
                    }, c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 195, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                MarkingVerifierTest::VerifyMarking(
                                    &raw mut (*this).base.base,
                                    Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                                        &raw const (*this).base.base.base,
                                    ))),
                                    embedder_stack_state::kNoHeapPointers,
                                    HeapObjectHeader::AllocatedSize_0(parent_header),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                        195,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
            break;
        }
    }
}

pub static MarkingVerifierDeathTest_DieOnUnmarkedMember_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MarkingVerifierDeathTest_DieOnUnmarkedMember_Test_test_info_() {
    *MarkingVerifierDeathTest_DieOnUnmarkedMember_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_89c3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingVerifierDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DieOnUnmarkedMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    187,
                );
                t_2.live()
            },
            GetTypeId_MarkingVerifierDeathTest(),
            SuiteApiResolver::<MarkingVerifierDeathTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<MarkingVerifierDeathTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                187,
            ),
            unique_ptr_89c3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingVerifierDeathTest_DieOnUnmarkedMember_Test>>(
                    TestFactoryImpl::<MarkingVerifierDeathTest_DieOnUnmarkedMember_Test>::internal_new_93da6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierDeathTest_DieOnUnmarkedMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierDeathTest::dtor(this as *mut MarkingVerifierDeathTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test {
    pub base: MarkingVerifierDeathTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test),
    pub delete: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test),
    pub SetUp: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test),
    pub TearDown: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test),
    pub TestBody: unsafe fn(*mut MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test),
    pub Setup: unsafe fn(
        *mut MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test_vtable {
        destroy: MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test::dtor,
        delete: |p0| unsafe {
            MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MarkingVerifierDeathTest::ctor(this as *mut MarkingVerifierDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(parent, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_e0dd2(
            parent,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_57e1f.p() }),
        );
        let _parent = rt::guard(parent);
        let parent_header =
            HeapObjectHeader::internal_FromObject_void_ptr_e86a1(
                BasicPersistent::<GCed, StrongPersistentPolicy>::to_GCed_ptr(parent) as *mut rt::c_void,
            );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(parent_header)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        201,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"parent_header.TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        GCed::SetWeakChild(
            BasicPersistent::<GCed, StrongPersistentPolicy>::op_arrow(parent),
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base.base,
            )),
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_5, Matcher_string_ref);
                    !DeathTest::Create(c"VerifyMarking(Heap::From(GetHeap())->AsBase(), StackState::kNoHeapPointers, parent_header.AllocatedSize())".as_ptr(), {
                        MakeDeathTestMatcher(t_5.p(), rt::EMPTY.as_ptr());
                        t_5.live()
                    }, c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(), 206, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                MarkingVerifierTest::VerifyMarking(
                                    &raw mut (*this).base.base,
                                    Heap::AsBase(Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                                        &raw const (*this).base.base.base,
                                    ))),
                                    embedder_stack_state::kNoHeapPointers,
                                    HeapObjectHeader::AllocatedSize_0(parent_header),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                        206,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
            break;
        }
    }
}

pub static MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test_test_info_() {
    *MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfd2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MarkingVerifierDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DieOnUnmarkedWeakMember".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    198,
                );
                t_2.live()
            },
            GetTypeId_MarkingVerifierDeathTest(),
            SuiteApiResolver::<MarkingVerifierDeathTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<MarkingVerifierDeathTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/marking-verifier-unittest.cc".as_ptr(),
                198,
            ),
            unique_ptr_cfd2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test>>(
                    TestFactoryImpl::<MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test>::internal_new_f3692(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MarkingVerifierDeathTest_DieOnUnmarkedWeakMember_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierDeathTest::dtor(this as *mut MarkingVerifierDeathTest); }
}
