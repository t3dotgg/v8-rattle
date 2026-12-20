// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/compactor-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::custom_space::{CustomSpace, CustomSpaceIndex};
use crate::include::cppgc::heap::{Heap, Heap_HeapOptions, heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::member::BasicMember_CompactableGCed_9dbc;
use crate::include::cppgc::persistent::{BasicPersistent_3820, BasicPersistent_73b6, BasicPersistent_7c3f};
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Heap_f7447, make_unique_T_712, unique_ptr_128e, unique_ptr_4636, unique_ptr_491c, unique_ptr_5d74,
    unique_ptr_9662, unique_ptr_MarkerBase, unique_ptr_a582, unique_ptr_a6e0, unique_ptr_c424,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_unique_ptr_CustomSpaceBase;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::kPageSize;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, SweepingConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
    sweeping_config_compactable_space_handling,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::test_::unittests::copies::include::cppgc::allocation::{
    MakeGarbageCollected_656d, MakeGarbageCollected_76fe, MakeGarbageCollected_cd5d,
    cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_cb183,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_053b2, __Cr_source_location___impl_value_34a34,
    __Cr_source_location___impl_value_42840, __Cr_source_location___impl_value_8aadd,
    __Cr_source_location___impl_value_bfc90, __Cr_source_location___impl_value_cf9f3,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_9ec6;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CompactorTest;
use crate::test_::unittests::heap::cppgc::tests::{TestWithPlatform, TestWithPlatform_platform_};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7,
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
pub struct CompactableCustomSpace {
    pub base: CustomSpace<CompactableCustomSpace>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableCustomSpace_vtable {
    pub destroy: unsafe fn(*mut CompactableCustomSpace),
    pub delete: unsafe fn(*mut CompactableCustomSpace),
    pub GetCustomSpaceIndex: unsafe fn(*const CompactableCustomSpace) -> CustomSpaceIndex,
    pub IsCompactable: unsafe fn(*const CompactableCustomSpace) -> bool,
}

pub static CompactableCustomSpace_VTABLE: rt::Const<(rt::VTable<CompactableCustomSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompactableCustomSpace_vtable {
            destroy: CompactableCustomSpace::dtor,
            delete: |p0| unsafe {
                CompactableCustomSpace::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCustomSpaceIndex: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::cppgc_GetCustomSpaceIndex_const_8b296(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
            IsCompactable: |p0| unsafe {
                CustomSpace::<CompactableCustomSpace>::cppgc_IsCompactable_const_4ebae(
                    p0 as *const CustomSpace<CompactableCustomSpace>,
                )
            },
        },
    },));

impl CompactableCustomSpace {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: CustomSpace::<Self>::cppgc_new_aacb9() };
        this.base.base.vptr = &raw const CompactableCustomSpace_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CustomSpace::<Self>::cppgc_dtor_ed9f3(this as *mut CustomSpace<Self>); }

    pub const kSpaceIndex: usize = 0;

    pub const kSupportsCompaction: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableGCed {
    pub other: BasicMember_CompactableGCed_9dbc,
    pub id: usize,
}

impl CompactableGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            other: BasicMember_CompactableGCed_9dbc::internal_new_mutrtcvoid_b0961(std::ptr::null_mut::<rt::c_void>()),
            id: 0,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *CompactableGCed_g_destructor_callcount.p() = (*CompactableGCed_g_destructor_callcount.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_CompactableGCed_BasicMember_CompactableGCed_9dbc_ref(visitor, &raw const (*this).other);
        Visitor::RegisterMovableReference::<Self>(
            visitor,
            BasicMember_CompactableGCed_9dbc::GetSlotForTesting(&raw const (*this).other),
        );
    }
}

pub static CompactableGCed_g_destructor_callcount: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactableHolder<const kNumObjects: i32, const N: usize = 1> {
    pub objects: [BasicMember_CompactableGCed_9dbc; N],
}

impl CompactableHolder<10, 10> {
    #[inline]
    pub unsafe fn local_ctor_AllocationHandle_ref_a559a(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).objects = [
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
        ];
        for i in 0..10i32 {
            BasicMember_CompactableGCed_9dbc::internal_op_assign_T_4d667(
                (&raw mut (*this).objects as *mut BasicMember_CompactableGCed_9dbc).offset(i as isize),
                cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_cb183(allocation_handle),
            );
        }
    }
}

impl CompactableHolder<1> {
    #[inline]
    pub unsafe fn local_ctor_AllocationHandle_ref_2ce01(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).objects = [BasicMember_CompactableGCed_9dbc::internal_new_484ef()];
        for i in 0..1i32 {
            BasicMember_CompactableGCed_9dbc::internal_op_assign_T_4d667(
                (&raw mut (*this).objects as *mut BasicMember_CompactableGCed_9dbc).offset(i as isize),
                cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_cb183(allocation_handle),
            );
        }
    }
}

impl CompactableHolder<3, 3> {
    #[inline]
    pub unsafe fn local_ctor_AllocationHandle_ref_1eaf2(this: *mut Self, allocation_handle: *mut AllocationHandle) {
        (*this).objects = [
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
            BasicMember_CompactableGCed_9dbc::internal_new_484ef(),
        ];
        for i in 0..3i32 {
            BasicMember_CompactableGCed_9dbc::internal_op_assign_T_4d667(
                (&raw mut (*this).objects as *mut BasicMember_CompactableGCed_9dbc).offset(i as isize),
                cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_cb183(allocation_handle),
            );
        }
    }
}

impl<const kNumObjects: i32, const N: usize> CompactableHolder<kNumObjects, N> {
    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        for i in 0..kNumObjects {
            Visitor::Trace_CompactableGCed_BasicMember_CompactableGCed_9dbc_ref(
                visitor,
                (&raw const (*this).objects as *const BasicMember_CompactableGCed_9dbc).offset(i as isize),
            );
            Visitor::RegisterMovableReference::<CompactableGCed>(
                visitor,
                BasicMember_CompactableGCed_9dbc::GetSlotForTesting(
                    (&raw const (*this).objects as *const BasicMember_CompactableGCed_9dbc).offset(i as isize),
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest {
    pub base: TestWithPlatform,
    pub heap_: __Cr_unique_ptr_Heap_f7447,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_vtable {
    pub destroy: unsafe fn(*mut CompactorTest),
    pub delete: unsafe fn(*mut CompactorTest),
    pub SetUp: unsafe fn(*mut CompactorTest),
    pub TearDown: unsafe fn(*mut CompactorTest),
    pub TestBody: unsafe fn(*mut CompactorTest),
    pub Setup: unsafe fn(*mut CompactorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_VTABLE: rt::Const<(rt::VTable<CompactorTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_vtable {
        destroy: CompactorTest::dtor,
        delete: |p0| unsafe {
            CompactorTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const CompactorTest_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Heap_f7447::__Cr_dtor_76a6f(&raw mut (*this).heap_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const CompactorTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = __Cr_unique_ptr_Heap_f7447::new_157();
        let mut options = Heap_HeapOptions::new();
        let _options = rt::guard(&raw mut options);
        vector_unique_ptr_CustomSpaceBase::emplace_back_8085(
            &raw mut options.custom_spaces,
            &mut rt::scoped(make_unique_T_712::<CompactableCustomSpace>(CompactableCustomSpace::new())).0,
        );
        __Cr_unique_ptr_Heap_f7447::op_assign_unique_ptr_Heap_ref(
            &raw mut (*this).heap_,
            &mut rt::scoped(Heap::Create(
                <shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()),
                &mut rt::scoped(Heap_HeapOptions::new_HeapOptions_ref(&raw mut options)).0,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn StartCompaction(this: *mut Self) {
        Compactor::EnableForNextGCForTesting(Self::compactor(this));
        Compactor::InitializeIfShouldCompact(
            Self::compactor(this),
            heap_marking_type::kIncremental,
            embedder_stack_state::kNoHeapPointers,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Compactor::IsEnabledForTesting(Self::compactor(this))),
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
                            __data_: c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            __size_: 53,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compactor().IsEnabledForTesting()".as_ptr(),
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

    #[inline]
    pub unsafe fn FinishCompaction(this: *mut Self) { Compactor::CompactSpacesIfEnabled(Self::compactor(this)); }

    #[inline]
    pub unsafe fn StartGC(this: *mut Self) {
        *CompactableGCed_g_destructor_callcount.p() = 0;
        Self::StartCompaction(this);
        crate::src::heap::cppgc_internal::heap::Heap::StartIncrementalGarbageCollection(
            Self::heap(this),
            GCConfig::PreciseIncrementalConfig(),
        );
    }

    #[inline]
    pub unsafe fn EndGC(this: *mut Self) {
        MarkerBase::FinishMarking(
            HeapBase::marker(Self::heap(this) as *const HeapBase),
            embedder_stack_state::kNoHeapPointers,
        );
        unique_ptr_MarkerBase::reset_MarkerBase_ptr(
            HeapBase::GetMarkerRefForTesting(Self::heap(this) as *mut HeapBase),
            std::ptr::null_mut::<MarkerBase>(),
        );
        Self::FinishCompaction(this);
        // Sweeping also verifies the object start bitmap.
        let sweeping_config = SweepingConfig {
            sweeping_type: heap_sweeping_type::kAtomic,
            compactable_space_handling: sweeping_config_compactable_space_handling::kIgnore,
            free_memory_handling: free_memory_handling::kRetainMemory,
        };
        Sweeper::Start(HeapBase::sweeper(Self::heap(this) as *mut HeapBase), sweeping_config);
        Sweeper::FinishIfRunning(HeapBase::sweeper(Self::heap(this) as *mut HeapBase));
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut crate::src::heap::cppgc_internal::heap::Heap {
        crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b((*this).heap_.get())
    }

    #[inline]
    pub unsafe fn GetAllocationHandle(this: *mut Self) -> *mut AllocationHandle {
        Heap::GetAllocationHandle((*this).heap_.op_arrow())
    }

    #[inline]
    pub unsafe fn compactor(this: *mut Self) -> *mut Compactor {
        HeapBase::compactor(Self::heap(this) as *mut HeapBase)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_NothingToCompact_Test {
    pub base: CompactorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_NothingToCompact_Test_vtable {
    pub destroy: unsafe fn(*mut CompactorTest_NothingToCompact_Test),
    pub delete: unsafe fn(*mut CompactorTest_NothingToCompact_Test),
    pub SetUp: unsafe fn(*mut CompactorTest_NothingToCompact_Test),
    pub TearDown: unsafe fn(*mut CompactorTest_NothingToCompact_Test),
    pub TestBody: unsafe fn(*mut CompactorTest_NothingToCompact_Test),
    pub Setup: unsafe fn(*mut CompactorTest_NothingToCompact_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_NothingToCompact_Test_VTABLE: rt::Const<(
    rt::VTable<CompactorTest_NothingToCompact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_NothingToCompact_Test_vtable {
        destroy: CompactorTest_NothingToCompact_Test::dtor,
        delete: |p0| unsafe {
            CompactorTest_NothingToCompact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompactorTest_NothingToCompact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest_NothingToCompact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactorTest::ctor(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const CompactorTest_NothingToCompact_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CompactorTest::StartCompaction(this as *mut CompactorTest);
        StatsCollector::NotifyMarkingStarted(
            HeapBase::stats_collector(CompactorTest::heap(this as *mut CompactorTest) as *mut HeapBase),
            collection_type::kMajor,
            heap_marking_type::kAtomic,
            marking_config_is_forced_gc::kNotForced,
        );
        StatsCollector::NotifyMarkingCompleted(
            HeapBase::stats_collector(CompactorTest::heap(this as *mut CompactorTest) as *mut HeapBase),
            0,
        );
        CompactorTest::FinishCompaction(this as *mut CompactorTest);
        StatsCollector::NotifySweepingCompleted(
            HeapBase::stats_collector(CompactorTest::heap(this as *mut CompactorTest) as *mut HeapBase),
            heap_sweeping_type::kAtomic,
        );
    }
}

pub static CompactorTest_NothingToCompact_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompactorTest_NothingToCompact_Test_test_info_() {
    *CompactorTest_NothingToCompact_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_491c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NothingToCompact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            GetTypeId_CompactorTest(),
            SuiteApiResolver::<CompactorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<CompactorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                122,
            ),
            unique_ptr_491c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CompactorTest_NothingToCompact_Test>>(TestFactoryImpl::<
                        CompactorTest_NothingToCompact_Test,
                    >::internal_new_a263f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompactorTest_NothingToCompact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompactorTest::dtor(this as *mut CompactorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_NonEmptySpaceAllLive_Test {
    pub base: CompactorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_NonEmptySpaceAllLive_Test_vtable {
    pub destroy: unsafe fn(*mut CompactorTest_NonEmptySpaceAllLive_Test),
    pub delete: unsafe fn(*mut CompactorTest_NonEmptySpaceAllLive_Test),
    pub SetUp: unsafe fn(*mut CompactorTest_NonEmptySpaceAllLive_Test),
    pub TearDown: unsafe fn(*mut CompactorTest_NonEmptySpaceAllLive_Test),
    pub TestBody: unsafe fn(*mut CompactorTest_NonEmptySpaceAllLive_Test),
    pub Setup: unsafe fn(*mut CompactorTest_NonEmptySpaceAllLive_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_NonEmptySpaceAllLive_Test_VTABLE: rt::Const<(
    rt::VTable<CompactorTest_NonEmptySpaceAllLive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_NonEmptySpaceAllLive_Test_vtable {
        destroy: CompactorTest_NonEmptySpaceAllLive_Test::dtor,
        delete: |p0| unsafe {
            CompactorTest_NonEmptySpaceAllLive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompactorTest_NonEmptySpaceAllLive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest_NonEmptySpaceAllLive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactorTest::ctor(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const CompactorTest_NonEmptySpaceAllLive_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicPersistent_3820);
        BasicPersistent_3820::ctor_CompactableHolder_10_ptr(
            holder,
            MakeGarbageCollected_656d(
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf9f3.p() }),
        );
        let _holder = rt::guard(holder);
        let mut references: [*mut CompactableGCed; 10] = [
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
        ];
        for i in 0..CompactorTest_NonEmptySpaceAllLive_Test_TestBody_kNumObjects {
            *(&raw mut references as *mut *mut CompactableGCed).offset(i as isize) =
                BasicMember_CompactableGCed_9dbc::to_CompactableGCed_ptr(
                    (&raw mut (*BasicPersistent_3820::op_arrow(holder)).objects
                        as *mut BasicMember_CompactableGCed_9dbc)
                        .offset(i as isize),
                );
        }
        CompactorTest::StartGC(this as *mut CompactorTest);
        CompactorTest::EndGC(this as *mut CompactorTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &0,
                CompactableGCed_g_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        for i in 0..CompactorTest_NonEmptySpaceAllLive_Test_TestBody_kNumObjects {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_85d0(
                    &raw mut gtest_ar,
                    c"holder->objects[i]".as_ptr(),
                    c"references[i]".as_ptr(),
                    (&raw mut (*BasicPersistent_3820::op_arrow(holder)).objects
                        as *mut BasicMember_CompactableGCed_9dbc)
                        .offset(i as isize),
                    (&raw mut references as *mut *mut CompactableGCed).offset(i as isize),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            146,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

pub static CompactorTest_NonEmptySpaceAllLive_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompactorTest_NonEmptySpaceAllLive_Test_test_info_() {
    *CompactorTest_NonEmptySpaceAllLive_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9662);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NonEmptySpaceAllLive".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        133,
                    );
                    t_2.live()
                },
                GetTypeId_CompactorTest(),
                SuiteApiResolver::<CompactorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                    133,
                ),
                SuiteApiResolver::<CompactorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                    133,
                ),
                unique_ptr_9662::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompactorTest_NonEmptySpaceAllLive_Test>>(
                        TestFactoryImpl::<CompactorTest_NonEmptySpaceAllLive_Test>::internal_new_7d5bc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CompactorTest_NonEmptySpaceAllLive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompactorTest::dtor(this as *mut CompactorTest); }
}

pub const CompactorTest_NonEmptySpaceAllLive_Test_TestBody_kNumObjects: i32 = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_NonEmptySpaceAllDead_Test {
    pub base: CompactorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_NonEmptySpaceAllDead_Test_vtable {
    pub destroy: unsafe fn(*mut CompactorTest_NonEmptySpaceAllDead_Test),
    pub delete: unsafe fn(*mut CompactorTest_NonEmptySpaceAllDead_Test),
    pub SetUp: unsafe fn(*mut CompactorTest_NonEmptySpaceAllDead_Test),
    pub TearDown: unsafe fn(*mut CompactorTest_NonEmptySpaceAllDead_Test),
    pub TestBody: unsafe fn(*mut CompactorTest_NonEmptySpaceAllDead_Test),
    pub Setup: unsafe fn(*mut CompactorTest_NonEmptySpaceAllDead_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_NonEmptySpaceAllDead_Test_VTABLE: rt::Const<(
    rt::VTable<CompactorTest_NonEmptySpaceAllDead_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_NonEmptySpaceAllDead_Test_vtable {
        destroy: CompactorTest_NonEmptySpaceAllDead_Test::dtor,
        delete: |p0| unsafe {
            CompactorTest_NonEmptySpaceAllDead_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompactorTest_NonEmptySpaceAllDead_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest_NonEmptySpaceAllDead_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactorTest::ctor(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const CompactorTest_NonEmptySpaceAllDead_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicPersistent_3820);
        BasicPersistent_3820::ctor_CompactableHolder_10_ptr(
            holder,
            MakeGarbageCollected_656d(
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_34a34.p() }),
        );
        let _holder = rt::guard(holder);
        *CompactableGCed_g_destructor_callcount.p() = 0;
        CompactorTest::StartGC(this as *mut CompactorTest);
        for i in 0..CompactorTest_NonEmptySpaceAllDead_Test_TestBody_kNumObjects {
            BasicMember_CompactableGCed_9dbc::internal_op_assign_mutrtcvoid_72015(
                (&raw mut (*BasicPersistent_3820::op_arrow(holder)).objects as *mut BasicMember_CompactableGCed_9dbc)
                    .offset(i as isize),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        CompactorTest::EndGC(this as *mut CompactorTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"10u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &10,
                CompactableGCed_g_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CompactorTest_NonEmptySpaceAllDead_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompactorTest_NonEmptySpaceAllDead_Test_test_info_() {
    *CompactorTest_NonEmptySpaceAllDead_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c424);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NonEmptySpaceAllDead".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        150,
                    );
                    t_2.live()
                },
                GetTypeId_CompactorTest(),
                SuiteApiResolver::<CompactorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                    150,
                ),
                SuiteApiResolver::<CompactorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                    150,
                ),
                unique_ptr_c424::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompactorTest_NonEmptySpaceAllDead_Test>>(
                        TestFactoryImpl::<CompactorTest_NonEmptySpaceAllDead_Test>::internal_new_4547b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CompactorTest_NonEmptySpaceAllDead_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompactorTest::dtor(this as *mut CompactorTest); }
}

pub const CompactorTest_NonEmptySpaceAllDead_Test_TestBody_kNumObjects: i32 = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_NonEmptySpaceHalfLive_Test {
    pub base: CompactorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_NonEmptySpaceHalfLive_Test_vtable {
    pub destroy: unsafe fn(*mut CompactorTest_NonEmptySpaceHalfLive_Test),
    pub delete: unsafe fn(*mut CompactorTest_NonEmptySpaceHalfLive_Test),
    pub SetUp: unsafe fn(*mut CompactorTest_NonEmptySpaceHalfLive_Test),
    pub TearDown: unsafe fn(*mut CompactorTest_NonEmptySpaceHalfLive_Test),
    pub TestBody: unsafe fn(*mut CompactorTest_NonEmptySpaceHalfLive_Test),
    pub Setup: unsafe fn(*mut CompactorTest_NonEmptySpaceHalfLive_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_NonEmptySpaceHalfLive_Test_VTABLE: rt::Const<(
    rt::VTable<CompactorTest_NonEmptySpaceHalfLive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_NonEmptySpaceHalfLive_Test_vtable {
        destroy: CompactorTest_NonEmptySpaceHalfLive_Test::dtor,
        delete: |p0| unsafe {
            CompactorTest_NonEmptySpaceHalfLive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompactorTest_NonEmptySpaceHalfLive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest_NonEmptySpaceHalfLive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactorTest::ctor(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const CompactorTest_NonEmptySpaceHalfLive_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicPersistent_3820);
        BasicPersistent_3820::ctor_CompactableHolder_10_ptr(
            holder,
            MakeGarbageCollected_656d(
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8aadd.p() }),
        );
        let _holder = rt::guard(holder);
        let mut references: [*mut CompactableGCed; 10] = [
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
        ];
        for i in 0..CompactorTest_NonEmptySpaceHalfLive_Test_TestBody_kNumObjects {
            *(&raw mut references as *mut *mut CompactableGCed).offset(i as isize) =
                BasicMember_CompactableGCed_9dbc::to_CompactableGCed_ptr(
                    (&raw mut (*BasicPersistent_3820::op_arrow(holder)).objects
                        as *mut BasicMember_CompactableGCed_9dbc)
                        .offset(i as isize),
                );
        }
        CompactorTest::StartGC(this as *mut CompactorTest);
        let mut i: i32 = 0;
        while i < CompactorTest_NonEmptySpaceHalfLive_Test_TestBody_kNumObjects {
            BasicMember_CompactableGCed_9dbc::internal_op_assign_mutrtcvoid_72015(
                (&raw mut (*BasicPersistent_3820::op_arrow(holder)).objects as *mut BasicMember_CompactableGCed_9dbc)
                    .offset(i as isize),
                std::ptr::null_mut::<rt::c_void>(),
            );
            i = i.wrapping_add(2);
        }
        CompactorTest::EndGC(this as *mut CompactorTest);
        // Half of object were destroyed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &5,
                CompactableGCed_g_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Remaining objects are compacted.
        let mut i: i32 = 1;
        while i < CompactorTest_NonEmptySpaceHalfLive_Test_TestBody_kNumObjects {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_85d0(
                    &raw mut gtest_ar,
                    c"holder->objects[i]".as_ptr(),
                    c"references[i / 2]".as_ptr(),
                    (&raw mut (*BasicPersistent_3820::op_arrow(holder)).objects
                        as *mut BasicMember_CompactableGCed_9dbc)
                        .offset(i as isize),
                    (&raw mut references as *mut *mut CompactableGCed).offset((i / 2) as isize),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            182,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            i = i.wrapping_add(2);
        }
    }
}

pub static CompactorTest_NonEmptySpaceHalfLive_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompactorTest_NonEmptySpaceHalfLive_Test_test_info_() {
    *CompactorTest_NonEmptySpaceHalfLive_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5d74);
            <basic_string<i8>>::ctor_0(t_1.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NonEmptySpaceHalfLive".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        164,
                    );
                    t_2.live()
                },
                GetTypeId_CompactorTest(),
                SuiteApiResolver::<CompactorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                    164,
                ),
                SuiteApiResolver::<CompactorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                    164,
                ),
                unique_ptr_5d74::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompactorTest_NonEmptySpaceHalfLive_Test>>(
                        TestFactoryImpl::<CompactorTest_NonEmptySpaceHalfLive_Test>::internal_new_b4003(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CompactorTest_NonEmptySpaceHalfLive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompactorTest::dtor(this as *mut CompactorTest); }
}

pub const CompactorTest_NonEmptySpaceHalfLive_Test_TestBody_kNumObjects: i32 = 10;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_CompactAcrossPages_Test {
    pub base: CompactorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_CompactAcrossPages_Test_vtable {
    pub destroy: unsafe fn(*mut CompactorTest_CompactAcrossPages_Test),
    pub delete: unsafe fn(*mut CompactorTest_CompactAcrossPages_Test),
    pub SetUp: unsafe fn(*mut CompactorTest_CompactAcrossPages_Test),
    pub TearDown: unsafe fn(*mut CompactorTest_CompactAcrossPages_Test),
    pub TestBody: unsafe fn(*mut CompactorTest_CompactAcrossPages_Test),
    pub Setup: unsafe fn(*mut CompactorTest_CompactAcrossPages_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_CompactAcrossPages_Test_VTABLE: rt::Const<(
    rt::VTable<CompactorTest_CompactAcrossPages_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_CompactAcrossPages_Test_vtable {
        destroy: CompactorTest_CompactAcrossPages_Test::dtor,
        delete: |p0| unsafe {
            CompactorTest_CompactAcrossPages_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompactorTest_CompactAcrossPages_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest_CompactAcrossPages_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactorTest::ctor(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const CompactorTest_CompactAcrossPages_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicPersistent_7c3f);
        BasicPersistent_7c3f::ctor_CompactableHolder_1_ptr(
            holder,
            MakeGarbageCollected_cd5d(
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_42840.p() }),
        );
        let _holder = rt::guard(holder);
        let reference = BasicMember_CompactableGCed_9dbc::to_CompactableGCed_ptr(
            &raw const (*BasicPersistent_7c3f::op_arrow(holder)).objects[0],
        );
        for _ in 0..CompactorTest_CompactAcrossPages_Test_TestBody_kObjectsPerPage {
            let a_1 = cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_cb183(
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
            );
            BasicMember_CompactableGCed_9dbc::internal_op_assign_T_4d667(
                &raw mut (*BasicPersistent_7c3f::op_arrow(holder)).objects[0],
                a_1,
            );
        }
        // Last allocated object should be on a new page.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_9ec6(
                &raw mut gtest_ar,
                c"reference".as_ptr(),
                c"holder->objects[0]".as_ptr(),
                &raw const reference,
                &raw const (*BasicPersistent_7c3f::op_arrow(holder)).objects[0],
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
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<BasePage>(
                &raw mut gtest_ar,
                c"BasePage::FromInnerAddress(heap(), reference)".as_ptr(),
                c"BasePage::FromInnerAddress(heap(), holder->objects[0])".as_ptr(),
                &BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(
                    CompactorTest::heap(this as *mut CompactorTest) as *const HeapBase,
                    reference as *mut rt::c_void,
                ),
                &BasePage::internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(
                    CompactorTest::heap(this as *mut CompactorTest) as *const HeapBase,
                    BasicMember_CompactableGCed_9dbc::to_CompactableGCed_ptr(
                        &raw const (*BasicPersistent_7c3f::op_arrow(holder)).objects[0],
                    ) as *mut rt::c_void,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        CompactorTest::StartGC(this as *mut CompactorTest);
        CompactorTest::EndGC(this as *mut CompactorTest);
        // Half of object were destroyed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kObjectsPerPage".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                CompactorTest_CompactAcrossPages_Test_TestBody_kObjectsPerPage_.p(),
                CompactableGCed_g_destructor_callcount.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1444(
                &raw mut gtest_ar,
                c"reference".as_ptr(),
                c"holder->objects[0]".as_ptr(),
                &raw const reference,
                &raw const (*BasicPersistent_7c3f::op_arrow(holder)).objects[0],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static CompactorTest_CompactAcrossPages_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompactorTest_CompactAcrossPages_Test_test_info_() {
    *CompactorTest_CompactAcrossPages_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a582);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompactAcrossPages".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    186,
                );
                t_2.live()
            },
            GetTypeId_CompactorTest(),
            SuiteApiResolver::<CompactorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                186,
            ),
            SuiteApiResolver::<CompactorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                186,
            ),
            unique_ptr_a582::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<CompactorTest_CompactAcrossPages_Test>>(TestFactoryImpl::<
                        CompactorTest_CompactAcrossPages_Test,
                    >::internal_new_5d7f5(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompactorTest_CompactAcrossPages_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompactorTest::dtor(this as *mut CompactorTest); }
}

pub const CompactorTest_CompactAcrossPages_Test_TestBody_kObjectsPerPage: usize =
    kPageSize / (size_of::<CompactableGCed>() + size_of::<HeapObjectHeader>());

pub static CompactorTest_CompactAcrossPages_Test_TestBody_kObjectsPerPage_: rt::Const<usize> =
    rt::Const::new(CompactorTest_CompactAcrossPages_Test_TestBody_kObjectsPerPage);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_InteriorSlotToPreviousObject_Test {
    pub base: CompactorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_InteriorSlotToPreviousObject_Test_vtable {
    pub destroy: unsafe fn(*mut CompactorTest_InteriorSlotToPreviousObject_Test),
    pub delete: unsafe fn(*mut CompactorTest_InteriorSlotToPreviousObject_Test),
    pub SetUp: unsafe fn(*mut CompactorTest_InteriorSlotToPreviousObject_Test),
    pub TearDown: unsafe fn(*mut CompactorTest_InteriorSlotToPreviousObject_Test),
    pub TestBody: unsafe fn(*mut CompactorTest_InteriorSlotToPreviousObject_Test),
    pub Setup:
        unsafe fn(*mut CompactorTest_InteriorSlotToPreviousObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_InteriorSlotToPreviousObject_Test_VTABLE: rt::Const<(
    rt::VTable<CompactorTest_InteriorSlotToPreviousObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_InteriorSlotToPreviousObject_Test_vtable {
        destroy: CompactorTest_InteriorSlotToPreviousObject_Test::dtor,
        delete: |p0| unsafe {
            CompactorTest_InteriorSlotToPreviousObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompactorTest_InteriorSlotToPreviousObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest_InteriorSlotToPreviousObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactorTest::ctor(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const CompactorTest_InteriorSlotToPreviousObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicPersistent_73b6);
        BasicPersistent_73b6::ctor_CompactableHolder_3_ptr(
            holder,
            MakeGarbageCollected_76fe(
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bfc90.p() }),
        );
        let _holder = rt::guard(holder);
        let mut references: [*mut CompactableGCed; 3] = [
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
        ];
        for i in 0..CompactorTest_InteriorSlotToPreviousObject_Test_TestBody_kNumObjects {
            *(&raw mut references as *mut *mut CompactableGCed).offset(i as isize) =
                BasicMember_CompactableGCed_9dbc::to_CompactableGCed_ptr(
                    (&raw mut (*BasicPersistent_73b6::op_arrow(holder)).objects
                        as *mut BasicMember_CompactableGCed_9dbc)
                        .offset(i as isize),
                );
        }
        BasicMember_CompactableGCed_9dbc::op_assign_BasicMember_CompactableGCed_9dbc_ref(
            &raw mut (*BasicMember_CompactableGCed_9dbc::internal_op_arrow_const_4eb02(
                &raw const (*BasicPersistent_73b6::op_arrow(holder)).objects[2],
            ))
            .other,
            &raw const (*BasicPersistent_73b6::op_arrow(holder)).objects[1],
        );
        BasicMember_CompactableGCed_9dbc::internal_op_assign_mutrtcvoid_72015(
            &raw mut (*BasicPersistent_73b6::op_arrow(holder)).objects[1],
            std::ptr::null_mut::<rt::c_void>(),
        );
        BasicMember_CompactableGCed_9dbc::internal_op_assign_mutrtcvoid_72015(
            &raw mut (*BasicPersistent_73b6::op_arrow(holder)).objects[0],
            std::ptr::null_mut::<rt::c_void>(),
        );
        CompactorTest::StartGC(this as *mut CompactorTest);
        CompactorTest::EndGC(this as *mut CompactorTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &1,
                CompactableGCed_g_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1444(
                &raw mut gtest_ar,
                c"references[1]".as_ptr(),
                c"holder->objects[2]".as_ptr(),
                &raw const references[1],
                &raw const (*BasicPersistent_73b6::op_arrow(holder)).objects[2],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1444(
                &raw mut gtest_ar,
                c"references[0]".as_ptr(),
                c"holder->objects[2]->other".as_ptr(),
                &raw const references[0],
                &raw const (*BasicMember_CompactableGCed_9dbc::internal_op_arrow_const_4eb02(
                    &raw const (*BasicPersistent_73b6::op_arrow(holder)).objects[2],
                ))
                .other,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CompactorTest_InteriorSlotToPreviousObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompactorTest_InteriorSlotToPreviousObject_Test_test_info_() {
    *CompactorTest_InteriorSlotToPreviousObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a6e0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InteriorSlotToPreviousObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTypeId_CompactorTest(),
            SuiteApiResolver::<CompactorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<CompactorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_a6e0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompactorTest_InteriorSlotToPreviousObject_Test>>(
                    TestFactoryImpl::<CompactorTest_InteriorSlotToPreviousObject_Test>::internal_new_0ce91(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompactorTest_InteriorSlotToPreviousObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompactorTest::dtor(this as *mut CompactorTest); }
}

pub const CompactorTest_InteriorSlotToPreviousObject_Test_TestBody_kNumObjects: i32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_InteriorSlotToNextObject_Test {
    pub base: CompactorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_InteriorSlotToNextObject_Test_vtable {
    pub destroy: unsafe fn(*mut CompactorTest_InteriorSlotToNextObject_Test),
    pub delete: unsafe fn(*mut CompactorTest_InteriorSlotToNextObject_Test),
    pub SetUp: unsafe fn(*mut CompactorTest_InteriorSlotToNextObject_Test),
    pub TearDown: unsafe fn(*mut CompactorTest_InteriorSlotToNextObject_Test),
    pub TestBody: unsafe fn(*mut CompactorTest_InteriorSlotToNextObject_Test),
    pub Setup: unsafe fn(*mut CompactorTest_InteriorSlotToNextObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_InteriorSlotToNextObject_Test_VTABLE: rt::Const<(
    rt::VTable<CompactorTest_InteriorSlotToNextObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_InteriorSlotToNextObject_Test_vtable {
        destroy: CompactorTest_InteriorSlotToNextObject_Test::dtor,
        delete: |p0| unsafe {
            CompactorTest_InteriorSlotToNextObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompactorTest_InteriorSlotToNextObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest_InteriorSlotToNextObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactorTest::ctor(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const CompactorTest_InteriorSlotToNextObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicPersistent_73b6);
        BasicPersistent_73b6::ctor_CompactableHolder_3_ptr(
            holder,
            MakeGarbageCollected_76fe(
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
                CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_053b2.p() }),
        );
        let _holder = rt::guard(holder);
        let mut references: [*mut CompactableGCed; 3] = [
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
            std::ptr::null_mut::<CompactableGCed>(),
        ];
        for i in 0..CompactorTest_InteriorSlotToNextObject_Test_TestBody_kNumObjects {
            *(&raw mut references as *mut *mut CompactableGCed).offset(i as isize) =
                BasicMember_CompactableGCed_9dbc::to_CompactableGCed_ptr(
                    (&raw mut (*BasicPersistent_73b6::op_arrow(holder)).objects
                        as *mut BasicMember_CompactableGCed_9dbc)
                        .offset(i as isize),
                );
        }
        BasicMember_CompactableGCed_9dbc::op_assign_BasicMember_CompactableGCed_9dbc_ref(
            &raw mut (*BasicMember_CompactableGCed_9dbc::internal_op_arrow_const_4eb02(
                &raw const (*BasicPersistent_73b6::op_arrow(holder)).objects[1],
            ))
            .other,
            &raw const (*BasicPersistent_73b6::op_arrow(holder)).objects[2],
        );
        BasicMember_CompactableGCed_9dbc::internal_op_assign_mutrtcvoid_72015(
            &raw mut (*BasicPersistent_73b6::op_arrow(holder)).objects[2],
            std::ptr::null_mut::<rt::c_void>(),
        );
        BasicMember_CompactableGCed_9dbc::internal_op_assign_mutrtcvoid_72015(
            &raw mut (*BasicPersistent_73b6::op_arrow(holder)).objects[0],
            std::ptr::null_mut::<rt::c_void>(),
        );
        CompactorTest::StartGC(this as *mut CompactorTest);
        CompactorTest::EndGC(this as *mut CompactorTest);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CompactableGCed::g_destructor_callcount".as_ptr(),
                &1,
                CompactableGCed_g_destructor_callcount.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1444(
                &raw mut gtest_ar,
                c"references[0]".as_ptr(),
                c"holder->objects[1]".as_ptr(),
                &raw const references[0],
                &raw const (*BasicPersistent_73b6::op_arrow(holder)).objects[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_1444(
                &raw mut gtest_ar,
                c"references[1]".as_ptr(),
                c"holder->objects[1]->other".as_ptr(),
                &raw const references[1],
                &raw const (*BasicMember_CompactableGCed_9dbc::internal_op_arrow_const_4eb02(
                    &raw const (*BasicPersistent_73b6::op_arrow(holder)).objects[1],
                ))
                .other,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CompactorTest_InteriorSlotToNextObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompactorTest_InteriorSlotToNextObject_Test_test_info_() {
    *CompactorTest_InteriorSlotToNextObject_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_128e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InteriorSlotToNextObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            GetTypeId_CompactorTest(),
            SuiteApiResolver::<CompactorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<CompactorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                227,
            ),
            unique_ptr_128e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompactorTest_InteriorSlotToNextObject_Test>>(
                    TestFactoryImpl::<CompactorTest_InteriorSlotToNextObject_Test>::internal_new_a9fe9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompactorTest_InteriorSlotToNextObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompactorTest::dtor(this as *mut CompactorTest); }
}

pub const CompactorTest_InteriorSlotToNextObject_Test_TestBody_kNumObjects: i32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_OnStackSlotShouldBeFiltered_Test {
    pub base: CompactorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactorTest_OnStackSlotShouldBeFiltered_Test_vtable {
    pub destroy: unsafe fn(*mut CompactorTest_OnStackSlotShouldBeFiltered_Test),
    pub delete: unsafe fn(*mut CompactorTest_OnStackSlotShouldBeFiltered_Test),
    pub SetUp: unsafe fn(*mut CompactorTest_OnStackSlotShouldBeFiltered_Test),
    pub TearDown: unsafe fn(*mut CompactorTest_OnStackSlotShouldBeFiltered_Test),
    pub TestBody: unsafe fn(*mut CompactorTest_OnStackSlotShouldBeFiltered_Test),
    pub Setup:
        unsafe fn(*mut CompactorTest_OnStackSlotShouldBeFiltered_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompactorTest_OnStackSlotShouldBeFiltered_Test_VTABLE: rt::Const<(
    rt::VTable<CompactorTest_OnStackSlotShouldBeFiltered_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactorTest_OnStackSlotShouldBeFiltered_Test_vtable {
        destroy: CompactorTest_OnStackSlotShouldBeFiltered_Test::dtor,
        delete: |p0| unsafe {
            CompactorTest_OnStackSlotShouldBeFiltered_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompactorTest_OnStackSlotShouldBeFiltered_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompactorTest_OnStackSlotShouldBeFiltered_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactorTest::ctor(this as *mut CompactorTest);
        *(this as *mut *const rt::Table) =
            &raw const CompactorTest_OnStackSlotShouldBeFiltered_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CompactorTest::StartGC(this as *mut CompactorTest);
        let mut compactable_object = cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_cb183(
            CompactorTest::GetAllocationHandle(this as *mut CompactorTest),
        ) as *const CompactableGCed;
        Visitor::RegisterMovableReference::<CompactableGCed>(
            MarkerBase::Visitor(HeapBase::marker(CompactorTest::heap(this as *mut CompactorTest) as *const HeapBase)),
            &raw mut compactable_object,
        );
        CompactorTest::EndGC(this as *mut CompactorTest);
    }
}

pub static CompactorTest_OnStackSlotShouldBeFiltered_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompactorTest_OnStackSlotShouldBeFiltered_Test_test_info_() {
    *CompactorTest_OnStackSlotShouldBeFiltered_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4636);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CompactorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OnStackSlotShouldBeFiltered".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            GetTypeId_CompactorTest(),
            SuiteApiResolver::<CompactorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<CompactorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/compactor-unittest.cc".as_ptr(),
                246,
            ),
            unique_ptr_4636::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompactorTest_OnStackSlotShouldBeFiltered_Test>>(
                    TestFactoryImpl::<CompactorTest_OnStackSlotShouldBeFiltered_Test>::internal_new_b4a3c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompactorTest_OnStackSlotShouldBeFiltered_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompactorTest::dtor(this as *mut CompactorTest); }
}
