// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/member-unittest.cc

use crate::include::cppgc::allocation::{
    AllocationDispatcher, CanContainMixins, Construct, ConstructWithIsolate, New, make_garbage_collected,
    make_garbage_collected_3, make_garbage_collected_5, make_garbage_collected_allocation_handle_3,
    make_garbage_collected_mutrtcvoid,
};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::api_constants::{CAGED_HEAP_MAX_RESERVATION_SIZE, POINTER_COMPRESSION_SHIFT};
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, NoWriteBarrierPolicy, StrongPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::member::{
    Assign, AssignTreeNode, AssigningBarrier, AssigningBarrierWithValue, BasicMember, MemberWithCustomBarrier,
    MemberWithCustomChecking, eq, eq_member, ne, ne_ptr,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SENTINEL_POINTER_STATIC, SentinelPointer};
use crate::include::cppgc::tagged_member::TaggedUncompressedMember;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    UniquePtrMemberHeapTestConstWeakRefIsClearedOnGCTest, UniquePtrMemberHeapTestMemberRetainsObjectTest,
    UniquePtrMemberHeapTestWeakMemberDoesNotRetainObjectTest, UniquePtrMemberTestAtomicCtorTest,
    UniquePtrMemberTestCheckingPolicyTest, UniquePtrMemberTestClearTest,
    UniquePtrMemberTestCompressedPointerFindCandidatesTest, UniquePtrMemberTestEmptyTest,
    UniquePtrMemberTestEqualityTestTest, UniquePtrMemberTestHeterogeneousEqualityTestTest,
    UniquePtrMemberTestHeterogeneousInterfaceTest, UniquePtrMemberTestMoveTest,
    UniquePtrMemberTestPersistentConversionTest, UniquePtrMemberTestReleaseTest, UniquePtrMemberTestSwapTest,
    UniquePtrMemberTestTaggedUncompressedMemberSetAsAndStateChangeTest,
    UniquePtrMemberTestTaggedUncompressedMemberTryGetAsTest, UniquePtrMemberTestWriteBarrierTriggeredTest, allocator,
    make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorGCedBasicMember;
use crate::opaque::{StrongMemberTag, UntracedMemberTag, WeakMemberTag};
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, PAGE_SIZE};
use crate::test_::unittests::copies::include::cppgc::member;
use crate::test_::unittests::copies::include::cppgc::member::{MemberBaseAtomicInitializerTag, eq_member_derived_mixin};
use crate::test_::unittests::copies::lib::algorithm::find_g_ced;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_106_VALUE, SOURCE_LOCATION_IMPL_141_VALUE, SOURCE_LOCATION_IMPL_208_VALUE,
    SOURCE_LOCATION_IMPL_214_VALUE, SOURCE_LOCATION_IMPL_215_VALUE, SOURCE_LOCATION_IMPL_235_VALUE,
    SOURCE_LOCATION_IMPL_266_VALUE, SOURCE_LOCATION_IMPL_357_VALUE, SOURCE_LOCATION_IMPL_385_VALUE,
    SOURCE_LOCATION_IMPL_3_VALUE, SOURCE_LOCATION_IMPL_423_VALUE, SOURCE_LOCATION_IMPL_429_VALUE,
    SOURCE_LOCATION_IMPL_450_VALUE, SOURCE_LOCATION_IMPL_467_VALUE, SOURCE_LOCATION_IMPL_479_VALUE,
    SOURCE_LOCATION_IMPL_48_VALUE, SOURCE_LOCATION_IMPL_518_VALUE, SOURCE_LOCATION_IMPL_533_VALUE,
    SOURCE_LOCATION_IMPL_534_VALUE, SOURCE_LOCATION_IMPL_537_VALUE, SOURCE_LOCATION_IMPL_538_VALUE,
    SOURCE_LOCATION_IMPL_565_VALUE, SOURCE_LOCATION_IMPL_566_VALUE, SOURCE_LOCATION_IMPL_59_VALUE,
    SOURCE_LOCATION_IMPL_61_VALUE, SOURCE_LOCATION_IMPL_73_VALUE, SOURCE_LOCATION_IMPL_75_VALUE,
    SOURCE_LOCATION_IMPL_77_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_member_heap_test, get_type_id_member_test,
};
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_3, cmp_helper_ne_ptr_ptr,
    cmp_helper_ne_wrap_iter,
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
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: *const rt::Table,
    pub d: f64,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(G_CED_VTABLE), d: 0.0 } }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
    #[inline(always)]
    pub unsafe fn dyn_trace(this: *const Self, p1: *mut Visitor) {
        ((**(this as *const *const GCedVtable)).trace)(this, p1)
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable {
    pub trace: unsafe fn(*const GCed, *mut Visitor),
}

pub static G_CED_VTABLE: rt::Const<(rt::VTable<GCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedVtable { trace: GCed::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedMixin {
    pub base: GarbageCollectedMixin,
}

impl DerivedMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = rt::table!(DERIVED_MIXIN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedMixinVtable {
    pub trace: unsafe fn(*const DerivedMixin, *mut Visitor),
}

pub static DERIVED_MIXIN_VTABLE: rt::Const<(rt::VTable<DerivedMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DerivedMixinVtable { trace: DerivedMixin::trace },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedGCed {
    pub base_g_ced: GCed,
    pub base_derived_mixin: DerivedMixin,
}

impl DerivedGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_g_ced: GCed::new(), base_derived_mixin: DerivedMixin::new() };
        this.base_g_ced.vptr = rt::table!(DERIVED_G_CED_VTABLE);
        this.base_derived_mixin.base.vptr = rt::table!(DERIVED_G_CED_VTABLE, 1);
        this
    }
}

rt::forward!(DerivedGCed as New: new() -> Self = Self::new);

impl DerivedGCed {
    #[inline]
    pub unsafe fn trace(this: *const Self, v: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedGCedVtable {
    pub trace: unsafe fn(*const DerivedGCed, *mut Visitor),
}

pub static DERIVED_G_CED_VTABLE: rt::Const<(rt::VTable<DerivedGCedVtable>, rt::VTable<DerivedMixinVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: DerivedGCedVtable { trace: DerivedGCed::trace },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(DerivedGCed, base_derived_mixin) as isize),
            type_info: std::ptr::null(),
            slots: DerivedMixinVtable {
                trace: |p0, p1| unsafe {
                    DerivedGCed::trace(
                        (p0 as *const u8).sub(offset_of!(DerivedGCed, base_derived_mixin)) as *const DerivedGCed,
                        p1,
                    )
                },
            },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomWriteBarrierPolicy {
    pub _empty: u8,
}

impl CustomWriteBarrierPolicy {
    #[inline]
    pub unsafe fn initializing_barrier(slot: *const rt::c_void, value: *const rt::c_void) {
        *INITIALIZING_WRITE_BARRIERS_TRIGGERED.p() = (*INITIALIZING_WRITE_BARRIERS_TRIGGERED.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn assigning_barrier(slot: *const rt::c_void, value: *const rt::c_void) {
        *ASSIGNING_WRITE_BARRIERS_TRIGGERED.p() = (*ASSIGNING_WRITE_BARRIERS_TRIGGERED.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn assigning_barrier_compressed_pointer(slot: *const rt::c_void, p2: CompressedPointer) {
        *ASSIGNING_WRITE_BARRIERS_TRIGGERED.p() = (*ASSIGNING_WRITE_BARRIERS_TRIGGERED.p()).wrapping_add(1);
    }
}

rt::forward!(CustomWriteBarrierPolicy as AssigningBarrierWithValue: assigning_barrier(slot: *const rt::c_void, value: *const rt::c_void) = Self::assigning_barrier);
rt::forward!(CustomWriteBarrierPolicy as AssigningBarrier<CompressedPointer>: assigning_barrier(slot: *const rt::c_void, p2: CompressedPointer) = Self::assigning_barrier_compressed_pointer);

pub static INITIALIZING_WRITE_BARRIERS_TRIGGERED: rt::Global<usize> = rt::Global::new(0);

pub static ASSIGNING_WRITE_BARRIERS_TRIGGERED: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomCheckingPolicy {
    pub _empty: u8,
}

impl CustomCheckingPolicy {
    #[inline]
    pub unsafe fn check_pointer(this: *mut Self, ptr: *const GCed) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_wrap_iter::<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>(
                &raw mut gtest_ar,
                c"Cached.cend()".as_ptr(),
                c"std::find(Cached.cbegin(), Cached.cend(), ptr)".as_ptr(),
                &VectorGCedBasicMember::cend(CUSTOM_CHECKING_POLICY_CACHED.p()),
                &find_g_ced(
                    VectorGCedBasicMember::cbegin(CUSTOM_CHECKING_POLICY_CACHED.p()),
                    VectorGCedBasicMember::cend(CUSTOM_CHECKING_POLICY_CACHED.p()),
                    &raw const ptr,
                ),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *CHECKS_TRIGGERED.p() = (*CHECKS_TRIGGERED.p()).wrapping_add(1);
    }
}

pub static CUSTOM_CHECKING_POLICY_CACHED: rt::Global<VectorGCedBasicMember> = rt::Global::zeroed();

pub unsafe fn start_custom_checking_policy_cached() {
    rt::at_exit!(CUSTOM_CHECKING_POLICY_CACHED.p());
}

pub static CHECKS_TRIGGERED: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTest {
    pub base: TestSupportingAllocationOnly,
}

impl MemberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestSupportingAllocationOnly::construct(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestSupportingAllocationOnly::destroy(this as *mut TestSupportingAllocationOnly);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestVtable {
    pub destroy: unsafe fn(*mut MemberTest),
    pub delete: unsafe fn(*mut MemberTest),
    pub set_up: unsafe fn(*mut MemberTest),
    pub tear_down: unsafe fn(*mut MemberTest),
    pub test_body: unsafe fn(*mut MemberTest),
    pub setup: unsafe fn(*mut MemberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTestVtable {
        destroy: MemberTest::destroy,
        delete: |p0| unsafe {
            MemberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn empty_test<T: Copy, U: Copy>() {
    let mut empty = <BasicMember<GCed, T, U>>::new();
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_mutrtcvoid::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            <BasicMember<GCed, T, U>>::get(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    147,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_mutrtcvoid::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            <BasicMember<GCed, T, U>>::release::<*mut GCed>(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    148,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut empty = <BasicMember<GCed, T, U>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_mutrtcvoid::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            <BasicMember<GCed, T, U>>::get(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    152,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_mutrtcvoid::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            <BasicMember<GCed, T, U>>::release::<*mut GCed>(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    153,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Move-constructs empty from another Member that is created from nullptr.
    let mut empty = <BasicMember<GCed, T, U>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_mutrtcvoid_const::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            <BasicMember<GCed, T, U>>::get_2(&raw const empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    158,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_mutrtcvoid_const::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"empty.Release()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            <BasicMember<GCed, T, U>>::release::<*const GCed>(&raw mut empty),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    159,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestEmptyTest {
    pub base: MemberTest,
}

impl MemberTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        empty_test::<StrongMemberTag, DijkstraWriteBarrierPolicy>();
        empty_test::<WeakMemberTag, DijkstraWriteBarrierPolicy>();
        empty_test::<UntracedMemberTag, NoWriteBarrierPolicy>();
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                163,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrMemberTestEmptyTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestEmptyTest>, UniquePtrMemberTestEmptyTest>(
                    TestFactoryImpl::<MemberTestEmptyTest>::new_member_test_empty_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemberTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut MemberTestEmptyTest),
    pub delete: unsafe fn(*mut MemberTestEmptyTest),
    pub set_up: unsafe fn(*mut MemberTestEmptyTest),
    pub tear_down: unsafe fn(*mut MemberTestEmptyTest),
    pub test_body: unsafe fn(*mut MemberTestEmptyTest),
    pub setup: unsafe fn(*mut MemberTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTestEmptyTestVtable {
            destroy: MemberTestEmptyTest::destroy,
            delete: |p0| unsafe {
                MemberTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemberTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn atomic_ctor_test<T: Copy, U: Copy>(heap: *mut Heap) {
    {
        let gced = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            Heap::get_allocation_handle(heap),
        );
        rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct_g_ced(gced, rt::zeroed!(MemberBaseAtomicInitializerTag)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const gced,
                &<BasicMember<GCed, T, U>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let gced = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            Heap::get_allocation_handle(heap),
        );
        rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct_g_ced_mut(gced, rt::zeroed!(MemberBaseAtomicInitializerTag)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const gced,
                &<BasicMember<GCed, T, U>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), rt::zeroed!(MemberBaseAtomicInitializerTag)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<GCed>(<BasicMember<GCed, T, U>>::get(member)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        186,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Get()".as_ptr(),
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
        let s = rt::room!(SentinelPointer);
        rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct_with_s(s, rt::zeroed!(MemberBaseAtomicInitializerTag)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SentinelPointer, *mut GCed>(
                &raw mut gtest_ar,
                c"s".as_ptr(),
                c"member.Get()".as_ptr(),
                &raw const s,
                &<BasicMember<GCed, T, U>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestAtomicCtorTest {
    pub base: MemberTest,
}

impl MemberTestAtomicCtorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        atomic_ctor_test::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        atomic_ctor_test::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        atomic_ctor_test::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_ATOMIC_CTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_atomic_ctor_test_test_info() {
    *MEMBER_TEST_ATOMIC_CTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AtomicCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                196,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                196,
            ),
            UniquePtrMemberTestAtomicCtorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemberTestAtomicCtorTest>,
                    UniquePtrMemberTestAtomicCtorTest,
                >(
                    TestFactoryImpl::<MemberTestAtomicCtorTest>::new_member_test_atomic_ctor_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemberTestAtomicCtorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_ATOMIC_CTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestAtomicCtorTestVtable {
    pub destroy: unsafe fn(*mut MemberTestAtomicCtorTest),
    pub delete: unsafe fn(*mut MemberTestAtomicCtorTest),
    pub set_up: unsafe fn(*mut MemberTestAtomicCtorTest),
    pub tear_down: unsafe fn(*mut MemberTestAtomicCtorTest),
    pub test_body: unsafe fn(*mut MemberTestAtomicCtorTest),
    pub setup: unsafe fn(*mut MemberTestAtomicCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_ATOMIC_CTOR_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestAtomicCtorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTestAtomicCtorTestVtable {
            destroy: MemberTestAtomicCtorTest::destroy,
            delete: |p0| unsafe {
                MemberTestAtomicCtorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemberTestAtomicCtorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn clear_test<T: Copy, U: Copy>(heap: *mut Heap) {
    rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_3::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &<BasicMember<GCed, T, U>>::get(member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    207,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    <BasicMember<GCed, T, U>>::clear(member);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_mutrtcvoid::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            <BasicMember<GCed, T, U>>::get(member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    209,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestClearTest {
    pub base: MemberTest,
}

impl MemberTestClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        clear_test::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        clear_test::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        clear_test::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_clear_test_test_info() {
    *MEMBER_TEST_CLEAR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                212,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                212,
            ),
            UniquePtrMemberTestClearTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestClearTest>, UniquePtrMemberTestClearTest>(
                    TestFactoryImpl::<MemberTestClearTest>::new_member_test_clear_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemberTestClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_CLEAR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestClearTestVtable {
    pub destroy: unsafe fn(*mut MemberTestClearTest),
    pub delete: unsafe fn(*mut MemberTestClearTest),
    pub set_up: unsafe fn(*mut MemberTestClearTest),
    pub tear_down: unsafe fn(*mut MemberTestClearTest),
    pub test_body: unsafe fn(*mut MemberTestClearTest),
    pub setup: unsafe fn(*mut MemberTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTestClearTestVtable {
            destroy: MemberTestClearTest::destroy,
            delete: |p0| unsafe {
                MemberTestClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemberTestClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn release_test<T: Copy, U: Copy>(heap: *mut Heap) {
    let gced = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
        Heap::get_allocation_handle(heap),
    );
    rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct(gced));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_3::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &<BasicMember<GCed, T, U>>::get(member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    223,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let raw = <BasicMember<GCed, T, U>>::release::<*mut GCed>(member);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<*mut GCed, *mut GCed>(
            &raw mut gtest_ar,
            c"gced".as_ptr(),
            c"raw".as_ptr(),
            &raw const gced,
            &raw const raw,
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    225,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_mutrtcvoid::<GCed>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"member.Get()".as_ptr(),
            std::ptr::null_mut::<rt::c_void>(),
            <BasicMember<GCed, T, U>>::get(member),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    226,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestReleaseTest {
    pub base: MemberTest,
}

impl MemberTestReleaseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        release_test::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        release_test::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        release_test::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_RELEASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_release_test_test_info() {
    *MEMBER_TEST_RELEASE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Release".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                229,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrMemberTestReleaseTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestReleaseTest>, UniquePtrMemberTestReleaseTest>(
                    TestFactoryImpl::<MemberTestReleaseTest>::new_member_test_release_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemberTestReleaseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_RELEASE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestReleaseTestVtable {
    pub destroy: unsafe fn(*mut MemberTestReleaseTest),
    pub delete: unsafe fn(*mut MemberTestReleaseTest),
    pub set_up: unsafe fn(*mut MemberTestReleaseTest),
    pub tear_down: unsafe fn(*mut MemberTestReleaseTest),
    pub test_body: unsafe fn(*mut MemberTestReleaseTest),
    pub setup: unsafe fn(*mut MemberTestReleaseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_RELEASE_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestReleaseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTestReleaseTestVtable {
            destroy: MemberTestReleaseTest::destroy,
            delete: |p0| unsafe {
                MemberTestReleaseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemberTestReleaseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub trait Swap<T, OtherWeaknessTag, OtherBarrierPolicy>: Sized {
    unsafe fn swap(this: *mut Self, other: *mut BasicMember<T, OtherWeaknessTag, OtherBarrierPolicy>);
}

pub unsafe fn swap_test<T: Copy, U: Copy, V: Copy, W: Copy>(heap: *mut Heap)
where
    BasicMember<GCed, T, U>: Swap<GCed, V, W>,
{
    let gced1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
        Heap::get_allocation_handle(heap),
    );
    let gced2 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
        Heap::get_allocation_handle(heap),
    );
    rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
    rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct(gced2));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<*mut GCed, *mut GCed>(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced1,
            &<BasicMember<GCed, T, U>>::get(member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    243,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<*mut GCed, *mut GCed>(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced2,
            &<BasicMember<GCed, V, W>>::get(member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    244,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    <BasicMember<GCed, T, U> as Swap<GCed, V, W>>::swap(member1, member2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<*mut GCed, *mut GCed>(
            &raw mut gtest_ar,
            c"gced2".as_ptr(),
            c"member1.Get()".as_ptr(),
            &raw const gced2,
            &<BasicMember<GCed, T, U>>::get(member1),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    246,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<*mut GCed, *mut GCed>(
            &raw mut gtest_ar,
            c"gced1".as_ptr(),
            c"member2.Get()".as_ptr(),
            &raw const gced1,
            &<BasicMember<GCed, V, W>>::get(member2),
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
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestSwapTest {
    pub base: MemberTest,
}

impl MemberTestSwapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        swap_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        swap_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        swap_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, UntracedMemberTag, NoWriteBarrierPolicy>(heap);
        swap_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        swap_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        swap_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, UntracedMemberTag, NoWriteBarrierPolicy>(heap);
        swap_test::<UntracedMemberTag, NoWriteBarrierPolicy, StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        swap_test::<UntracedMemberTag, NoWriteBarrierPolicy, WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        swap_test::<UntracedMemberTag, NoWriteBarrierPolicy, UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_SWAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_swap_test_test_info() {
    *MEMBER_TEST_SWAP_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Swap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                250,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                250,
            ),
            UniquePtrMemberTestSwapTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestSwapTest>, UniquePtrMemberTestSwapTest>(
                    TestFactoryImpl::<MemberTestSwapTest>::new_member_test_swap_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemberTestSwapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_SWAP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestSwapTestVtable {
    pub destroy: unsafe fn(*mut MemberTestSwapTest),
    pub delete: unsafe fn(*mut MemberTestSwapTest),
    pub set_up: unsafe fn(*mut MemberTestSwapTest),
    pub tear_down: unsafe fn(*mut MemberTestSwapTest),
    pub test_body: unsafe fn(*mut MemberTestSwapTest),
    pub setup: unsafe fn(*mut MemberTestSwapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_SWAP_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestSwapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTestSwapTestVtable {
            destroy: MemberTestSwapTest::destroy,
            delete: |p0| unsafe {
                MemberTestSwapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemberTestSwapTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn move_test_2<T: Copy, U: Copy>(heap: *mut Heap)
where
    BasicMember<GCed, T, U>: Assign<CompressedPointer>,
{
    {
        let gced1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            Heap::get_allocation_handle(heap),
        );
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct_move(member1));
        // Move-from member must be in empty state.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicMember<GCed, T, U>>(member1),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        271,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &<BasicMember<GCed, T, U>>::get(member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let gced1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            Heap::get_allocation_handle(heap),
        );
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
        let mut member2 = <BasicMember<GCed, T, U>>::new();
        <BasicMember<GCed, T, U>>::assign_move(&raw mut member2, member1);
        // Move-from member must be in empty state.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicMember<GCed, T, U>>(member1),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        280,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &<BasicMember<GCed, T, U>>::get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn move_test<T: Copy, U: Copy, V: Copy, W: Copy>(heap: *mut Heap)
where
    BasicMember<GCed, V, W>: Assign<CompressedPointer>,
{
    {
        let gced1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            Heap::get_allocation_handle(heap),
        );
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct_from_g_ced_2::<T, U>(member1));
        // Move-from member must be in empty state.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicMember<GCed, T, U>>(member1),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        271,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &<BasicMember<GCed, V, W>>::get(member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        272,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let gced1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            Heap::get_allocation_handle(heap),
        );
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
        let mut member2 = <BasicMember<GCed, V, W>>::new();
        <BasicMember<GCed, V, W>>::assign_basic_member::<T, U>(&raw mut member2, member1);
        // Move-from member must be in empty state.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new::<BasicMember<GCed, T, U>>(member1),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        280,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1".as_ptr(),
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
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"gced1".as_ptr(),
                c"member2.Get()".as_ptr(),
                &raw const gced1,
                &<BasicMember<GCed, V, W>>::get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestMoveTest {
    pub base: MemberTest,
}

impl MemberTestMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        move_test_2::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        move_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        move_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, UntracedMemberTag, NoWriteBarrierPolicy>(heap);
        move_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        move_test_2::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        move_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, UntracedMemberTag, NoWriteBarrierPolicy>(heap);
        move_test::<UntracedMemberTag, NoWriteBarrierPolicy, StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        move_test::<UntracedMemberTag, NoWriteBarrierPolicy, WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        move_test_2::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_move_test_test_info() {
    *MEMBER_TEST_MOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Move".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                285,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                285,
            ),
            UniquePtrMemberTestMoveTest::release(
                &mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestMoveTest>, UniquePtrMemberTestMoveTest>(
                    TestFactoryImpl::<MemberTestMoveTest>::new_member_test_move_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemberTestMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_MOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestMoveTestVtable {
    pub destroy: unsafe fn(*mut MemberTestMoveTest),
    pub delete: unsafe fn(*mut MemberTestMoveTest),
    pub set_up: unsafe fn(*mut MemberTestMoveTest),
    pub tear_down: unsafe fn(*mut MemberTestMoveTest),
    pub test_body: unsafe fn(*mut MemberTestMoveTest),
    pub setup: unsafe fn(*mut MemberTestMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_MOVE_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestMoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTestMoveTestVtable {
            destroy: MemberTestMoveTest::destroy,
            delete: |p0| unsafe {
                MemberTestMoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemberTestMoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn heterogeneous_conversion_test_2<T: Copy, U: Copy>(heap: *mut Heap)
where
    BasicMember<GCed, T, U>: Assign<CompressedPointer> + AssignTreeNode<GCed>,
{
    {
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct_copy(member1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &<BasicMember<GCed, T, U>>::get(member1),
                &<BasicMember<GCed, T, U>>::get(member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::local!(BasicMember<DerivedGCed, T, U>, member1 = <BasicMember<DerivedGCed, T, U>>::construct(make_garbage_collected::<DerivedGCed, AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct_from_derived_g_ced_copy::<T, U>(member1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &<BasicMember<DerivedGCed, T, U>>::get(member1),
                &<BasicMember<GCed, T, U>>::get(member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        let mut member2 = <BasicMember<GCed, T, U>>::new();
        <BasicMember<GCed, T, U>>::assign(&raw mut member2, member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &<BasicMember<GCed, T, U>>::get(member1),
                &<BasicMember<GCed, T, U>>::get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::local!(BasicMember<DerivedGCed, T, U>, member1 = <BasicMember<DerivedGCed, T, U>>::construct(make_garbage_collected::<DerivedGCed, AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        let mut member2 = <BasicMember<GCed, T, U>>::new();
        <BasicMember<GCed, T, U>>::assign_basic_member_copy_derived_g_ced::<T, U>(&raw mut member2, member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &<BasicMember<DerivedGCed, T, U>>::get(member1),
                &<BasicMember<GCed, T, U>>::get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn heterogeneous_conversion_test<T: Copy, U: Copy, V: Copy, W: Copy>(heap: *mut Heap)
where
    BasicMember<GCed, V, W>: Assign<CompressedPointer> + AssignTreeNode<GCed>,
{
    {
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct_from_g_ced_copy::<T, U>(member1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &<BasicMember<GCed, T, U>>::get(member1),
                &<BasicMember<GCed, V, W>>::get(member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::local!(BasicMember<DerivedGCed, T, U>, member1 = <BasicMember<DerivedGCed, T, U>>::construct(make_garbage_collected::<DerivedGCed, AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct_from_derived_g_ced_copy::<T, U>(member1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &<BasicMember<DerivedGCed, T, U>>::get(member1),
                &<BasicMember<GCed, V, W>>::get(member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        let mut member2 = <BasicMember<GCed, V, W>>::new();
        <BasicMember<GCed, V, W>>::assign_basic_member_copy::<T, U>(&raw mut member2, member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &<BasicMember<GCed, T, U>>::get(member1),
                &<BasicMember<GCed, V, W>>::get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::local!(BasicMember<DerivedGCed, T, U>, member1 = <BasicMember<DerivedGCed, T, U>>::construct(make_garbage_collected::<DerivedGCed, AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        let mut member2 = <BasicMember<GCed, V, W>>::new();
        <BasicMember<GCed, V, W>>::assign_basic_member_copy_derived_g_ced::<T, U>(&raw mut member2, member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"member1.Get()".as_ptr(),
                c"member2.Get()".as_ptr(),
                &<BasicMember<DerivedGCed, T, U>>::get(member1),
                &<BasicMember<GCed, V, W>>::get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestHeterogeneousInterfaceTest {
    pub base: MemberTest,
}

impl MemberTestHeterogeneousInterfaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        heterogeneous_conversion_test_2::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        heterogeneous_conversion_test::<
            StrongMemberTag,
            DijkstraWriteBarrierPolicy,
            WeakMemberTag,
            DijkstraWriteBarrierPolicy,
        >(heap);
        heterogeneous_conversion_test::<
            StrongMemberTag,
            DijkstraWriteBarrierPolicy,
            UntracedMemberTag,
            NoWriteBarrierPolicy,
        >(heap);
        heterogeneous_conversion_test::<
            WeakMemberTag,
            DijkstraWriteBarrierPolicy,
            StrongMemberTag,
            DijkstraWriteBarrierPolicy,
        >(heap);
        heterogeneous_conversion_test_2::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        heterogeneous_conversion_test::<
            WeakMemberTag,
            DijkstraWriteBarrierPolicy,
            UntracedMemberTag,
            NoWriteBarrierPolicy,
        >(heap);
        heterogeneous_conversion_test::<
            UntracedMemberTag,
            NoWriteBarrierPolicy,
            StrongMemberTag,
            DijkstraWriteBarrierPolicy,
        >(heap);
        heterogeneous_conversion_test::<
            UntracedMemberTag,
            NoWriteBarrierPolicy,
            WeakMemberTag,
            DijkstraWriteBarrierPolicy,
        >(heap);
        heterogeneous_conversion_test_2::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_HETEROGENEOUS_INTERFACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_heterogeneous_interface_test_test_info() {
    *MEMBER_TEST_HETEROGENEOUS_INTERFACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HeterogeneousInterface".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 329)).0, get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 329), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 329), UniquePtrMemberTestHeterogeneousInterfaceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestHeterogeneousInterfaceTest>, UniquePtrMemberTestHeterogeneousInterfaceTest>(TestFactoryImpl::<MemberTestHeterogeneousInterfaceTest>::new_member_test_heterogeneous_interface_test())).0) as *mut TestFactoryBase)
    };
}

impl MemberTestHeterogeneousInterfaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_HETEROGENEOUS_INTERFACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestHeterogeneousInterfaceTestVtable {
    pub destroy: unsafe fn(*mut MemberTestHeterogeneousInterfaceTest),
    pub delete: unsafe fn(*mut MemberTestHeterogeneousInterfaceTest),
    pub set_up: unsafe fn(*mut MemberTestHeterogeneousInterfaceTest),
    pub tear_down: unsafe fn(*mut MemberTestHeterogeneousInterfaceTest),
    pub test_body: unsafe fn(*mut MemberTestHeterogeneousInterfaceTest),
    pub setup: unsafe fn(*mut MemberTestHeterogeneousInterfaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_HETEROGENEOUS_INTERFACE_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberTestHeterogeneousInterfaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTestHeterogeneousInterfaceTestVtable {
        destroy: MemberTestHeterogeneousInterfaceTest::destroy,
        delete: |p0| unsafe {
            MemberTestHeterogeneousInterfaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberTestHeterogeneousInterfaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn persistent_conversion_test_member_persistent(heap: *mut Heap) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_235_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<StrongPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_518_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent::<StrongPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_persistent_g_ced::<
            StrongPersistentPolicy,
        >(&raw mut member, persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_534_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_persistent::<
            StrongPersistentPolicy,
        >(&raw mut member, persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn persistent_conversion_test_member_weak_persistent(heap: *mut Heap) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_75_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<WeakPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_565_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent::<WeakPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_61_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_persistent_g_ced::<
            WeakPersistentPolicy,
        >(&raw mut member, persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_141_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_persistent::<WeakPersistentPolicy>(
            &raw mut member,
            persistent,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn persistent_conversion_test_untraced_member_persistent(heap: *mut Heap) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_214_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<StrongPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_357_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_from_basic_persistent::<StrongPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_423_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new();
        <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::assign_basic_persistent_g_ced::<
            StrongPersistentPolicy,
        >(&raw mut member, persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_59_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new();
        <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::assign_basic_persistent::<StrongPersistentPolicy>(
            &raw mut member,
            persistent,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn persistent_conversion_test_untraced_member_weak_persistent(heap: *mut Heap) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_215_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<WeakPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_566_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_from_basic_persistent::<WeakPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_77_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new();
        <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::assign_basic_persistent_g_ced::<
            WeakPersistentPolicy,
        >(&raw mut member, persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_533_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new();
        <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::assign_basic_persistent::<WeakPersistentPolicy>(
            &raw mut member,
            persistent,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn persistent_conversion_test_weak_member_persistent(heap: *mut Heap) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_385_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<StrongPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_106_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent::<StrongPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_538_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_persistent_g_ced::<
            StrongPersistentPolicy,
        >(&raw mut member, persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_208_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_persistent::<StrongPersistentPolicy>(
            &raw mut member,
            persistent,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn persistent_conversion_test_weak_member_weak_persistent(heap: *mut Heap) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_48_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<WeakPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_467_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent::<WeakPersistentPolicy>(persistent));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
                    Heap::get_allocation_handle(heap)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_479_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_persistent_g_ced::<
            WeakPersistentPolicy,
        >(&raw mut member, persistent);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<GCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<
                    DerivedGCed,
                    AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                    0,
                >(Heap::get_allocation_handle(heap)),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_266_VALUE.p() })
            )
        );
        let mut member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new();
        <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_persistent::<WeakPersistentPolicy>(
            &raw mut member,
            persistent,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(
                &raw mut gtest_ar,
                c"persistent.Get()".as_ptr(),
                c"member.Get()".as_ptr(),
                &BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::get(persistent),
                &<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestPersistentConversionTest {
    pub base: MemberTest,
}

impl MemberTestPersistentConversionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        persistent_conversion_test_member_persistent(heap);
        persistent_conversion_test_member_weak_persistent(heap);
        persistent_conversion_test_weak_member_persistent(heap);
        persistent_conversion_test_weak_member_weak_persistent(heap);
        persistent_conversion_test_untraced_member_persistent(heap);
        persistent_conversion_test_untraced_member_weak_persistent(heap);
    }
}

pub static MEMBER_TEST_PERSISTENT_CONVERSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_persistent_conversion_test_test_info() {
    *MEMBER_TEST_PERSISTENT_CONVERSION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PersistentConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                373,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                373,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                373,
            ),
            UniquePtrMemberTestPersistentConversionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemberTestPersistentConversionTest>,
                    UniquePtrMemberTestPersistentConversionTest,
                >(
                    TestFactoryImpl::<MemberTestPersistentConversionTest>::new_member_test_persistent_conversion_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemberTestPersistentConversionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_PERSISTENT_CONVERSION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestPersistentConversionTestVtable {
    pub destroy: unsafe fn(*mut MemberTestPersistentConversionTest),
    pub delete: unsafe fn(*mut MemberTestPersistentConversionTest),
    pub set_up: unsafe fn(*mut MemberTestPersistentConversionTest),
    pub tear_down: unsafe fn(*mut MemberTestPersistentConversionTest),
    pub test_body: unsafe fn(*mut MemberTestPersistentConversionTest),
    pub setup: unsafe fn(*mut MemberTestPersistentConversionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_PERSISTENT_CONVERSION_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberTestPersistentConversionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTestPersistentConversionTestVtable {
        destroy: MemberTestPersistentConversionTest::destroy,
        delete: |p0| unsafe {
            MemberTestPersistentConversionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberTestPersistentConversionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn equality_test_2<T: Copy, U: Copy>(heap: *mut Heap)
where
    BasicMember<GCed, T, U>: Assign<CompressedPointer>,
{
    {
        let gced = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            Heap::get_allocation_handle(heap),
        );
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct(gced));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq::<T, U, T, U>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        390,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, T, U, CompressedPointer>(
                        member1, gced
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        391,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, T, U, CompressedPointer>(
                        member2, gced
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        392,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne::<GCed, T, U, GCed, T, U>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        393,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, T, U>(member1, gced)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        394,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, T, U>(member2, gced)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        395,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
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
        <BasicMember<GCed, T, U>>::assign(member2, member1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq::<T, U, T, U>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        398,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, T, U, CompressedPointer>(
                        member1, gced
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        399,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, T, U, CompressedPointer>(
                        member2, gced
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        400,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne::<GCed, T, U, GCed, T, U>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        401,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, T, U>(member1, gced)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        402,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, T, U>(member2, gced)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        403,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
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
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne::<GCed, T, U, GCed, T, U>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        410,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, T, U>(
                        member1,
                        <BasicMember<GCed, T, U>>::get(member2)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        411,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq::<T, U, T, U>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        412,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, T, U, CompressedPointer>(
                        member1,
                        <BasicMember<GCed, T, U>>::get(member2)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        413,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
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
}

pub unsafe fn equality_test<T: Copy, U: Copy, V: Copy, W: Copy>(heap: *mut Heap)
where
    BasicMember<GCed, V, W>: Assign<CompressedPointer>,
{
    {
        let gced = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            Heap::get_allocation_handle(heap),
        );
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct(gced));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq::<T, U, V, W>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        390,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, T, U, CompressedPointer>(
                        member1, gced
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        391,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, V, W, CompressedPointer>(
                        member2, gced
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        392,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne::<GCed, T, U, GCed, V, W>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        393,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, T, U>(member1, gced)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        394,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, V, W>(member2, gced)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        395,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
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
        <BasicMember<GCed, V, W>>::assign_basic_member_copy::<T, U>(member2, member1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq::<T, U, V, W>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        398,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, T, U, CompressedPointer>(
                        member1, gced
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        399,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, V, W, CompressedPointer>(
                        member2, gced
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        400,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 == gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne::<GCed, T, U, GCed, V, W>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        401,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, T, U>(member1, gced)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        402,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != gced".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, V, W>(member2, gced)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        403,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member2 != gced".as_ptr(),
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
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(Heap::get_allocation_handle(heap))));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne::<GCed, T, U, GCed, V, W>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        410,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr::<GCed, T, U>(
                        member1,
                        <BasicMember<GCed, V, W>>::get(member2)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        411,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 != member2.Get()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq::<T, U, V, W>(member1, member2)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        412,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member::<GCed, T, U, CompressedPointer>(
                        member1,
                        <BasicMember<GCed, V, W>>::get(member2)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        413,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member1 == member2.Get()".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestEqualityTestTest {
    pub base: MemberTest,
}

impl MemberTestEqualityTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        equality_test_2::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        equality_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        equality_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, UntracedMemberTag, NoWriteBarrierPolicy>(heap);
        equality_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        equality_test_2::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        equality_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, UntracedMemberTag, NoWriteBarrierPolicy>(heap);
        equality_test::<UntracedMemberTag, NoWriteBarrierPolicy, StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        equality_test::<UntracedMemberTag, NoWriteBarrierPolicy, WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        equality_test_2::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_EQUALITY_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_equality_test_test_test_info() {
    *MEMBER_TEST_EQUALITY_TEST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EqualityTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                417,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                417,
            ),
            UniquePtrMemberTestEqualityTestTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemberTestEqualityTestTest>,
                    UniquePtrMemberTestEqualityTestTest,
                >(
                    TestFactoryImpl::<MemberTestEqualityTestTest>::new_member_test_equality_test_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemberTestEqualityTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_EQUALITY_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestEqualityTestTestVtable {
    pub destroy: unsafe fn(*mut MemberTestEqualityTestTest),
    pub delete: unsafe fn(*mut MemberTestEqualityTestTest),
    pub set_up: unsafe fn(*mut MemberTestEqualityTestTest),
    pub tear_down: unsafe fn(*mut MemberTestEqualityTestTest),
    pub test_body: unsafe fn(*mut MemberTestEqualityTestTest),
    pub setup: unsafe fn(*mut MemberTestEqualityTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_EQUALITY_TEST_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestEqualityTestTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTestEqualityTestTestVtable {
            destroy: MemberTestEqualityTestTest::destroy,
            delete: |p0| unsafe {
                MemberTestEqualityTestTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemberTestEqualityTestTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestHeterogeneousEqualityTestTest {
    pub base: MemberTest,
}

impl MemberTestHeterogeneousEqualityTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        let heap = TestWithHeap::get_heap(&raw const (*this).base.base.base);
        let gced = make_garbage_collected::<
            DerivedGCed,
            AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
            0,
        >(Heap::get_allocation_handle(heap));
        let derived: *mut DerivedMixin =
            if gced.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*gced).base_derived_mixin };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<rt::c_void>(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(gced)".as_ptr(),
                c"reinterpret_cast<void*>(derived)".as_ptr(),
                &(gced as *mut rt::c_void),
                &(derived as *mut rt::c_void),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let gced = make_garbage_collected::<
                DerivedGCed,
                AllocationDispatcher<DerivedGCed, { CanContainMixins::Yes as i32 }>,
                0,
            >(Heap::get_allocation_handle(heap));
            rt::local!(BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(gced));
            {
                // Construct from raw.
                rt::local!(BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(if gced.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*gced).base_derived_mixin }));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(member::eq(member, mixin)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                450,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == mixin".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_member::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                                CompressedPointer,
                            >(member, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                450,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_member_derived_mixin(mixin, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                450,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin == gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(ne::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                                DerivedMixin,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                            >(member, mixin)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                450,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != mixin".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(ne_ptr::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                            >(member, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                450,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(member::ne(mixin, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                450,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin != gced".as_ptr(),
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
                // Copy construct from member.
                rt::local!(BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_derived_g_ced_copy(member));
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(member::eq(member, mixin)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                455,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == mixin".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_member::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                                CompressedPointer,
                            >(member, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                455,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_member_derived_mixin(mixin, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                455,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin == gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(ne::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                                DerivedMixin,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                            >(member, mixin)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                455,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != mixin".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(ne_ptr::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                            >(member, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                455,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(member::ne(mixin, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                455,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin != gced".as_ptr(),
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
                // Move construct from member.
                rt::local!(BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_derived_g_ced(member));
                <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(member, gced);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(member::eq(member, mixin)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                461,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == mixin".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_member::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                                CompressedPointer,
                            >(member, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                461,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member == gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(eq_member_derived_mixin(mixin, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                461,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin == gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(ne::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                                DerivedMixin,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                            >(member, mixin)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                461,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != mixin".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(ne_ptr::<
                                DerivedGCed,
                                StrongMemberTag,
                                DijkstraWriteBarrierPolicy,
                            >(member, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                461,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"member != gced".as_ptr(),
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
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(member::ne(mixin, gced)),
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
                                string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                                461,
                                string::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"mixin != gced".as_ptr(),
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
            // Copy assign from member.
            let mut mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
            <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_member_copy(
                &raw mut mixin,
                member,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(member::eq(member, &raw const mixin)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            467,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member == mixin".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_member::<
                            DerivedGCed,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                            CompressedPointer,
                        >(member, gced)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            467,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member == gced".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_member_derived_mixin(&raw const mixin, gced)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            467,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mixin == gced".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne::<
                            DerivedGCed,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                            DerivedMixin,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                        >(
                            member, &raw const mixin
                        )),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            467,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member != mixin".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne_ptr::<
                            DerivedGCed,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                        >(member, gced)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            467,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member != gced".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(member::ne(&raw const mixin, gced)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            467,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mixin != gced".as_ptr(),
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
            // Move assign from member.
            let mut mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
            <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_basic_member(
                &raw mut mixin,
                member,
            );
            <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(member, gced);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(member::eq(member, &raw const mixin)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            474,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member == mixin".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_member::<
                            DerivedGCed,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                            CompressedPointer,
                        >(member, gced)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            474,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member == gced".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_member_derived_mixin(&raw const mixin, gced)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            474,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mixin == gced".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne::<
                            DerivedGCed,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                            DerivedMixin,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                        >(
                            member, &raw const mixin
                        )),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            474,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member != mixin".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne_ptr::<
                            DerivedGCed,
                            StrongMemberTag,
                            DijkstraWriteBarrierPolicy,
                        >(member, gced)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            474,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"member != gced".as_ptr(),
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
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(member::ne(&raw const mixin, gced)),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            474,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mixin != gced".as_ptr(),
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
    }
}

pub static MEMBER_TEST_HETEROGENEOUS_EQUALITY_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_heterogeneous_equality_test_test_test_info() {
    *MEMBER_TEST_HETEROGENEOUS_EQUALITY_TEST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HeterogeneousEqualityTest".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 430)).0, get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 430), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 430), UniquePtrMemberTestHeterogeneousEqualityTestTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestHeterogeneousEqualityTestTest>, UniquePtrMemberTestHeterogeneousEqualityTestTest>(TestFactoryImpl::<MemberTestHeterogeneousEqualityTestTest>::new_member_test_heterogeneous_equality_test_test())).0) as *mut TestFactoryBase)
    };
}

impl MemberTestHeterogeneousEqualityTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_HETEROGENEOUS_EQUALITY_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestHeterogeneousEqualityTestTestVtable {
    pub destroy: unsafe fn(*mut MemberTestHeterogeneousEqualityTestTest),
    pub delete: unsafe fn(*mut MemberTestHeterogeneousEqualityTestTest),
    pub set_up: unsafe fn(*mut MemberTestHeterogeneousEqualityTestTest),
    pub tear_down: unsafe fn(*mut MemberTestHeterogeneousEqualityTestTest),
    pub test_body: unsafe fn(*mut MemberTestHeterogeneousEqualityTestTest),
    pub setup: unsafe fn(*mut MemberTestHeterogeneousEqualityTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_HETEROGENEOUS_EQUALITY_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberTestHeterogeneousEqualityTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTestHeterogeneousEqualityTestTestVtable {
        destroy: MemberTestHeterogeneousEqualityTestTest::destroy,
        delete: |p0| unsafe {
            MemberTestHeterogeneousEqualityTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberTestHeterogeneousEqualityTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestWriteBarrierTriggeredTest {
    pub base: MemberTest,
}

impl MemberTestWriteBarrierTriggeredTest {
    pub unsafe fn test_body(this: *mut Self) {
        *INITIALIZING_WRITE_BARRIERS_TRIGGERED.p() = 0;
        *ASSIGNING_WRITE_BARRIERS_TRIGGERED.p() = 0;
        let gced = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
        );
        rt::local!(member1 = MemberWithCustomBarrier::construct_from_g_ced(gced));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &0,
                ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        486,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MemberWithCustomBarrier::assign_ptr(member1, gced);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        488,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &1,
                ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        489,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MemberWithCustomBarrier::assign_mutrtcvoid(member1, std::ptr::null_mut::<rt::c_void>());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &1,
                ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut member2 = MemberWithCustomBarrier::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        // No initializing barriers for std::nullptr_t.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &1,
                ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MemberWithCustomBarrier::assign_sentinel_pointer(&raw mut member2, SENTINEL_POINTER);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SentinelPointer, *mut GCed>(
                &raw mut gtest_ar,
                c"kSentinelPointer".as_ptr(),
                c"member2.Get()".as_ptr(),
                SENTINEL_POINTER_STATIC.p(),
                &MemberWithCustomBarrier::get(&raw const member2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        498,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SentinelPointer, MemberWithCustomBarrier>(
                &raw mut gtest_ar,
                c"kSentinelPointer".as_ptr(),
                c"member2".as_ptr(),
                SENTINEL_POINTER_STATIC.p(),
                &raw const member2,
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        499,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // No initializing barriers for pointer sentinel.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered".as_ptr(),
                &1,
                INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        501,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &1,
                ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        502,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        MemberWithCustomBarrier::swap(&raw mut member2, member1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered".as_ptr(),
                &3,
                ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        504,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMBER_TEST_WRITE_BARRIER_TRIGGERED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_write_barrier_triggered_test_test_info() {
    *MEMBER_TEST_WRITE_BARRIER_TRIGGERED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierTriggered".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 480)).0, get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 480), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 480), UniquePtrMemberTestWriteBarrierTriggeredTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestWriteBarrierTriggeredTest>, UniquePtrMemberTestWriteBarrierTriggeredTest>(TestFactoryImpl::<MemberTestWriteBarrierTriggeredTest>::new_member_test_write_barrier_triggered_test())).0) as *mut TestFactoryBase)
    };
}

impl MemberTestWriteBarrierTriggeredTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_WRITE_BARRIER_TRIGGERED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestWriteBarrierTriggeredTestVtable {
    pub destroy: unsafe fn(*mut MemberTestWriteBarrierTriggeredTest),
    pub delete: unsafe fn(*mut MemberTestWriteBarrierTriggeredTest),
    pub set_up: unsafe fn(*mut MemberTestWriteBarrierTriggeredTest),
    pub tear_down: unsafe fn(*mut MemberTestWriteBarrierTriggeredTest),
    pub test_body: unsafe fn(*mut MemberTestWriteBarrierTriggeredTest),
    pub setup: unsafe fn(*mut MemberTestWriteBarrierTriggeredTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_WRITE_BARRIER_TRIGGERED_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberTestWriteBarrierTriggeredTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTestWriteBarrierTriggeredTestVtable {
        destroy: MemberTestWriteBarrierTriggeredTest::destroy,
        delete: |p0| unsafe {
            MemberTestWriteBarrierTriggeredTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberTestWriteBarrierTriggeredTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestCheckingPolicyTest {
    pub base: MemberTest,
}

impl MemberTestCheckingPolicyTest {
    pub unsafe fn test_body(this: *mut Self) {
        *CHECKS_TRIGGERED.p() = 0;
        for _ in 0..TEST_BODY_ELEMENTS {
            {
                rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, t = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct(make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base))));
                VectorGCedBasicMember::push_back_g_ced(CUSTOM_CHECKING_POLICY_CACHED.p(), t);
            }
        }
        let mut member = MemberWithCustomChecking::new();
        let mut begin = VectorGCedBasicMember::begin_mut(CUSTOM_CHECKING_POLICY_CACHED.p());
        let end = VectorGCedBasicMember::end_mut(CUSTOM_CHECKING_POLICY_CACHED.p());
        while !eq_wrap_iter::<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>(begin, end) {
            let item = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::to_g_ced_ptr(begin.deref());
            MemberWithCustomChecking::assign_ptr(&raw mut member, item);
            __wrap_iter::<*mut BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::inc(&raw mut begin);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"CustomCheckingPolicy::Cached.size()".as_ptr(),
                c"CustomCheckingPolicy::ChecksTriggered".as_ptr(),
                &VectorGCedBasicMember::size(CUSTOM_CHECKING_POLICY_CACHED.p()),
                CHECKS_TRIGGERED.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        521,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMBER_TEST_CHECKING_POLICY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_checking_policy_test_test_info() {
    *MEMBER_TEST_CHECKING_POLICY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CheckingPolicy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                507,
            ))
            .0,
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                507,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                507,
            ),
            UniquePtrMemberTestCheckingPolicyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemberTestCheckingPolicyTest>,
                    UniquePtrMemberTestCheckingPolicyTest,
                >(
                    TestFactoryImpl::<MemberTestCheckingPolicyTest>::new_member_test_checking_policy_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_ELEMENTS: usize = 64;

impl MemberTestCheckingPolicyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_CHECKING_POLICY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestCheckingPolicyTestVtable {
    pub destroy: unsafe fn(*mut MemberTestCheckingPolicyTest),
    pub delete: unsafe fn(*mut MemberTestCheckingPolicyTest),
    pub set_up: unsafe fn(*mut MemberTestCheckingPolicyTest),
    pub tear_down: unsafe fn(*mut MemberTestCheckingPolicyTest),
    pub test_body: unsafe fn(*mut MemberTestCheckingPolicyTest),
    pub setup: unsafe fn(*mut MemberTestCheckingPolicyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_CHECKING_POLICY_TEST_VTABLE: rt::Const<(rt::VTable<MemberTestCheckingPolicyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemberTestCheckingPolicyTestVtable {
            destroy: MemberTestCheckingPolicyTest::destroy,
            delete: |p0| unsafe {
                MemberTestCheckingPolicyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MemberTestCheckingPolicyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTest {
    pub base: TestWithHeap,
}

impl MemberHeapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_HEAP_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestVtable {
    pub destroy: unsafe fn(*mut MemberHeapTest),
    pub delete: unsafe fn(*mut MemberHeapTest),
    pub set_up: unsafe fn(*mut MemberHeapTest),
    pub tear_down: unsafe fn(*mut MemberHeapTest),
    pub test_body: unsafe fn(*mut MemberHeapTest),
    pub setup: unsafe fn(*mut MemberHeapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_HEAP_TEST_VTABLE: rt::Const<(rt::VTable<MemberHeapTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberHeapTestVtable {
        destroy: MemberHeapTest::destroy,
        delete: |p0| unsafe {
            MemberHeapTest::destroy(p0);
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
pub struct GCedWithMembers {
    pub strong_nested: BasicMember<GCedWithMembers, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub weak_nested: BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithMembers {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Self::construct_with_strong(this, std::ptr::null_mut::<Self>(), std::ptr::null_mut::<Self>());
    }

    #[inline]
    pub unsafe fn construct_with_strong(this: *mut Self, strong: *mut Self, weak: *mut Self) {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).strong_nested,
            strong,
        );
        <BasicMember<Self, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(&raw mut (*this).weak_nested, weak);
        *LIVE_COUNT.p() = (*LIVE_COUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *LIVE_COUNT.p() = (*LIVE_COUNT.p()).wrapping_sub(1); }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_g_ced_with_members(visitor, &raw const (*this).strong_nested);
        Visitor::trace_g_ced_with_members_2(visitor, &raw const (*this).weak_nested);
    }

    #[inline]
    pub unsafe fn was_nested_cleared(this: *const Self) -> bool {
        !<BasicMember<Self, WeakMemberTag, DijkstraWriteBarrierPolicy>>::to_bool(&raw const (*this).weak_nested)
    }
}

rt::forward!(GCedWithMembers as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(GCedWithMembers as ConstructWithIsolate<GCedWithMembers, *mut GCedWithMembers>: construct(this: *mut Self, strong: *mut Self, weak: *mut Self) = Self::construct_with_strong);
rt::forward!(GCedWithMembers as DynDestroy: dyn_destroy(this: *mut Self) = Self::destroy);

pub static LIVE_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestMemberRetainsObjectTest {
    pub base: MemberHeapTest,
}

impl MemberHeapTestMemberRetainsObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &0,
                LIVE_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        556,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut nested_object = make_garbage_collected_allocation_handle_3::<
                GCedWithMembers,
                { CanContainMixins::No as i32 },
            >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
            rt::object!(
                gced_with_members =
                    BasicPersistent::<GCedWithMembers, StrongPersistentPolicy>::construct_g_ced_with_members(
                        make_garbage_collected_5::<
                            *mut *mut GCedWithMembers,
                            *mut *mut GCedWithMembers,
                            GCedWithMembers,
                            *mut *mut GCedWithMembers,
                            *mut *mut GCedWithMembers,
                        >(
                            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                            &raw mut nested_object,
                            &raw mut nested_object
                        ),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_450_VALUE.p() })
                    )
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"GCedWithMembers::live_count_".as_ptr(),
                    &2,
                    LIVE_COUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            563,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            TestWithHeap::precise_gc(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"GCedWithMembers::live_count_".as_ptr(),
                    &2,
                    LIVE_COUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                            565,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GCedWithMembers::was_nested_cleared(
                            BasicPersistent::<GCedWithMembers, StrongPersistentPolicy>::arrow(gced_with_members)
                        )),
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
                            string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                            566,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"gced_with_members->WasNestedCleared()".as_ptr(),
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
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &0,
                LIVE_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        569,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut nested_object = make_garbage_collected_allocation_handle_3::<
            GCedWithMembers,
            { CanContainMixins::No as i32 },
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        let gced_with_members = make_garbage_collected_5::<
            *mut *mut GCedWithMembers,
            *mut *mut GCedWithMembers,
            GCedWithMembers,
            *mut *mut GCedWithMembers,
            *mut *mut GCedWithMembers,
        >(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &raw mut nested_object,
            &raw mut nested_object,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &2,
                LIVE_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        575,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        TestWithHeap::conservative_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &2,
                LIVE_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GCedWithMembers::was_nested_cleared(
                        gced_with_members
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        578,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"gced_with_members->WasNestedCleared()".as_ptr(),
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
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &0,
                LIVE_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMBER_HEAP_TEST_MEMBER_RETAINS_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_heap_test_member_retains_object_test_test_info() {
    *MEMBER_HEAP_TEST_MEMBER_RETAINS_OBJECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MemberRetainsObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 555)).0, get_type_id_member_heap_test(), SuiteApiResolver::<MemberHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 555), SuiteApiResolver::<MemberHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 555), UniquePtrMemberHeapTestMemberRetainsObjectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberHeapTestMemberRetainsObjectTest>, UniquePtrMemberHeapTestMemberRetainsObjectTest>(TestFactoryImpl::<MemberHeapTestMemberRetainsObjectTest>::new_member_heap_test_member_retains_object_test())).0) as *mut TestFactoryBase)
    };
}

impl MemberHeapTestMemberRetainsObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberHeapTest::construct(this as *mut MemberHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_HEAP_TEST_MEMBER_RETAINS_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberHeapTest::destroy(this as *mut MemberHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestMemberRetainsObjectTestVtable {
    pub destroy: unsafe fn(*mut MemberHeapTestMemberRetainsObjectTest),
    pub delete: unsafe fn(*mut MemberHeapTestMemberRetainsObjectTest),
    pub set_up: unsafe fn(*mut MemberHeapTestMemberRetainsObjectTest),
    pub tear_down: unsafe fn(*mut MemberHeapTestMemberRetainsObjectTest),
    pub test_body: unsafe fn(*mut MemberHeapTestMemberRetainsObjectTest),
    pub setup: unsafe fn(*mut MemberHeapTestMemberRetainsObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_HEAP_TEST_MEMBER_RETAINS_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberHeapTestMemberRetainsObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberHeapTestMemberRetainsObjectTestVtable {
        destroy: MemberHeapTestMemberRetainsObjectTest::destroy,
        delete: |p0| unsafe {
            MemberHeapTestMemberRetainsObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberHeapTestMemberRetainsObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestWeakMemberDoesNotRetainObjectTest {
    pub base: MemberHeapTest,
}

impl MemberHeapTestWeakMemberDoesNotRetainObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &0,
                LIVE_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        585,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut weak_nested = make_garbage_collected_allocation_handle_3::<
            GCedWithMembers,
            { CanContainMixins::No as i32 },
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base));
        rt::object!(
            gced_with_members =
                BasicPersistent::<GCedWithMembers, StrongPersistentPolicy>::construct_g_ced_with_members(
                    make_garbage_collected_mutrtcvoid::<GCedWithMembers, GCedWithMembers>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                        &mut std::ptr::null_mut::<rt::c_void>(),
                        &raw mut weak_nested
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_537_VALUE.p() })
                )
        );
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithMembers::live_count_".as_ptr(),
                &1,
                LIVE_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        592,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GCedWithMembers::was_nested_cleared(
                        BasicPersistent::<GCedWithMembers, StrongPersistentPolicy>::arrow(gced_with_members)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        593,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"gced_with_members->WasNestedCleared()".as_ptr(),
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

pub static MEMBER_HEAP_TEST_WEAK_MEMBER_DOES_NOT_RETAIN_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_member_heap_test_weak_member_does_not_retain_object_test_test_info() {
    *MEMBER_HEAP_TEST_WEAK_MEMBER_DOES_NOT_RETAIN_OBJECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WeakMemberDoesNotRetainObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 584)).0, get_type_id_member_heap_test(), SuiteApiResolver::<MemberHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 584), SuiteApiResolver::<MemberHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 584), UniquePtrMemberHeapTestWeakMemberDoesNotRetainObjectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberHeapTestWeakMemberDoesNotRetainObjectTest>, UniquePtrMemberHeapTestWeakMemberDoesNotRetainObjectTest>(TestFactoryImpl::<MemberHeapTestWeakMemberDoesNotRetainObjectTest>::new_member_heap_test_weak_member_does_not_retain_object_test())).0) as *mut TestFactoryBase)
    };
}

impl MemberHeapTestWeakMemberDoesNotRetainObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberHeapTest::construct(this as *mut MemberHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_HEAP_TEST_WEAK_MEMBER_DOES_NOT_RETAIN_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberHeapTest::destroy(this as *mut MemberHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestWeakMemberDoesNotRetainObjectTestVtable {
    pub destroy: unsafe fn(*mut MemberHeapTestWeakMemberDoesNotRetainObjectTest),
    pub delete: unsafe fn(*mut MemberHeapTestWeakMemberDoesNotRetainObjectTest),
    pub set_up: unsafe fn(*mut MemberHeapTestWeakMemberDoesNotRetainObjectTest),
    pub tear_down: unsafe fn(*mut MemberHeapTestWeakMemberDoesNotRetainObjectTest),
    pub test_body: unsafe fn(*mut MemberHeapTestWeakMemberDoesNotRetainObjectTest),
    pub setup: unsafe fn(*mut MemberHeapTestWeakMemberDoesNotRetainObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_HEAP_TEST_WEAK_MEMBER_DOES_NOT_RETAIN_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberHeapTestWeakMemberDoesNotRetainObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberHeapTestWeakMemberDoesNotRetainObjectTestVtable {
        destroy: MemberHeapTestWeakMemberDoesNotRetainObjectTest::destroy,
        delete: |p0| unsafe {
            MemberHeapTestWeakMemberDoesNotRetainObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberHeapTestWeakMemberDoesNotRetainObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithConstWeakMember {
    pub weak_member: BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithConstWeakMember {
    #[inline]
    pub unsafe fn construct(this: *mut Self, weak: *const GCedWithMembers) {
        <BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_g_ced_with_members(
            &raw mut (*this).weak_member,
            weak,
        );
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_g_ced_with_members_const(visitor, &raw const (*this).weak_member);
    }

    #[inline]
    pub unsafe fn weak_member(this: *const Self) -> *const GCedWithMembers {
        <BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>>::to_g_ced_with_members_ptr(
            &raw const (*this).weak_member,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestConstWeakRefIsClearedOnGCTest {
    pub base: MemberHeapTest,
}

impl MemberHeapTestConstWeakRefIsClearedOnGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            weak_persistent = BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::construct_g_ced_with_members(
                make_garbage_collected_allocation_handle_3::<GCedWithMembers, { CanContainMixins::No as i32 }>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_73_VALUE.p() })
            )
        );
        rt::object!(persistent = BasicPersistent::<GCedWithConstWeakMember, StrongPersistentPolicy>::construct_g_ced_with_const_weak_member(make_garbage_collected_3::<*const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>, GCedWithConstWeakMember, *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>, 0>(TestWithHeap::get_allocation_handle(&raw const (*this).base.base), weak_persistent), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_429_VALUE.p() })));
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_g_ced_with_members(weak_persistent),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        619,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"weak_persistent".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_ptr::<GCedWithMembers>(
                        GCedWithConstWeakMember::weak_member(BasicPersistent::<
                            GCedWithConstWeakMember,
                            StrongPersistentPolicy,
                        >::arrow(persistent))
                    ),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        620,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"persistent->weak_member()".as_ptr(),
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
}

pub static MEMBER_HEAP_TEST_CONST_WEAK_REF_IS_CLEARED_ON_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_member_heap_test_const_weak_ref_is_cleared_on_gc_test_test_info() {
    *MEMBER_HEAP_TEST_CONST_WEAK_REF_IS_CLEARED_ON_GC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConstWeakRefIsClearedOnGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 612)).0, get_type_id_member_heap_test(), SuiteApiResolver::<MemberHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 612), SuiteApiResolver::<MemberHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 612), UniquePtrMemberHeapTestConstWeakRefIsClearedOnGCTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberHeapTestConstWeakRefIsClearedOnGCTest>, UniquePtrMemberHeapTestConstWeakRefIsClearedOnGCTest>(TestFactoryImpl::<MemberHeapTestConstWeakRefIsClearedOnGCTest>::new_member_heap_test_const_weak_ref_is_cleared_on_gc_test())).0) as *mut TestFactoryBase)
    };
}

impl MemberHeapTestConstWeakRefIsClearedOnGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberHeapTest::construct(this as *mut MemberHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_HEAP_TEST_CONST_WEAK_REF_IS_CLEARED_ON_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberHeapTest::destroy(this as *mut MemberHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestConstWeakRefIsClearedOnGCTestVtable {
    pub destroy: unsafe fn(*mut MemberHeapTestConstWeakRefIsClearedOnGCTest),
    pub delete: unsafe fn(*mut MemberHeapTestConstWeakRefIsClearedOnGCTest),
    pub set_up: unsafe fn(*mut MemberHeapTestConstWeakRefIsClearedOnGCTest),
    pub tear_down: unsafe fn(*mut MemberHeapTestConstWeakRefIsClearedOnGCTest),
    pub test_body: unsafe fn(*mut MemberHeapTestConstWeakRefIsClearedOnGCTest),
    pub setup: unsafe fn(*mut MemberHeapTestConstWeakRefIsClearedOnGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_HEAP_TEST_CONST_WEAK_REF_IS_CLEARED_ON_GC_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberHeapTestConstWeakRefIsClearedOnGCTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberHeapTestConstWeakRefIsClearedOnGCTestVtable {
        destroy: MemberHeapTestConstWeakRefIsClearedOnGCTest::destroy,
        delete: |p0| unsafe {
            MemberHeapTestConstWeakRefIsClearedOnGCTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberHeapTestConstWeakRefIsClearedOnGCTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestCompressedPointerFindCandidatesTest {
    pub base: MemberTest,
}

impl MemberTestCompressedPointerFindCandidatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let try_find = |candidate: *const rt::c_void, needle: *const rt::c_void| -> bool {
            let mut found = false;
            CompressedPointer::visit_possible_pointers(needle, {
                let found = &raw mut found;
                move |address: *const rt::c_void| {
                    if candidate == address {
                        *found = true;
                    }
                }
            });
            found
        };
        let compress_in_lower_halfword =
            |address: *const rt::c_void| CompressedPointer::compress(address) as usize as *mut rt::c_void;
        let compress_in_upper_halfword = |address: *const rt::c_void| {
            (CompressedPointer::compress(address) as usize).wrapping_shl((size_of::<u32>() * 8) as u32)
                as *mut rt::c_void
        };
        let decompress_partially = |address: *const rt::c_void| {
            ((CompressedPointer::compress(address) as usize) << POINTER_COMPRESSION_SHIFT) as *mut rt::c_void
        };
        let base = CagedHeapBase::get_base();
        // There's at least one page that is not used in the beginning of the cage.
        let begin_needle = base.wrapping_add(ASSUMED_CAGE_RED_ZONE) as *mut rt::c_void;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(begin_needle, begin_needle)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        740,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(begin_needle, begin_needle)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        begin_needle,
                        compress_in_lower_halfword(begin_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        741,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(begin_needle, compress_in_lower_halfword(begin_needle))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        begin_needle,
                        compress_in_upper_halfword(begin_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        742,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(begin_needle, compress_in_upper_halfword(begin_needle))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        begin_needle,
                        decompress_partially(begin_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        743,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(begin_needle, decompress_partially(begin_needle))".as_ptr(),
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
        const { assert!(CAGED_HEAP_MAX_RESERVATION_SIZE % ALLOCATION_GRANULARITY == 0) };
        let end_needle = base.wrapping_add(RESERVATION_SIZE).wrapping_sub(ALLOCATION_GRANULARITY) as *mut rt::c_void;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(end_needle, end_needle)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        750,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(end_needle, end_needle)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        end_needle,
                        compress_in_lower_halfword(end_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        751,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(end_needle, compress_in_lower_halfword(end_needle))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        end_needle,
                        compress_in_upper_halfword(end_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        752,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(end_needle, compress_in_upper_halfword(end_needle))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        end_needle,
                        decompress_partially(end_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        753,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(end_needle, decompress_partially(end_needle))".as_ptr(),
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
        const { assert!(CAGED_HEAP_MAX_RESERVATION_SIZE / 2 % ALLOCATION_GRANULARITY == 0) };
        let mid_needle = base.wrapping_add(MID_OFFSET) as *mut rt::c_void;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(mid_needle, mid_needle)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        758,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(mid_needle, mid_needle)".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        mid_needle,
                        compress_in_lower_halfword(mid_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        759,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(mid_needle, compress_in_lower_halfword(mid_needle))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        mid_needle,
                        compress_in_upper_halfword(mid_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        760,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(mid_needle, compress_in_upper_halfword(mid_needle))".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(try_find(
                        mid_needle,
                        decompress_partially(mid_needle)
                    )),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        761,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"try_find(mid_needle, decompress_partially(mid_needle))".as_ptr(),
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

pub static MEMBER_TEST_COMPRESSED_POINTER_FIND_CANDIDATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_member_test_compressed_pointer_find_candidates_test_test_info() {
    *MEMBER_TEST_COMPRESSED_POINTER_FIND_CANDIDATES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompressedPointerFindCandidates".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 709)).0, get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 709), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 709), UniquePtrMemberTestCompressedPointerFindCandidatesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestCompressedPointerFindCandidatesTest>, UniquePtrMemberTestCompressedPointerFindCandidatesTest>(TestFactoryImpl::<MemberTestCompressedPointerFindCandidatesTest>::new_member_test_compressed_pointer_find_candidates_test())).0) as *mut TestFactoryBase)
    };
}

/// There's at least one page that is not used in the beginning of the cage.
pub const ASSUMED_CAGE_RED_ZONE: usize = PAGE_SIZE;

pub const RESERVATION_SIZE: usize = CAGED_HEAP_MAX_RESERVATION_SIZE;

pub const MID_OFFSET: usize = CAGED_HEAP_MAX_RESERVATION_SIZE / 2;

impl MemberTestCompressedPointerFindCandidatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_COMPRESSED_POINTER_FIND_CANDIDATES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestCompressedPointerFindCandidatesTestVtable {
    pub destroy: unsafe fn(*mut MemberTestCompressedPointerFindCandidatesTest),
    pub delete: unsafe fn(*mut MemberTestCompressedPointerFindCandidatesTest),
    pub set_up: unsafe fn(*mut MemberTestCompressedPointerFindCandidatesTest),
    pub tear_down: unsafe fn(*mut MemberTestCompressedPointerFindCandidatesTest),
    pub test_body: unsafe fn(*mut MemberTestCompressedPointerFindCandidatesTest),
    pub setup: unsafe fn(*mut MemberTestCompressedPointerFindCandidatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_COMPRESSED_POINTER_FIND_CANDIDATES_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberTestCompressedPointerFindCandidatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTestCompressedPointerFindCandidatesTestVtable {
        destroy: MemberTestCompressedPointerFindCandidatesTest::destroy,
        delete: |p0| unsafe {
            MemberTestCompressedPointerFindCandidatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberTestCompressedPointerFindCandidatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Define two distinct tag types for TaggedUncompressedMember
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTag1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTag2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest {
    pub base: MemberTest,
}

impl MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj1 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
        );
        let obj2 = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
        );
        rt::local!(member = TaggedUncompressedMember::construct(TestTag1 { _empty: 0 }, obj1));
        // Change pointer, keep TestTag1.
        TaggedUncompressedMember::set_as_test_tag1(member, obj2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TaggedUncompressedMember::is_test_tag1(member)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        778,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Is<TestTag1>()".as_ptr(),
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
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"obj2".as_ptr(),
                c"member.GetUntagged()".as_ptr(),
                &raw const obj2,
                &TaggedUncompressedMember::get_untagged(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        779,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"obj2".as_ptr(),
                c"member.GetAs<TestTag1>()".as_ptr(),
                &raw const obj2,
                &TaggedUncompressedMember::get_as_test_tag1(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        780,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Change to TestTag2 with obj1.
        TaggedUncompressedMember::set_as_test_tag2(member, obj1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TaggedUncompressedMember::is_test_tag2(member)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        784,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Is<TestTag2>()".as_ptr(),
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
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TaggedUncompressedMember::is_test_tag1(member)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        785,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Is<TestTag1>()".as_ptr(),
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
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"obj1".as_ptr(),
                c"member.GetUntagged()".as_ptr(),
                &raw const obj1,
                &TaggedUncompressedMember::get_untagged(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        786,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"obj1".as_ptr(),
                c"member.GetAs<TestTag2>()".as_ptr(),
                &raw const obj1,
                &TaggedUncompressedMember::get_as_test_tag2(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        787,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Change back to TestTag1 with obj2.
        TaggedUncompressedMember::set_as_test_tag1(member, obj2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(TaggedUncompressedMember::is_test_tag1(member)),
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
                        string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc"),
                        791,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"member.Is<TestTag1>()".as_ptr(),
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
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"obj2".as_ptr(),
                c"member.GetUntagged()".as_ptr(),
                &raw const obj2,
                &TaggedUncompressedMember::get_untagged(member),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        792,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_SET_AS_AND_STATE_CHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_member_test_tagged_uncompressed_member_set_as_and_state_change_test_test_info() {
    *MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_SET_AS_AND_STATE_CHANGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TaggedUncompressedMemberSetAsAndStateChange".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 770)).0, get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 770), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 770), UniquePtrMemberTestTaggedUncompressedMemberSetAsAndStateChangeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest>, UniquePtrMemberTestTaggedUncompressedMemberSetAsAndStateChangeTest>(TestFactoryImpl::<MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest>::new_member_test_tagged_uncompressed_member_set_as_and_state_change_test())).0) as *mut TestFactoryBase)
    };
}

impl MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_SET_AS_AND_STATE_CHANGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestTaggedUncompressedMemberSetAsAndStateChangeTestVtable {
    pub destroy: unsafe fn(*mut MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest),
    pub delete: unsafe fn(*mut MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest),
    pub set_up: unsafe fn(*mut MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest),
    pub tear_down: unsafe fn(*mut MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest),
    pub test_body: unsafe fn(*mut MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest),
    pub setup:
        unsafe fn(*mut MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_SET_AS_AND_STATE_CHANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberTestTaggedUncompressedMemberSetAsAndStateChangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTestTaggedUncompressedMemberSetAsAndStateChangeTestVtable {
        destroy: MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest::destroy,
        delete: |p0| unsafe {
            MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestTaggedUncompressedMemberTryGetAsTest {
    pub base: MemberTest,
}

impl MemberTestTaggedUncompressedMemberTryGetAsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = make_garbage_collected::<GCed, AllocationDispatcher<GCed, { CanContainMixins::No as i32 }>, 0>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base),
        );
        // Constructed with TestTag1.
        rt::local!(member_t1 = TaggedUncompressedMember::construct(TestTag1 { _empty: 0 }, obj));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"obj".as_ptr(),
                c"member_t1.TryGetAs<TestTag1>()".as_ptr(),
                &raw const obj,
                &TaggedUncompressedMember::try_get_as_test_tag1(member_t1),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        801,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"member_t1.TryGetAs<TestTag2>()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                TaggedUncompressedMember::try_get_as_test_tag2(member_t1),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        802,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Constructed with TestTag2.
        rt::local!(member_t2 = TaggedUncompressedMember::construct_test_tag2(TestTag2 { _empty: 0 }, obj));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"member_t2.TryGetAs<TestTag1>()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                TaggedUncompressedMember::try_get_as_test_tag1(member_t2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        807,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCed, *mut GCed>(
                &raw mut gtest_ar,
                c"obj".as_ptr(),
                c"member_t2.TryGetAs<TestTag2>()".as_ptr(),
                &raw const obj,
                &TaggedUncompressedMember::try_get_as_test_tag2(member_t2),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        808,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Test with nullptr.
        rt::local!(
            member_null = TaggedUncompressedMember::construct(TestTag1 { _empty: 0 }, std::ptr::null_mut::<GCed>())
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"member_null.TryGetAs<TestTag1>()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                TaggedUncompressedMember::try_get_as_test_tag1(member_null),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        813,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<GCed>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"member_null.TryGetAs<TestTag2>()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                TaggedUncompressedMember::try_get_as_test_tag2(member_null),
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
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_TRY_GET_AS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_member_test_tagged_uncompressed_member_try_get_as_test_test_info() {
    *MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_TRY_GET_AS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemberTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TaggedUncompressedMemberTryGetAs".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 795)).0, get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 795), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".as_ptr(), 795), UniquePtrMemberTestTaggedUncompressedMemberTryGetAsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemberTestTaggedUncompressedMemberTryGetAsTest>, UniquePtrMemberTestTaggedUncompressedMemberTryGetAsTest>(TestFactoryImpl::<MemberTestTaggedUncompressedMemberTryGetAsTest>::new_member_test_tagged_uncompressed_member_try_get_as_test())).0) as *mut TestFactoryBase)
    };
}

impl MemberTestTaggedUncompressedMemberTryGetAsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MemberTest::construct(this as *mut MemberTest);
        *(this as *mut *const rt::Table) = rt::table!(MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_TRY_GET_AS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MemberTest::destroy(this as *mut MemberTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestTaggedUncompressedMemberTryGetAsTestVtable {
    pub destroy: unsafe fn(*mut MemberTestTaggedUncompressedMemberTryGetAsTest),
    pub delete: unsafe fn(*mut MemberTestTaggedUncompressedMemberTryGetAsTest),
    pub set_up: unsafe fn(*mut MemberTestTaggedUncompressedMemberTryGetAsTest),
    pub tear_down: unsafe fn(*mut MemberTestTaggedUncompressedMemberTryGetAsTest),
    pub test_body: unsafe fn(*mut MemberTestTaggedUncompressedMemberTryGetAsTest),
    pub setup: unsafe fn(*mut MemberTestTaggedUncompressedMemberTryGetAsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_TRY_GET_AS_TEST_VTABLE: rt::Const<(
    rt::VTable<MemberTestTaggedUncompressedMemberTryGetAsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemberTestTaggedUncompressedMemberTryGetAsTestVtable {
        destroy: MemberTestTaggedUncompressedMemberTryGetAsTest::destroy,
        delete: |p0| unsafe {
            MemberTestTaggedUncompressedMemberTryGetAsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemberTestTaggedUncompressedMemberTryGetAsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
