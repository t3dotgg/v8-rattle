// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/member-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{
    New, make_garbage_collected, make_garbage_collected_4, make_garbage_collected_allocation_handle,
};
use crate::include::cppgc::garbage_collected::{GarbageCollected, GarbageCollectedMixin};
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::api_constants::{CAGED_HEAP_MAX_RESERVATION_SIZE, POINTER_COMPRESSION_SHIFT};
use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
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
use crate::include::cppgc::trace_trait::{DynTrace, Trace};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::find_ptr_wrap_iter_5;
use crate::lib::iterator::eq_wrap_iter;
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
use crate::test_::unittests::copies::include::cppgc::member::{MemberBaseAtomicInitializerTag, eq_derived_mixin};
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_119_VALUE, SOURCE_LOCATION_IMPL_142_VALUE, SOURCE_LOCATION_IMPL_155_VALUE,
    SOURCE_LOCATION_IMPL_180_VALUE, SOURCE_LOCATION_IMPL_198_VALUE, SOURCE_LOCATION_IMPL_205_VALUE,
    SOURCE_LOCATION_IMPL_214_VALUE, SOURCE_LOCATION_IMPL_21_VALUE, SOURCE_LOCATION_IMPL_237_VALUE,
    SOURCE_LOCATION_IMPL_241_VALUE, SOURCE_LOCATION_IMPL_306_VALUE, SOURCE_LOCATION_IMPL_353_VALUE,
    SOURCE_LOCATION_IMPL_362_VALUE, SOURCE_LOCATION_IMPL_380_VALUE, SOURCE_LOCATION_IMPL_383_VALUE,
    SOURCE_LOCATION_IMPL_40_VALUE, SOURCE_LOCATION_IMPL_421_VALUE, SOURCE_LOCATION_IMPL_433_VALUE,
    SOURCE_LOCATION_IMPL_436_VALUE, SOURCE_LOCATION_IMPL_501_VALUE, SOURCE_LOCATION_IMPL_512_VALUE,
    SOURCE_LOCATION_IMPL_515_VALUE, SOURCE_LOCATION_IMPL_523_VALUE, SOURCE_LOCATION_IMPL_548_VALUE,
    SOURCE_LOCATION_IMPL_571_VALUE, SOURCE_LOCATION_IMPL_595_VALUE, SOURCE_LOCATION_IMPL_64_VALUE,
    SOURCE_LOCATION_IMPL_80_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_void_void;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_member_heap_test, get_type_id_member_test,
};
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_wrap_iter, expect_eq,
    expect_eq_2, expect_eq_5, expect_eq_6, expect_false, expect_false_2, expect_false_5, expect_ne, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: Ptr<rt::Table>,
    pub d: f64,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_VTABLE)), d: 0.0 } }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
    #[inline(always)]
    pub unsafe fn dyn_trace(&self, p1: Ptr<Visitor>) {
        ((*self.p().cast::<Ptr<GCedVtable>>()).trace)(self.p().raw(), p1.raw())
    }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedVtable {
    pub trace: unsafe fn(*const GCed, *mut Visitor),
}

pub static G_CED_VTABLE: rt::Const<(rt::VTable<GCedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

rt::derives!(GCed as GarbageCollected<GCed>);

rt::forward!(GCed as DynTrace: dyn_trace(&self, p1: Ptr<Visitor>) = Self::dyn_trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedMixin {
    pub base: GarbageCollectedMixin,
}

rt::derives!(DerivedMixin, base: GarbageCollectedMixin);

impl DerivedMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.vptr = Ptr::new(rt::table!(DERIVED_MIXIN_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedMixinVtable {
    pub trace: unsafe fn(*const DerivedMixin, *mut Visitor),
}

pub static DERIVED_MIXIN_VTABLE: rt::Const<(rt::VTable<DerivedMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DerivedMixinVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedGCed {
    pub base_g_ced: GCed,
    pub base_derived_mixin: DerivedMixin,
}

rt::derives!(DerivedGCed, base_g_ced: GCed);

impl DerivedGCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base_g_ced: GCed::new(), base_derived_mixin: DerivedMixin::new() };
        this.vptr = Ptr::new(rt::table!(DERIVED_G_CED_VTABLE));
        this.base_derived_mixin.vptr = Ptr::new(rt::table!(DERIVED_G_CED_VTABLE, 1));
        this
    }
}

rt::forward!(DerivedGCed as New: new() -> Self = Self::new);

impl DerivedGCed {
    #[inline]
    pub unsafe fn trace(&self, v: Ptr<Visitor>) {}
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
            type_info: ptr::null(),
            slots: DerivedGCedVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(DerivedGCed, base_derived_mixin) as isize),
            type_info: ptr::null(),
            slots: DerivedMixinVtable {
                trace: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(DerivedGCed, base_derived_mixin))
                        .cast::<DerivedGCed>()
                        .trace(Ptr::new(p1))
                },
            },
        },
    ));

rt::forward!(DerivedGCed as Trace: trace(&self, v: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomWriteBarrierPolicy {
    pub _empty: u8,
}

impl CustomWriteBarrierPolicy {
    #[inline]
    pub unsafe fn initializing_barrier(slot: Ptr<rt::c_void>, value: Ptr<rt::c_void>) {
        *INITIALIZING_WRITE_BARRIERS_TRIGGERED.p().m() = (*INITIALIZING_WRITE_BARRIERS_TRIGGERED.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn assigning_barrier(slot: Ptr<rt::c_void>, value: Ptr<rt::c_void>) {
        *ASSIGNING_WRITE_BARRIERS_TRIGGERED.p().m() = (*ASSIGNING_WRITE_BARRIERS_TRIGGERED.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn assigning_barrier_compressed_pointer(slot: Ptr<rt::c_void>, p2: CompressedPointer) {
        *ASSIGNING_WRITE_BARRIERS_TRIGGERED.p().m() = (*ASSIGNING_WRITE_BARRIERS_TRIGGERED.p()).wrapping_add(1);
    }
}

rt::forward!(CustomWriteBarrierPolicy as AssigningBarrierWithValue: assigning_barrier(slot: Ptr<rt::c_void>, value: Ptr<rt::c_void>) = Self::assigning_barrier);
rt::forward!(CustomWriteBarrierPolicy as AssigningBarrier<CompressedPointer>: assigning_barrier(slot: Ptr<rt::c_void>, p2: CompressedPointer) = Self::assigning_barrier_compressed_pointer);

pub static INITIALIZING_WRITE_BARRIERS_TRIGGERED: rt::Global<usize> = rt::Global::new(0);

pub static ASSIGNING_WRITE_BARRIERS_TRIGGERED: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomCheckingPolicy {
    pub _empty: u8,
}

impl CustomCheckingPolicy {
    #[inline]
    pub unsafe fn check_pointer(&self, ptr: Ptr<GCed>) {
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_wrap_iter::<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>(c"Cached.cend()".p(), c"std::find(Cached.cbegin(), Cached.cend(), ptr)".p(), Ptr::to(&mut CUSTOM_CHECKING_POLICY_CACHED.p().cend()), Ptr::to(&mut find_ptr_wrap_iter_5(CUSTOM_CHECKING_POLICY_CACHED.p().cbegin(), CUSTOM_CHECKING_POLICY_CACHED.p().cend(), ptr.p()))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                        128,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        *CHECKS_TRIGGERED.p().m() = (*CHECKS_TRIGGERED.p()).wrapping_add(1);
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

rt::derives!(MemberTest, base: TestSupportingAllocationOnly);

impl MemberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestSupportingAllocationOnly::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestSupportingAllocationOnly::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberTestVtable {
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

pub unsafe fn empty_test<T: Copy, U: Copy>() {
    {
        let empty = <BasicMember<GCed, T, U>>::new();
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            147
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"empty.Release()".p(), Ptr::null(), empty.release()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    148,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        let empty = <BasicMember<GCed, T, U>>::from_ptrrtcvoid(Ptr::null());
        expect_eq_6!(
            Ptr::null(),
            empty.get(),
            GCed,
            c"empty.Get()",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            152
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"empty.Release()".p(), Ptr::null(), empty.release()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    153,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Move-constructs empty from another Member that is created from nullptr.
    let empty = <BasicMember<GCed, T, U>>::from_ptrrtcvoid(Ptr::null());
    expect_eq_6!(
        Ptr::null(),
        empty.get(),
        GCed,
        c"empty.Get()",
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        158
    );
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"empty.Release()".p(), Ptr::null(), empty.release()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                159,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestEmptyTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestEmptyTest, base: MemberTest);

impl MemberTestEmptyTest {
    pub unsafe fn test_body(&self) {
        empty_test::<StrongMemberTag, DijkstraWriteBarrierPolicy>();
        empty_test::<WeakMemberTag, DijkstraWriteBarrierPolicy>();
        empty_test::<UntracedMemberTag, NoWriteBarrierPolicy>();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    163,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                163,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                163,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestEmptyTest>(
                    TestFactoryImpl::<MemberTestEmptyTest>::new_member_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemberTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemberTestEmptyTestVtable {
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

pub unsafe fn atomic_ctor_test<T: Copy, U: Copy>(heap: Ptr<Heap>) {
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct_g_ced(gced, rt::zeroed!(MemberBaseAtomicInitializerTag)));
        expect_eq_5!(gced.p(), Ptr::to(&mut member.get()), c"gced", c"member.Get()", 175);
    }
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct_g_ced_mut(gced, rt::zeroed!(MemberBaseAtomicInitializerTag)));
        expect_eq_5!(gced.p(), Ptr::to(&mut member.get()), c"gced", c"member.Get()", 181);
    }
    {
        rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct_ptrrtcvoid(Ptr::null(), rt::zeroed!(MemberBaseAtomicInitializerTag)));
        expect_false_5!(member.get(), c"../../test/unittests/heap/cppgc/member-unittest.cc", c"member.Get()", 186);
    }
    let s = rt::room!(SentinelPointer);
    rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct_with_value(s, rt::zeroed!(MemberBaseAtomicInitializerTag)));
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<SentinelPointer, Ptr<GCed>, ()>(c"s".p(), c"member.Get()".p(), s.p(), Ptr::to(&mut member.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                192,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestAtomicCtorTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestAtomicCtorTest, base: MemberTest);

impl MemberTestAtomicCtorTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        atomic_ctor_test::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        atomic_ctor_test::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        atomic_ctor_test::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_ATOMIC_CTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_atomic_ctor_test_test_info() {
    *MEMBER_TEST_ATOMIC_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AtomicCtor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    196,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                196,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                196,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestAtomicCtorTest>(TestFactoryImpl::<
                    MemberTestAtomicCtorTest,
                >::new_member_test_atomic_ctor_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemberTestAtomicCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_ATOMIC_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemberTestAtomicCtorTestVtable {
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

pub unsafe fn clear_test<T: Copy, U: Copy>(heap: Ptr<Heap>) {
    rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut member.get()),
        GCed,
        c"member.Get()",
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        207
    );
    member.clear();
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"member.Get()".p(), Ptr::null(), member.get()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                209,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestClearTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestClearTest, base: MemberTest);

impl MemberTestClearTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        clear_test::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        clear_test::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        clear_test::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_clear_test_test_info() {
    *MEMBER_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    212,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                212,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                212,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestClearTest>(
                    TestFactoryImpl::<MemberTestClearTest>::new_member_test_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemberTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemberTestClearTestVtable {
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

pub unsafe fn release_test<T: Copy, U: Copy>(heap: Ptr<Heap>) {
    let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    rt::local!(BasicMember<GCed, T, U>, member = <BasicMember<GCed, T, U>>::construct(gced));
    expect_ne!(
        Ptr::to(&mut Ptr::null()),
        Ptr::to(&mut member.get()),
        GCed,
        c"member.Get()",
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        223
    );
    let raw = member.release();
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"gced".p(), c"raw".p(), gced.p(), raw.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    225,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"member.Get()".p(), Ptr::null(), member.get()));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                226,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestReleaseTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestReleaseTest, base: MemberTest);

impl MemberTestReleaseTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        release_test::<StrongMemberTag, DijkstraWriteBarrierPolicy>(heap);
        release_test::<WeakMemberTag, DijkstraWriteBarrierPolicy>(heap);
        release_test::<UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_RELEASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_release_test_test_info() {
    *MEMBER_TEST_RELEASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Release".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    229,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                229,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                229,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestReleaseTest>(TestFactoryImpl::<
                    MemberTestReleaseTest,
                >::new_member_test_release_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemberTestReleaseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_RELEASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemberTestReleaseTestVtable {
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

pub trait Swap<T, OtherWeaknessTag, OtherBarrierPolicy>: Sized {
    unsafe fn swap(&self, other: Ptr<BasicMember<T, OtherWeaknessTag, OtherBarrierPolicy>>);
}

pub unsafe fn swap_test<T: Copy, U: Copy, V: Copy, W: Copy>(heap: Ptr<Heap>)
where
    BasicMember<GCed, T, U>: Swap<GCed, V, W>,
{
    let gced1 = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    let gced2 = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
    rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct(gced2));
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"gced1".p(), c"member1.Get()".p(), gced1.p(), Ptr::to(&mut member1.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    243,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"gced2".p(), c"member2.Get()".p(), gced2.p(), Ptr::to(&mut member2.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    244,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    <BasicMember<GCed, T, U> as Swap<GCed, V, W>>::swap(&member1, member2);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"gced2".p(), c"member1.Get()".p(), gced2.p(), Ptr::to(&mut member1.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    246,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq_5!(gced1.p(), Ptr::to(&mut member2.get()), c"gced1", c"member2.Get()", 247);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestSwapTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestSwapTest, base: MemberTest);

impl MemberTestSwapTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        swap_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, StrongMemberTag, _>(heap);
        swap_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, WeakMemberTag, _>(heap);
        swap_test::<StrongMemberTag, DijkstraWriteBarrierPolicy, UntracedMemberTag, _>(heap);
        swap_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, StrongMemberTag, _>(heap);
        swap_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, WeakMemberTag, _>(heap);
        swap_test::<WeakMemberTag, DijkstraWriteBarrierPolicy, UntracedMemberTag, _>(heap);
        swap_test::<UntracedMemberTag, NoWriteBarrierPolicy, StrongMemberTag, _>(heap);
        swap_test::<UntracedMemberTag, NoWriteBarrierPolicy, WeakMemberTag, _>(heap);
        swap_test::<UntracedMemberTag, NoWriteBarrierPolicy, UntracedMemberTag, NoWriteBarrierPolicy>(heap);
    }
}

pub static MEMBER_TEST_SWAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_swap_test_test_info() {
    *MEMBER_TEST_SWAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Swap".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    250,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                250,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                250,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestSwapTest>(
                    TestFactoryImpl::<MemberTestSwapTest>::new_member_test_swap_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemberTestSwapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_SWAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemberTestSwapTestVtable {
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

pub unsafe fn move_test_2<T: Copy, U: Copy>(heap: Ptr<Heap>)
where
    BasicMember<GCed, T, U>: Assign<CompressedPointer>,
{
    {
        let gced1 = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct_move(member1));
        // Move-from member must be in empty state.
        expect_false!(member1, 271);
        expect_eq_5!(gced1.p(), Ptr::to(&mut member2.get()), c"gced1", c"member2.Get()", 272);
    }
    let gced1 = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
    let member2 = <BasicMember<GCed, T, U>>::new();
    member2.assign_move(member1);
    // Move-from member must be in empty state.
    expect_false!(member1, 280);
    expect_eq_5!(gced1.p(), Ptr::to(&mut member2.get()), c"gced1", c"member2.Get()", 281);
}

pub unsafe fn move_test<T: Copy, U: Copy, V: Copy, W: Copy>(heap: Ptr<Heap>)
where
    BasicMember<GCed, V, W>: Assign<CompressedPointer>,
{
    {
        let gced1 = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct_from_g_ced_2::<U, T>(member1));
        // Move-from member must be in empty state.
        expect_false!(member1, 271);
        expect_eq_5!(gced1.p(), Ptr::to(&mut member2.get()), c"gced1", c"member2.Get()", 272);
    }
    let gced1 = make_garbage_collected::<GCed>(heap.get_allocation_handle());
    rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced1));
    let member2 = <BasicMember<GCed, V, W>>::new();
    member2.assign_basic_member::<T, U>(member1);
    // Move-from member must be in empty state.
    expect_false!(member1, 280);
    expect_eq_5!(gced1.p(), Ptr::to(&mut member2.get()), c"gced1", c"member2.Get()", 281);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestMoveTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestMoveTest, base: MemberTest);

impl MemberTestMoveTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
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

pub static MEMBER_TEST_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_move_test_test_info() {
    *MEMBER_TEST_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Move".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    285,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                285,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                285,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestMoveTest>(
                    TestFactoryImpl::<MemberTestMoveTest>::new_member_test_move_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemberTestMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemberTestMoveTestVtable {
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

pub unsafe fn heterogeneous_conversion_test_2<T: Copy, U: Copy>(heap: Ptr<Heap>)
where
    BasicMember<GCed, T, U>: Assign<CompressedPointer> + AssignTreeNode<GCed>,
{
    {
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct_copy(member1));
        expect_eq_5!(Ptr::to(&mut member1.get()), Ptr::to(&mut member2.get()), c"member1.Get()", c"member2.Get()", 305);
    }
    {
        rt::local!(BasicMember<DerivedGCed, T, U>, member1 = <BasicMember<DerivedGCed, T, U>>::construct(make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle())));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct_from_derived_g_ced_copy::<U, T>(member1));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"member1.Get()".p(), c"member2.Get()".p(), Ptr::to(&mut member1.get()), Ptr::to(&mut member2.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    311,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        let member2 = <BasicMember<GCed, T, U>>::new();
        member2.assign(member1);
        expect_eq_5!(Ptr::to(&mut member1.get()), Ptr::to(&mut member2.get()), c"member1.Get()", c"member2.Get()", 318);
    }
    rt::local!(BasicMember<DerivedGCed, T, U>, member1 = <BasicMember<DerivedGCed, T, U>>::construct(make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle())));
    let member2 = <BasicMember<GCed, T, U>>::new();
    member2.assign_basic_member_copy_derived_g_ced::<T, U>(member1);
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"member1.Get()".p(), c"member2.Get()".p(), Ptr::to(&mut member1.get()), Ptr::to(&mut member2.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                325,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn heterogeneous_conversion_test<T: Copy, U: Copy, V: Copy, W: Copy>(heap: Ptr<Heap>)
where
    BasicMember<GCed, V, W>: Assign<CompressedPointer> + AssignTreeNode<GCed>,
{
    {
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct_from_g_ced_copy::<U, T>(member1));
        expect_eq_5!(Ptr::to(&mut member1.get()), Ptr::to(&mut member2.get()), c"member1.Get()", c"member2.Get()", 305);
    }
    {
        rt::local!(BasicMember<DerivedGCed, T, U>, member1 = <BasicMember<DerivedGCed, T, U>>::construct(make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle())));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct_from_derived_g_ced_copy::<U, T>(member1));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"member1.Get()".p(), c"member2.Get()".p(), Ptr::to(&mut member1.get()), Ptr::to(&mut member2.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    311,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
        let member2 = <BasicMember<GCed, V, W>>::new();
        member2.assign_basic_member_copy::<T, U>(member1);
        expect_eq_5!(Ptr::to(&mut member1.get()), Ptr::to(&mut member2.get()), c"member1.Get()", c"member2.Get()", 318);
    }
    rt::local!(BasicMember<DerivedGCed, T, U>, member1 = <BasicMember<DerivedGCed, T, U>>::construct(make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle())));
    let member2 = <BasicMember<GCed, V, W>>::new();
    member2.assign_basic_member_copy_derived_g_ced::<T, U>(member1);
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"member1.Get()".p(), c"member2.Get()".p(), Ptr::to(&mut member1.get()), Ptr::to(&mut member2.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                325,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestHeterogeneousInterfaceTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestHeterogeneousInterfaceTest, base: MemberTest);

impl MemberTestHeterogeneousInterfaceTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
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

pub static MEMBER_TEST_HETEROGENEOUS_INTERFACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_heterogeneous_interface_test_test_info() {
    *MEMBER_TEST_HETEROGENEOUS_INTERFACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeterogeneousInterface".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 329)).0), get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 329), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberTestHeterogeneousInterfaceTest>(TestFactoryImpl::<MemberTestHeterogeneousInterfaceTest>::new_member_test_heterogeneous_interface_test())).0).release().cast())
    };
}

impl MemberTestHeterogeneousInterfaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_HETEROGENEOUS_INTERFACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberTestHeterogeneousInterfaceTestVtable {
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

pub unsafe fn persistent_conversion_test_member_persistent(heap: Ptr<Heap>) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_180_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<StrongPersistentPolicy>(persistent));
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            349
        );
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_501_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent::<StrongPersistentPolicy>(persistent));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    355,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_436_VALUE.p() })
            )
        );
        let member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        member.assign_basic_persistent_g_ced(persistent);
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            362
        );
    }
    rt::object!(
        persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
            make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_523_VALUE.p() })
        )
    );
    let member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
    member.assign_basic_persistent(persistent);
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                369,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn persistent_conversion_test_member_weak_persistent(heap: Ptr<Heap>) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_380_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<WeakPersistentPolicy>(persistent));
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            349
        );
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_237_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent::<WeakPersistentPolicy>(persistent));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    355,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_198_VALUE.p() })
            )
        );
        let member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        member.assign_basic_persistent_g_ced(persistent);
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            362
        );
    }
    rt::object!(
        persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
            make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_571_VALUE.p() })
        )
    );
    let member = <BasicMember<GCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
    member.assign_basic_persistent(persistent);
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                369,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn persistent_conversion_test_untraced_member_persistent(heap: Ptr<Heap>) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_353_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<StrongPersistentPolicy>(persistent));
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            349
        );
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_421_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_from_basic_persistent::<StrongPersistentPolicy>(persistent));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    355,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_241_VALUE.p() })
            )
        );
        let member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new();
        member.assign_basic_persistent_g_ced(persistent);
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            362
        );
    }
    rt::object!(
        persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
            make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_214_VALUE.p() })
        )
    );
    let member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new();
    member.assign_basic_persistent(persistent);
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                369,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn persistent_conversion_test_untraced_member_weak_persistent(heap: Ptr<Heap>) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_595_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<WeakPersistentPolicy>(persistent));
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            349
        );
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_80_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>, member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::construct_from_basic_persistent::<WeakPersistentPolicy>(persistent));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    355,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_512_VALUE.p() })
            )
        );
        let member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new();
        member.assign_basic_persistent_g_ced(persistent);
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            362
        );
    }
    rt::object!(
        persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
            make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_142_VALUE.p() })
        )
    );
    let member = <BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>::new();
    member.assign_basic_persistent(persistent);
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                369,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn persistent_conversion_test_weak_member_persistent(heap: Ptr<Heap>) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_433_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<StrongPersistentPolicy>(persistent));
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            349
        );
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_40_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent::<StrongPersistentPolicy>(persistent));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    355,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_548_VALUE.p() })
            )
        );
        let member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new();
        member.assign_basic_persistent_g_ced(persistent);
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            362
        );
    }
    rt::object!(
        persistent = BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::construct_derived_g_ced(
            make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_64_VALUE.p() })
        )
    );
    let member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new();
    member.assign_basic_persistent(persistent);
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                369,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn persistent_conversion_test_weak_member_weak_persistent(heap: Ptr<Heap>) {
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_306_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent_g_ced::<WeakPersistentPolicy>(persistent));
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            349
        );
    }
    {
        rt::object!(
            persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
                make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_155_VALUE.p() })
            )
        );
        rt::local!(BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_basic_persistent::<WeakPersistentPolicy>(persistent));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    355,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    {
        rt::object!(
            persistent = BasicPersistent::<GCed, WeakPersistentPolicy>::construct_g_ced_ptr(
                make_garbage_collected::<GCed>(heap.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_515_VALUE.p() })
            )
        );
        let member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new();
        member.assign_basic_persistent_g_ced(persistent);
        expect_eq_5!(
            Ptr::to(&mut persistent.get()),
            Ptr::to(&mut member.get()),
            c"persistent.Get()",
            c"member.Get()",
            362
        );
    }
    rt::object!(
        persistent = BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::construct_derived_g_ced(
            make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_21_VALUE.p() })
        )
    );
    let member = <BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>::new();
    member.assign_basic_persistent(persistent);
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptr::<DerivedGCed, GCed>(c"persistent.Get()".p(), c"member.Get()".p(), Ptr::to(&mut persistent.get()), Ptr::to(&mut member.get())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                369,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestPersistentConversionTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestPersistentConversionTest, base: MemberTest);

impl MemberTestPersistentConversionTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        persistent_conversion_test_member_persistent(heap);
        persistent_conversion_test_member_weak_persistent(heap);
        persistent_conversion_test_weak_member_persistent(heap);
        persistent_conversion_test_weak_member_weak_persistent(heap);
        persistent_conversion_test_untraced_member_persistent(heap);
        persistent_conversion_test_untraced_member_weak_persistent(heap);
    }
}

pub static MEMBER_TEST_PERSISTENT_CONVERSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_persistent_conversion_test_test_info() {
    *MEMBER_TEST_PERSISTENT_CONVERSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PersistentConversion".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    373,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                373,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                373,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestPersistentConversionTest>(
                    TestFactoryImpl::<MemberTestPersistentConversionTest>::new_member_test_persistent_conversion_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemberTestPersistentConversionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_PERSISTENT_CONVERSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberTestPersistentConversionTestVtable {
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

pub unsafe fn equality_test_2<T: Copy, U: Copy>(heap: Ptr<Heap>)
where
    BasicMember<GCed, T, U>: Assign<CompressedPointer>,
{
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced));
        rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct(gced));
        expect_true!(
            eq(member1, member2),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 == member2",
            390
        );
        expect_true!(
            eq_member(member1, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 == gced",
            391
        );
        expect_true!(
            eq_member(member2, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member2 == gced",
            392
        );
        expect_false!(
            ne(member1, member2),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 != member2",
            393
        );
        expect_false!(
            ne_ptr(member1, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 != gced",
            394
        );
        expect_false!(
            ne_ptr(member2, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member2 != gced",
            395
        );
        member2.assign(member1);
        expect_true!(
            eq(member1, member2),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 == member2",
            398
        );
        expect_true!(
            eq_member(member1, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 == gced",
            399
        );
        expect_true!(
            eq_member(member2, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member2 == gced",
            400
        );
        expect_false!(
            ne(member1, member2),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 != member2",
            401
        );
        expect_false!(
            ne_ptr(member1, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 != gced",
            402
        );
        expect_false_2!(
            ne_ptr(member2, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member2 != gced",
            403
        );
    }
    rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
    rt::local!(BasicMember<GCed, T, U>, member2 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
    expect_true!(
        ne(member1, member2),
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        c"member1 != member2",
        410
    );
    expect_true!(
        ne_ptr(member1, member2.get()),
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        c"member1 != member2.Get()",
        411
    );
    expect_false!(
        eq(member1, member2),
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        c"member1 == member2",
        412
    );
    expect_false_2!(
        eq_member(member1, member2.get()),
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        c"member1 == member2.Get()",
        413
    );
}

pub unsafe fn equality_test<T: Copy, U: Copy, V: Copy, W: Copy>(heap: Ptr<Heap>)
where
    BasicMember<GCed, V, W>: Assign<CompressedPointer>,
{
    {
        let gced = make_garbage_collected::<GCed>(heap.get_allocation_handle());
        rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(gced));
        rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct(gced));
        expect_true!(
            eq(member1, member2),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 == member2",
            390
        );
        expect_true!(
            eq_member(member1, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 == gced",
            391
        );
        expect_true!(
            eq_member(member2, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member2 == gced",
            392
        );
        expect_false!(
            ne(member1, member2),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 != member2",
            393
        );
        expect_false!(
            ne_ptr(member1, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 != gced",
            394
        );
        expect_false!(
            ne_ptr(member2, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member2 != gced",
            395
        );
        member2.assign_basic_member_copy::<T, U>(member1);
        expect_true!(
            eq(member1, member2),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 == member2",
            398
        );
        expect_true!(
            eq_member(member1, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 == gced",
            399
        );
        expect_true!(
            eq_member(member2, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member2 == gced",
            400
        );
        expect_false!(
            ne(member1, member2),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 != member2",
            401
        );
        expect_false!(
            ne_ptr(member1, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member1 != gced",
            402
        );
        expect_false_2!(
            ne_ptr(member2, gced),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member2 != gced",
            403
        );
    }
    rt::local!(BasicMember<GCed, T, U>, member1 = <BasicMember<GCed, T, U>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
    rt::local!(BasicMember<GCed, V, W>, member2 = <BasicMember<GCed, V, W>>::construct(make_garbage_collected::<GCed>(heap.get_allocation_handle())));
    expect_true!(
        ne(member1, member2),
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        c"member1 != member2",
        410
    );
    expect_true!(
        ne_ptr(member1, member2.get()),
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        c"member1 != member2.Get()",
        411
    );
    expect_false!(
        eq(member1, member2),
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        c"member1 == member2",
        412
    );
    expect_false_2!(
        eq_member(member1, member2.get()),
        c"../../test/unittests/heap/cppgc/member-unittest.cc",
        c"member1 == member2.Get()",
        413
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberTestEqualityTestTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestEqualityTestTest, base: MemberTest);

impl MemberTestEqualityTestTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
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

pub static MEMBER_TEST_EQUALITY_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_equality_test_test_test_info() {
    *MEMBER_TEST_EQUALITY_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EqualityTest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    417,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                417,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                417,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestEqualityTestTest>(
                    TestFactoryImpl::<MemberTestEqualityTestTest>::new_member_test_equality_test_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MemberTestEqualityTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_EQUALITY_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemberTestEqualityTestTestVtable {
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
pub struct MemberTestHeterogeneousEqualityTestTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestHeterogeneousEqualityTestTest, base: MemberTest);

impl MemberTestHeterogeneousEqualityTestTest {
    pub unsafe fn test_body(&self) {
        let heap = self.get_heap();
        {
            let gced = make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle());
            let derived: Ptr<DerivedMixin> =
                if gced.is_null() { Ptr::null() } else { gced.cast::<u8>().add(size_of::<GCed>()).cast() };
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void_void(c"reinterpret_cast<void*>(gced)".p(), c"reinterpret_cast<void*>(derived)".p(), Ptr::to(&mut gced.cast()), Ptr::to(&mut derived.cast())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            435,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        let gced = make_garbage_collected::<DerivedGCed>(heap.get_allocation_handle());
        rt::local!(BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>, member = <BasicMember<DerivedGCed, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(gced));
        {
            // Construct from raw.
            rt::local!(BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(if gced.is_null() { Ptr::null() } else { gced.cast::<u8>().add(size_of::<GCed>()).cast() }));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(member::eq(member, mixin)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member == mixin".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            450,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_member(member, gced)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member == gced".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            450,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_derived_mixin(mixin, gced)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"mixin == gced".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            450,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne(member, mixin)),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member != mixin".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            450,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne_ptr(member, gced)),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member != gced".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            450,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(member::ne(mixin, gced)),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"mixin != gced".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        450,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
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
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member == mixin".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            455,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_member(member, gced)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member == gced".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            455,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_derived_mixin(mixin, gced)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"mixin == gced".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            455,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne(member, mixin)),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member != mixin".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            455,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne_ptr(member, gced)),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member != gced".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            455,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(member::ne(mixin, gced)),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"mixin != gced".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        455,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            // Move construct from member.
            rt::local!(BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>, mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct_from_derived_g_ced(member));
            member.assign_ptr(gced);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(member::eq(member, mixin)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member == mixin".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            461,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_member(member, gced)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member == gced".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            461,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_derived_mixin(mixin, gced)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"mixin == gced".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            461,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne(member, mixin)),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member != mixin".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            461,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne_ptr(member, gced)),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member != gced".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            461,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(member::ne(mixin, gced)),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"mixin != gced".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        461,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            // Copy assign from member.
            let mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
            mixin.assign_basic_member_copy(member);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(member::eq(member, mixin.p())),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member == mixin".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            467,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_member(member, gced)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member == gced".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            467,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(eq_derived_mixin(mixin.p(), gced)),
                        expected_result: true
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"mixin == gced".p(),
                            c"false".p(),
                            c"true".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            467,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne(member, mixin.p())),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member != mixin".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            467,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ne_ptr(member, gced)),
                        expected_result: false
                    }
                );
                if !gtest_are_.to_bool() {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                    rt::object!(
                        string,
                        t_2 = get_bool_assertion_failure_message(
                            gtest_are_.assertion_result.p(),
                            c"member != gced".p(),
                            c"true".p(),
                            c"false".p()
                        )
                    );
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::NonFatalFailure,
                            a,
                            467,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
            }
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(member::ne(mixin.p(), gced)),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"mixin != gced".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        467,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // Move assign from member.
        let mixin = <BasicMember<DerivedMixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new();
        mixin.assign_basic_member(member);
        member.assign_ptr(gced);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(member::eq(member, mixin.p())),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"member == mixin".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        474,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_member(member, gced)),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"member == gced".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        474,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(eq_derived_mixin(mixin.p(), gced)),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"mixin == gced".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        474,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne(member, mixin.p())),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"member != mixin".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        474,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ne_ptr(member, gced)),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"member != gced".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        474,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(member::ne(mixin.p(), gced)),
                expected_result: false
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"mixin != gced".p(),
                    c"true".p(),
                    c"false".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    474,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static MEMBER_TEST_HETEROGENEOUS_EQUALITY_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_heterogeneous_equality_test_test_test_info() {
    *MEMBER_TEST_HETEROGENEOUS_EQUALITY_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0), c"HeterogeneousEqualityTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 430)).0), get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 430), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 430), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberTestHeterogeneousEqualityTestTest>(TestFactoryImpl::<MemberTestHeterogeneousEqualityTestTest>::new_member_test_heterogeneous_equality_test_test())).0).release().cast())
    };
}

impl MemberTestHeterogeneousEqualityTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMBER_TEST_HETEROGENEOUS_EQUALITY_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberTestHeterogeneousEqualityTestTestVtable {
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
pub struct MemberTestWriteBarrierTriggeredTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestWriteBarrierTriggeredTest, base: MemberTest);

impl MemberTestWriteBarrierTriggeredTest {
    pub unsafe fn test_body(&self) {
        *INITIALIZING_WRITE_BARRIERS_TRIGGERED.p().m() = 0;
        *ASSIGNING_WRITE_BARRIERS_TRIGGERED.p().m() = 0;
        let gced = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::local!(member1 = MemberWithCustomBarrier::construct_from_g_ced(gced));
        expect_eq!(
            Ptr::to(&mut 1),
            INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            485
        );
        expect_eq!(
            Ptr::to(&mut 0),
            ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"0u",
            c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            486
        );
        member1.assign_ptr(gced);
        expect_eq!(
            Ptr::to(&mut 1),
            INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            488
        );
        expect_eq!(
            Ptr::to(&mut 1),
            ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            489
        );
        member1.assign_ptrrtcvoid(Ptr::null());
        expect_eq!(
            Ptr::to(&mut 1),
            INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            491
        );
        expect_eq!(
            Ptr::to(&mut 1),
            ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            492
        );
        let member2 = MemberWithCustomBarrier::from_ptrrtcvoid(Ptr::null());
        // No initializing barriers for std::nullptr_t.
        expect_eq!(
            Ptr::to(&mut 1),
            INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            495
        );
        expect_eq!(
            Ptr::to(&mut 1),
            ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            496
        );
        member2.assign_sentinel_pointer(SENTINEL_POINTER);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<SentinelPointer, Ptr<GCed>, ()>(c"kSentinelPointer".p(), c"member2.Get()".p(), SENTINEL_POINTER_STATIC.p(), Ptr::to(&mut member2.get())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                        498,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            SENTINEL_POINTER_STATIC.p(),
            member2.p(),
            SentinelPointer,
            MemberWithCustomBarrier,
            c"kSentinelPointer",
            c"member2",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            499
        );
        // No initializing barriers for pointer sentinel.
        expect_eq!(
            Ptr::to(&mut 1),
            INITIALIZING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::InitializingWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            501
        );
        expect_eq!(
            Ptr::to(&mut 1),
            ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"1u",
            c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            502
        );
        member2.swap(member1);
        expect_eq_2!(
            Ptr::to(&mut 3),
            ASSIGNING_WRITE_BARRIERS_TRIGGERED.p(),
            u32,
            usize,
            c"3u",
            c"CustomWriteBarrierPolicy::AssigningWriteBarriersTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            504
        );
    }
}

pub static MEMBER_TEST_WRITE_BARRIER_TRIGGERED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_write_barrier_triggered_test_test_info() {
    *MEMBER_TEST_WRITE_BARRIER_TRIGGERED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierTriggered".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 480)).0), get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 480), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 480), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberTestWriteBarrierTriggeredTest>(TestFactoryImpl::<MemberTestWriteBarrierTriggeredTest>::new_member_test_write_barrier_triggered_test())).0).release().cast())
    };
}

impl MemberTestWriteBarrierTriggeredTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_WRITE_BARRIER_TRIGGERED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberTestWriteBarrierTriggeredTestVtable {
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
pub struct MemberTestCheckingPolicyTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestCheckingPolicyTest, base: MemberTest);

impl MemberTestCheckingPolicyTest {
    pub unsafe fn test_body(&self) {
        *CHECKS_TRIGGERED.p().m() = 0;
        for _ in 0..TEST_BODY_ELEMENTS {
            rt::local!(t, BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>);
            CUSTOM_CHECKING_POLICY_CACHED.p().push_back_g_ced({
                t.construct(make_garbage_collected::<GCed>(self.get_allocation_handle()));
                t
            });
        }
        let member = MemberWithCustomChecking::new();
        let begin = CUSTOM_CHECKING_POLICY_CACHED.p().begin_mut();
        let end = CUSTOM_CHECKING_POLICY_CACHED.p().end_mut();
        while !eq_wrap_iter(begin, end) {
            let item = begin.deref().to_ptr();
            member.assign_ptr(item);
            begin.inc();
        }
        expect_eq_2!(
            Ptr::to(&mut CUSTOM_CHECKING_POLICY_CACHED.p().size()),
            CHECKS_TRIGGERED.p(),
            usize,
            usize,
            c"CustomCheckingPolicy::Cached.size()",
            c"CustomCheckingPolicy::ChecksTriggered",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            521
        );
    }
}

pub static MEMBER_TEST_CHECKING_POLICY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_checking_policy_test_test_info() {
    *MEMBER_TEST_CHECKING_POLICY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CheckingPolicy".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    507,
                ))
                .0,
            ),
            get_type_id_member_test(),
            SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                507,
            ),
            SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                507,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMemberTestCheckingPolicyTest>(
                    TestFactoryImpl::<MemberTestCheckingPolicyTest>::new_member_test_checking_policy_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const TEST_BODY_ELEMENTS: usize = 64;

impl MemberTestCheckingPolicyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_TEST_CHECKING_POLICY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: MemberTestCheckingPolicyTestVtable {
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
pub struct MemberHeapTest {
    pub base: TestWithHeap,
}

rt::derives!(MemberHeapTest, base: TestWithHeap);

impl MemberHeapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MEMBER_HEAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberHeapTestVtable {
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
pub struct GCedWithMembers {
    pub strong_nested: BasicMember<GCedWithMembers, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub weak_nested: BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithMembers {
    #[inline]
    pub unsafe fn construct(&self) { self.construct_with_strong(Ptr::null(), Ptr::null()); }

    #[inline]
    pub unsafe fn construct_with_strong(&self, strong: Ptr<Self>, weak: Ptr<Self>) {
        self.strong_nested.construct(strong);
        self.weak_nested.construct(weak);
        *LIVE_COUNT.p().m() = (*LIVE_COUNT.p()).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn destroy(&self) { *LIVE_COUNT.p().m() = (*LIVE_COUNT.p()).wrapping_sub(1); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_g_ced_with_members(self.strong_nested.p());
        visitor.trace_g_ced_with_members_2(self.weak_nested.p());
    }

    #[inline]
    pub unsafe fn was_nested_cleared(&self) -> bool { !self.weak_nested.to_bool() }
}

pub static LIVE_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestMemberRetainsObjectTest {
    pub base: MemberHeapTest,
}

rt::derives!(MemberHeapTestMemberRetainsObjectTest, base: MemberHeapTest);

impl MemberHeapTestMemberRetainsObjectTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            LIVE_COUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithMembers::live_count_",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            556
        );
        {
            let mut nested_object = make_garbage_collected::<GCedWithMembers>(self.get_allocation_handle());
            rt::object!(
                gced_with_members =
                    BasicPersistent::<GCedWithMembers, StrongPersistentPolicy>::construct_g_ced_with_members(
                        make_garbage_collected_allocation_handle::<GCedWithMembers, _, _, _, _>(
                            self.get_allocation_handle(),
                            nested_object.p(),
                            nested_object.p()
                        ),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_362_VALUE.p() })
                    )
            );
            expect_eq!(
                Ptr::to(&mut 2),
                LIVE_COUNT.p(),
                u32,
                usize,
                c"2u",
                c"GCedWithMembers::live_count_",
                c"../../test/unittests/heap/cppgc/member-unittest.cc",
                563
            );
            self.precise_gc();
            expect_eq!(
                Ptr::to(&mut 2),
                LIVE_COUNT.p(),
                u32,
                usize,
                c"2u",
                c"GCedWithMembers::live_count_",
                c"../../test/unittests/heap/cppgc/member-unittest.cc",
                565
            );
            expect_false_2!(
                gced_with_members.was_nested_cleared(),
                c"../../test/unittests/heap/cppgc/member-unittest.cc",
                c"gced_with_members->WasNestedCleared()",
                566
            );
        }
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 0),
            LIVE_COUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithMembers::live_count_",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            569
        );
        {
            let mut nested_object = make_garbage_collected::<GCedWithMembers>(self.get_allocation_handle());
            let gced_with_members = make_garbage_collected_allocation_handle::<GCedWithMembers, _, _, _, _>(
                self.get_allocation_handle(),
                nested_object.p(),
                nested_object.p(),
            );
            expect_eq!(
                Ptr::to(&mut 2),
                LIVE_COUNT.p(),
                u32,
                usize,
                c"2u",
                c"GCedWithMembers::live_count_",
                c"../../test/unittests/heap/cppgc/member-unittest.cc",
                575
            );
            self.conservative_gc();
            expect_eq!(
                Ptr::to(&mut 2),
                LIVE_COUNT.p(),
                u32,
                usize,
                c"2u",
                c"GCedWithMembers::live_count_",
                c"../../test/unittests/heap/cppgc/member-unittest.cc",
                577
            );
            expect_false_2!(
                gced_with_members.was_nested_cleared(),
                c"../../test/unittests/heap/cppgc/member-unittest.cc",
                c"gced_with_members->WasNestedCleared()",
                578
            );
        }
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 0),
            LIVE_COUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithMembers::live_count_",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            581
        );
    }
}

pub static MEMBER_HEAP_TEST_MEMBER_RETAINS_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_heap_test_member_retains_object_test_test_info() {
    *MEMBER_HEAP_TEST_MEMBER_RETAINS_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"MemberRetainsObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 555)).0), get_type_id_member_heap_test(), SuiteApiResolver::<MemberHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 555), SuiteApiResolver::<MemberHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 555), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberHeapTestMemberRetainsObjectTest>(TestFactoryImpl::<MemberHeapTestMemberRetainsObjectTest>::new_member_heap_test_member_retains_object_test())).0).release().cast())
    };
}

impl MemberHeapTestMemberRetainsObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMBER_HEAP_TEST_MEMBER_RETAINS_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberHeapTestMemberRetainsObjectTestVtable {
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
pub struct MemberHeapTestWeakMemberDoesNotRetainObjectTest {
    pub base: MemberHeapTest,
}

rt::derives!(MemberHeapTestWeakMemberDoesNotRetainObjectTest, base: MemberHeapTest);

impl MemberHeapTestWeakMemberDoesNotRetainObjectTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            LIVE_COUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithMembers::live_count_",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            585
        );
        let mut weak_nested = make_garbage_collected::<GCedWithMembers>(self.get_allocation_handle());
        rt::object!(
            gced_with_members =
                BasicPersistent::<GCedWithMembers, StrongPersistentPolicy>::construct_g_ced_with_members(
                    make_garbage_collected_allocation_handle::<GCedWithMembers, Ptr<rt::c_void>, _, _, _>(
                        self.get_allocation_handle(),
                        Ptr::to(&mut Ptr::null()),
                        weak_nested.p()
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_383_VALUE.p() })
                )
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            LIVE_COUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCedWithMembers::live_count_",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            592
        );
        expect_true_2!(
            gced_with_members.was_nested_cleared(),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"gced_with_members->WasNestedCleared()",
            593
        );
    }
}

pub static MEMBER_HEAP_TEST_WEAK_MEMBER_DOES_NOT_RETAIN_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_member_heap_test_weak_member_does_not_retain_object_test_test_info() {
    *MEMBER_HEAP_TEST_WEAK_MEMBER_DOES_NOT_RETAIN_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"WeakMemberDoesNotRetainObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 584)).0), get_type_id_member_heap_test(), SuiteApiResolver::<MemberHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 584), SuiteApiResolver::<MemberHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 584), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberHeapTestWeakMemberDoesNotRetainObjectTest>(TestFactoryImpl::<MemberHeapTestWeakMemberDoesNotRetainObjectTest>::new_member_heap_test_weak_member_does_not_retain_object_test())).0).release().cast())
    };
}

impl MemberHeapTestWeakMemberDoesNotRetainObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMBER_HEAP_TEST_WEAK_MEMBER_DOES_NOT_RETAIN_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberHeapTestWeakMemberDoesNotRetainObjectTestVtable {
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
pub struct GCedWithConstWeakMember {
    pub weak_member: BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>,
}

impl GCedWithConstWeakMember {
    #[inline]
    pub unsafe fn construct(&self, weak: Ptr<GCedWithMembers>) { self.weak_member.construct(weak); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace_g_ced_with_members_const(self.weak_member.p()); }

    #[inline]
    pub unsafe fn weak_member(&self) -> Ptr<GCedWithMembers> { self.weak_member.to_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberHeapTestConstWeakRefIsClearedOnGCTest {
    pub base: MemberHeapTest,
}

rt::derives!(MemberHeapTestConstWeakRefIsClearedOnGCTest, base: MemberHeapTest);

impl MemberHeapTestConstWeakRefIsClearedOnGCTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            weak_persistent = BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::construct_g_ced_with_members(
                make_garbage_collected::<GCedWithMembers>(self.get_allocation_handle()),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_205_VALUE.p() })
            )
        );
        rt::object!(persistent = BasicPersistent::<GCedWithConstWeakMember, StrongPersistentPolicy>::construct_g_ced_with_const_weak_member(make_garbage_collected_4::<GCedWithConstWeakMember, _, _>(self.get_allocation_handle(), weak_persistent), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_119_VALUE.p() })));
        self.precise_gc();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_g_ced_with_members(weak_persistent),
                    expected_result: false
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/heap/cppgc/member-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"weak_persistent".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        619,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        expect_false_5!(
            persistent.weak_member(),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"persistent->weak_member()",
            620
        );
    }
}

pub static MEMBER_HEAP_TEST_CONST_WEAK_REF_IS_CLEARED_ON_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_member_heap_test_const_weak_ref_is_cleared_on_gc_test_test_info() {
    *MEMBER_HEAP_TEST_CONST_WEAK_REF_IS_CLEARED_ON_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstWeakRefIsClearedOnGC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 612)).0), get_type_id_member_heap_test(), SuiteApiResolver::<MemberHeapTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 612), SuiteApiResolver::<MemberHeapTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 612), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberHeapTestConstWeakRefIsClearedOnGCTest>(TestFactoryImpl::<MemberHeapTestConstWeakRefIsClearedOnGCTest>::new_member_heap_test_const_weak_ref_is_cleared_on_gc_test())).0).release().cast())
    };
}

impl MemberHeapTestConstWeakRefIsClearedOnGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMBER_HEAP_TEST_CONST_WEAK_REF_IS_CLEARED_ON_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberHeapTestConstWeakRefIsClearedOnGCTestVtable {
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
pub struct MemberTestCompressedPointerFindCandidatesTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestCompressedPointerFindCandidatesTest, base: MemberTest);

impl MemberTestCompressedPointerFindCandidatesTest {
    pub unsafe fn test_body(&self) {
        let try_find = |candidate: Ptr<rt::c_void>, needle: Ptr<rt::c_void>| -> bool {
            let mut found = false;
            CompressedPointer::visit_possible_pointers(needle, {
                let found = found.p();
                move |address: Ptr<rt::c_void>| {
                    if candidate == address {
                        *found.m() = true;
                    }
                }
            });
            found
        };
        let compress_in_lower_halfword =
            |address: Ptr<rt::c_void>| Ptr::new(CompressedPointer::compress(address) as usize as *mut rt::c_void);
        let compress_in_upper_halfword = |address: Ptr<rt::c_void>| {
            Ptr::new((CompressedPointer::compress(address) as usize).wrapping_shl((size_of::<u32>() * 8) as u32)
                as *mut rt::c_void)
        };
        let decompress_partially = |address: Ptr<rt::c_void>| {
            Ptr::new(((CompressedPointer::compress(address) as usize) << POINTER_COMPRESSION_SHIFT) as *mut rt::c_void)
        };
        let base = CagedHeapBase::get_base();
        // There's at least one page that is not used in the beginning of the cage.
        let begin_needle = Ptr::new(base.wrapping_add(ASSUMED_CAGE_RED_ZONE) as *mut rt::c_void);
        expect_true!(
            try_find(begin_needle, begin_needle),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(begin_needle, begin_needle)",
            740
        );
        expect_true!(
            try_find(begin_needle, compress_in_lower_halfword(begin_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(begin_needle, compress_in_lower_halfword(begin_needle))",
            741
        );
        expect_true!(
            try_find(begin_needle, compress_in_upper_halfword(begin_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(begin_needle, compress_in_upper_halfword(begin_needle))",
            742
        );
        expect_true!(
            try_find(begin_needle, decompress_partially(begin_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(begin_needle, decompress_partially(begin_needle))",
            743
        );
        const { assert!(CAGED_HEAP_MAX_RESERVATION_SIZE % ALLOCATION_GRANULARITY == 0) };
        let end_needle =
            Ptr::new(base.wrapping_add(RESERVATION_SIZE).wrapping_sub(ALLOCATION_GRANULARITY) as *mut rt::c_void);
        expect_true!(
            try_find(end_needle, end_needle),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(end_needle, end_needle)",
            750
        );
        expect_true!(
            try_find(end_needle, compress_in_lower_halfword(end_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(end_needle, compress_in_lower_halfword(end_needle))",
            751
        );
        expect_true!(
            try_find(end_needle, compress_in_upper_halfword(end_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(end_needle, compress_in_upper_halfword(end_needle))",
            752
        );
        expect_true!(
            try_find(end_needle, decompress_partially(end_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(end_needle, decompress_partially(end_needle))",
            753
        );
        const { assert!(CAGED_HEAP_MAX_RESERVATION_SIZE / 2 % ALLOCATION_GRANULARITY == 0) };
        let mid_needle = Ptr::new(base.wrapping_add(MID_OFFSET) as *mut rt::c_void);
        expect_true!(
            try_find(mid_needle, mid_needle),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(mid_needle, mid_needle)",
            758
        );
        expect_true!(
            try_find(mid_needle, compress_in_lower_halfword(mid_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(mid_needle, compress_in_lower_halfword(mid_needle))",
            759
        );
        expect_true!(
            try_find(mid_needle, compress_in_upper_halfword(mid_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(mid_needle, compress_in_upper_halfword(mid_needle))",
            760
        );
        expect_true_2!(
            try_find(mid_needle, decompress_partially(mid_needle)),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"try_find(mid_needle, decompress_partially(mid_needle))",
            761
        );
    }
}

pub static MEMBER_TEST_COMPRESSED_POINTER_FIND_CANDIDATES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_member_test_compressed_pointer_find_candidates_test_test_info() {
    *MEMBER_TEST_COMPRESSED_POINTER_FIND_CANDIDATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompressedPointerFindCandidates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 709)).0), get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 709), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 709), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberTestCompressedPointerFindCandidatesTest>(TestFactoryImpl::<MemberTestCompressedPointerFindCandidatesTest>::new_member_test_compressed_pointer_find_candidates_test())).0).release().cast())
    };
}

/// There's at least one page that is not used in the beginning of the cage.
pub const ASSUMED_CAGE_RED_ZONE: usize = PAGE_SIZE;

pub const RESERVATION_SIZE: usize = CAGED_HEAP_MAX_RESERVATION_SIZE;

pub const MID_OFFSET: usize = CAGED_HEAP_MAX_RESERVATION_SIZE / 2;

impl MemberTestCompressedPointerFindCandidatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMBER_TEST_COMPRESSED_POINTER_FIND_CANDIDATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberTestCompressedPointerFindCandidatesTestVtable {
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

rt::derives!(MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest, base: MemberTest);

impl MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest {
    pub unsafe fn test_body(&self) {
        let obj1 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let obj2 = make_garbage_collected::<GCed>(self.get_allocation_handle());
        rt::local!(member = TaggedUncompressedMember::construct(TestTag1 { _empty: 0 }, obj1));
        // Change pointer, keep TestTag1.
        member.set_as_test_tag1(obj2);
        expect_true!(
            member.is_test_tag1(),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member.Is<TestTag1>()",
            778
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"obj2".p(), c"member.GetUntagged()".p(), obj2.p(), Ptr::to(&mut member.get_untagged())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                        779,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"obj2".p(), c"member.GetAs<TestTag1>()".p(), obj2.p(), Ptr::to(&mut member.get_as_test_tag1())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                        780,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Change to TestTag2 with obj1.
        member.set_as_test_tag2(obj1);
        expect_true!(
            member.is_test_tag2(),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member.Is<TestTag2>()",
            784
        );
        expect_false!(
            member.is_test_tag1(),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member.Is<TestTag1>()",
            785
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"obj1".p(), c"member.GetUntagged()".p(), obj1.p(), Ptr::to(&mut member.get_untagged())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                        786,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"obj1".p(), c"member.GetAs<TestTag2>()".p(), obj1.p(), Ptr::to(&mut member.get_as_test_tag2())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                        787,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Change back to TestTag1 with obj2.
        member.set_as_test_tag1(obj2);
        expect_true!(
            member.is_test_tag1(),
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            c"member.Is<TestTag1>()",
            791
        );
        expect_eq_5!(obj2.p(), Ptr::to(&mut member.get_untagged()), c"obj2", c"member.GetUntagged()", 792);
    }
}

pub static MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_SET_AS_AND_STATE_CHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_member_test_tagged_uncompressed_member_set_as_and_state_change_test_test_info() {
    *MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_SET_AS_AND_STATE_CHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0), c"TaggedUncompressedMemberSetAsAndStateChange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 770)).0), get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 770), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 770), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberTestTaggedUncompressedMemberSetAsAndStateChangeTest>(TestFactoryImpl::<MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest>::new_member_test_tagged_uncompressed_member_set_as_and_state_change_test())).0).release().cast())
    };
}

impl MemberTestTaggedUncompressedMemberSetAsAndStateChangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_SET_AS_AND_STATE_CHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberTestTaggedUncompressedMemberSetAsAndStateChangeTestVtable {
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
pub struct MemberTestTaggedUncompressedMemberTryGetAsTest {
    pub base: MemberTest,
}

rt::derives!(MemberTestTaggedUncompressedMemberTryGetAsTest, base: MemberTest);

impl MemberTestTaggedUncompressedMemberTryGetAsTest {
    pub unsafe fn test_body(&self) {
        let obj = make_garbage_collected::<GCed>(self.get_allocation_handle());
        // Constructed with TestTag1.
        rt::local!(member_t1 = TaggedUncompressedMember::construct(TestTag1 { _empty: 0 }, obj));
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"obj".p(), c"member_t1.TryGetAs<TestTag1>()".p(), obj.p(), Ptr::to(&mut member_t1.try_get_as_test_tag1())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                        801,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_6!(
            Ptr::null(),
            member_t1.try_get_as_test_tag2(),
            GCed,
            c"member_t1.TryGetAs<TestTag2>()",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            802
        );
        // Constructed with TestTag2.
        rt::local!(member_t2 = TaggedUncompressedMember::construct_test_tag2(TestTag2 { _empty: 0 }, obj));
        expect_eq_6!(
            Ptr::null(),
            member_t2.try_get_as_test_tag1(),
            GCed,
            c"member_t2.TryGetAs<TestTag1>()",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            807
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<GCed>, Ptr<GCed>, ()>(c"obj".p(), c"member_t2.TryGetAs<TestTag2>()".p(), obj.p(), Ptr::to(&mut member_t2.try_get_as_test_tag2())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                        808,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Test with nullptr.
        rt::local!(member_null = TaggedUncompressedMember::construct(TestTag1 { _empty: 0 }, Ptr::null()));
        expect_eq_6!(
            Ptr::null(),
            member_null.try_get_as_test_tag1(),
            GCed,
            c"member_null.TryGetAs<TestTag1>()",
            c"../../test/unittests/heap/cppgc/member-unittest.cc",
            813
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<GCed>(c"nullptr".p(), c"member_null.TryGetAs<TestTag2>()".p(), Ptr::null(), member_null.try_get_as_test_tag2()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/member-unittest.cc".p(),
                    814,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_TRY_GET_AS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_member_test_tagged_uncompressed_member_try_get_as_test_test_info() {
    *MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_TRY_GET_AS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemberTest".p(), rt::zeroed!(allocator<i8>))).0), c"TaggedUncompressedMemberTryGetAs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 795)).0), get_type_id_member_test(), SuiteApiResolver::<MemberTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 795), SuiteApiResolver::<MemberTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/member-unittest.cc".p(), 795), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemberTestTaggedUncompressedMemberTryGetAsTest>(TestFactoryImpl::<MemberTestTaggedUncompressedMemberTryGetAsTest>::new_member_test_tagged_uncompressed_member_try_get_as_test())).0).release().cast())
    };
}

impl MemberTestTaggedUncompressedMemberTryGetAsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MemberTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMBER_TEST_TAGGED_UNCOMPRESSED_MEMBER_TRY_GET_AS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MemberTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: MemberTestTaggedUncompressedMemberTryGetAsTestVtable {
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
