// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/prefinalizer-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{make_garbage_collected, make_garbage_collected_4};
use crate::include::cppgc::garbage_collected::{GarbageCollected, GarbageCollectedMixin};
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrPrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest,
    UniquePtrPrefinalizerTestPrefinalizerCalledOnDeadObjectTest,
    UniquePtrPrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest,
    UniquePtrPrefinalizerTestPrefinalizerInvocationPreservesOrderTest,
    UniquePtrPrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest,
    UniquePtrPrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest, UniquePtrPrefinalizerTestVirtualPrefinalizerTest,
    allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::StrongMemberTag;
use crate::src::base::logging::{check_2, check_5};
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_56_VALUE, SOURCE_LOCATION_IMPL_597_VALUE, SOURCE_LOCATION_IMPL_60_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_prefinalizer_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest {
    pub base: TestWithHeap,
}

rt::derives!(PrefinalizerTest, base: TestWithHeap);

impl PrefinalizerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PREFINALIZER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestVtable {
    pub destroy: unsafe fn(*mut PrefinalizerTest),
    pub delete: unsafe fn(*mut PrefinalizerTest),
    pub set_up: unsafe fn(*mut PrefinalizerTest),
    pub tear_down: unsafe fn(*mut PrefinalizerTest),
    pub test_body: unsafe fn(*mut PrefinalizerTest),
    pub setup: unsafe fn(*mut PrefinalizerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PREFINALIZER_TEST_VTABLE: rt::Const<(rt::VTable<PrefinalizerTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrefinalizerTestVtable {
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
pub struct GCed {
    pub _empty: u8,
}

impl GCed {
    #[inline]
    pub unsafe fn construct(&self) {
        self.p().cast::<PrefinalizerRegistration>().construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive(self_) {
            return false;
        }
        self_.pre_finalizer();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn pre_finalizer(&self) {
        *PREFINALIZER_CALLCOUNT.p().m() = (*PREFINALIZER_CALLCOUNT.p()).wrapping_add(1);
    }
}

pub static PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerCalledOnDeadObjectTest {
    pub base: PrefinalizerTest,
}

rt::derives!(PrefinalizerTestPrefinalizerCalledOnDeadObjectTest, base: PrefinalizerTest);

impl PrefinalizerTestPrefinalizerCalledOnDeadObjectTest {
    pub unsafe fn test_body(&self) {
        *PREFINALIZER_CALLCOUNT.p().m() = 0;
        make_garbage_collected::<GCed>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCed::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            39
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            41
        );
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 1),
            PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            43
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PrefinalizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrefinalizerCalledOnDeadObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 35)).0), get_type_id_prefinalizer_test(), SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 35), SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 35), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPrefinalizerTestPrefinalizerCalledOnDeadObjectTest>(TestFactoryImpl::<PrefinalizerTestPrefinalizerCalledOnDeadObjectTest>::new_prefinalizer_test_prefinalizer_called_on_dead_object_test())).0).release().cast())
    };
}

impl PrefinalizerTestPrefinalizerCalledOnDeadObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PrefinalizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PrefinalizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerCalledOnDeadObjectTestVtable {
    pub destroy: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadObjectTest),
    pub delete: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadObjectTest),
    pub set_up: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadObjectTest),
    pub tear_down: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadObjectTest),
    pub test_body: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadObjectTest),
    pub setup: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTestPrefinalizerCalledOnDeadObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrefinalizerTestPrefinalizerCalledOnDeadObjectTestVtable {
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
pub struct PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest {
    pub base: PrefinalizerTest,
}

rt::derives!(PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest, base: PrefinalizerTest);

impl PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest {
    pub unsafe fn test_body(&self) {
        *PREFINALIZER_CALLCOUNT.p().m() = 0;
        {
            rt::object!(
                object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr(
                    make_garbage_collected::<GCed>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_60_VALUE.p() })
                )
            );
            expect_eq!(
                Ptr::to(&mut 0),
                PREFINALIZER_CALLCOUNT.p(),
                u32,
                usize,
                c"0u",
                c"GCed::prefinalizer_callcount",
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
                50
            );
            self.precise_gc();
            expect_eq_2!(
                Ptr::to(&mut 0),
                PREFINALIZER_CALLCOUNT.p(),
                u32,
                usize,
                c"0u",
                c"GCed::prefinalizer_callcount",
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
                52
            );
        }
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 1),
            PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCed::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            55
        );
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_not_called_on_live_object_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PrefinalizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrefinalizerNotCalledOnLiveObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_type_id_prefinalizer_test(), SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 46), SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest>(TestFactoryImpl::<PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest>::new_prefinalizer_test_prefinalizer_not_called_on_live_object_test())).0).release().cast())
    };
}

impl PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PrefinalizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PrefinalizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTestVtable {
    pub destroy: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest),
    pub delete: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest),
    pub set_up: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest),
    pub tear_down: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest),
    pub test_body: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest),
    pub setup:
        unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTestVtable {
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
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

rt::derives!(Mixin, base: GarbageCollectedMixin);

impl Mixin {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<GarbageCollectedMixin>().m() = GarbageCollectedMixin::new();
        self.m().vptr = Ptr::new(rt::table!(MIXIN_VTABLE));
        self.base
            .p()
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive_2(self_) {
            return false;
        }
        self_.pre_finalizer();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn pre_finalizer(&self) {
        *MIXIN_PREFINALIZER_CALLCOUNT.p().m() = (*MIXIN_PREFINALIZER_CALLCOUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinVtable {
    pub trace: unsafe fn(*const Mixin, *mut Visitor),
}

pub static MIXIN_VTABLE: rt::Const<(rt::VTable<MixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MixinVtable { trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) } },
},));

pub static MIXIN_PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

rt::derives!(GCedWithMixin, base: Mixin);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn construct(&self) {
        Mixin::construct(self);
        self.m().vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedWithMixinVtable {
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest {
    pub base: PrefinalizerTest,
}

rt::derives!(PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest, base: PrefinalizerTest);

impl PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest {
    pub unsafe fn test_body(&self) {
        *MIXIN_PREFINALIZER_CALLCOUNT.p().m() = 0;
        make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"Mixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            78
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Mixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            80
        );
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 1),
            MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Mixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            82
        );
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_MIXIN_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_called_on_dead_mixin_object_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_MIXIN_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PrefinalizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrefinalizerCalledOnDeadMixinObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 74)).0), get_type_id_prefinalizer_test(), SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 74), SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 74), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest>(TestFactoryImpl::<PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest>::new_prefinalizer_test_prefinalizer_called_on_dead_mixin_object_test())).0).release().cast())
    };
}

impl PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PrefinalizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_MIXIN_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PrefinalizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTestVtable {
    pub destroy: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest),
    pub delete: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest),
    pub set_up: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest),
    pub tear_down: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest),
    pub test_body: unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest),
    pub setup:
        unsafe fn(*mut PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_MIXIN_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTestVtable {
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
pub struct PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest {
    pub base: PrefinalizerTest,
}

rt::derives!(PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest, base: PrefinalizerTest);

impl PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest {
    pub unsafe fn test_body(&self) {
        *MIXIN_PREFINALIZER_CALLCOUNT.p().m() = 0;
        {
            rt::object!(
                object = BasicPersistent::<GCedWithMixin, StrongPersistentPolicy>::construct_g_ced_with_mixin(
                    make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle()),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_56_VALUE.p() })
                )
            );
            expect_eq!(
                Ptr::to(&mut 0),
                MIXIN_PREFINALIZER_CALLCOUNT.p(),
                u32,
                usize,
                c"0u",
                c"Mixin::prefinalizer_callcount",
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
                90
            );
            self.precise_gc();
            expect_eq_2!(
                Ptr::to(&mut 0),
                MIXIN_PREFINALIZER_CALLCOUNT.p(),
                u32,
                usize,
                c"0u",
                c"Mixin::prefinalizer_callcount",
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
                92
            );
        }
        self.precise_gc();
        expect_eq_2!(
            Ptr::to(&mut 1),
            MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"Mixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            95
        );
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_MIXIN_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_not_called_on_live_mixin_object_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_MIXIN_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PrefinalizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrefinalizerNotCalledOnLiveMixinObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 85)).0), get_type_id_prefinalizer_test(), SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 85), SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 85), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest>(TestFactoryImpl::<PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest>::new_prefinalizer_test_prefinalizer_not_called_on_live_mixin_object_test())).0).release().cast())
    };
}

impl PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PrefinalizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_MIXIN_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PrefinalizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTestVtable {
    pub destroy: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest),
    pub delete: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest),
    pub set_up: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest),
    pub tear_down: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest),
    pub test_body: unsafe fn(*mut PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest),
    pub setup: unsafe fn(
        *mut PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_MIXIN_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTestVtable {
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
pub struct BaseMixin {
    pub base: GarbageCollectedMixin,
}

rt::derives!(BaseMixin, base: GarbageCollectedMixin);

impl BaseMixin {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<GarbageCollectedMixin>().m() = GarbageCollectedMixin::new();
        self.m().vptr = Ptr::new(rt::table!(BASE_MIXIN_VTABLE));
        self.base
            .p()
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive_2(self_) {
            return false;
        }
        self_.pre_finalizer();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseMixinVtable {
    pub trace: unsafe fn(*const BaseMixin, *mut Visitor),
}

pub static BASE_MIXIN_VTABLE: rt::Const<(rt::VTable<BaseMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BaseMixinVtable {
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) },
    },
},));

pub static BASE_MIXIN_PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InheritingMixin {
    pub base: BaseMixin,
    pub pad_8: [u8; 8],
}

rt::derives!(InheritingMixin, base: BaseMixin);

impl InheritingMixin {
    #[inline]
    pub unsafe fn construct(&self) {
        BaseMixin::construct(self);
        self.m().vptr = Ptr::new(rt::table!(INHERITING_MIXIN_VTABLE));
        self.p()
            .cast::<u8>()
            .add(8)
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive_2(self_) {
            return false;
        }
        self_.pre_finalizer();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InheritingMixinVtable {
    pub trace: unsafe fn(*const InheritingMixin, *mut Visitor),
}

pub static INHERITING_MIXIN_VTABLE: rt::Const<(rt::VTable<InheritingMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InheritingMixinVtable {
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) },
    },
},));

pub static INHERITING_MIXIN_PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixins {
    pub base: InheritingMixin,
}

rt::derives!(GCedWithMixins, base: InheritingMixin);

impl GCedWithMixins {
    #[inline]
    pub unsafe fn construct(&self) {
        InheritingMixin::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(G_CED_WITH_MIXINS_VTABLE));
        self.base
            .p()
            .cast::<u8>()
            .add(9)
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive(self_) {
            return false;
        }
        self_.pre_finalizer();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinsVtable {
    pub trace: unsafe fn(*const GCedWithMixins, *mut Visitor),
}

pub static G_CED_WITH_MIXINS_VTABLE: rt::Const<(rt::VTable<GCedWithMixinsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedWithMixinsVtable {
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GarbageCollectedMixin).trace(Ptr::new(p1)) },
    },
},));

pub static G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

impl BaseMixin {
    pub unsafe fn pre_finalizer(&self) {
        expect_eq!(
            Ptr::to(&mut 1),
            G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCedWithMixins::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            132
        );
        expect_eq!(
            Ptr::to(&mut 1),
            INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"InheritingMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            133
        );
        expect_eq!(
            Ptr::to(&mut 0),
            BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"BaseMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            134
        );
        *BASE_MIXIN_PREFINALIZER_CALLCOUNT.p().m() = (*BASE_MIXIN_PREFINALIZER_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl InheritingMixin {
    pub unsafe fn pre_finalizer(&self) {
        expect_eq!(
            Ptr::to(&mut 1),
            G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCedWithMixins::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            139
        );
        expect_eq!(
            Ptr::to(&mut 0),
            INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"InheritingMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            140
        );
        expect_eq!(
            Ptr::to(&mut 0),
            BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"BaseMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            141
        );
        *INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p().m() = true as usize;
    }
}

impl GCedWithMixins {
    pub unsafe fn pre_finalizer(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithMixins::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            146
        );
        expect_eq!(
            Ptr::to(&mut 0),
            INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"InheritingMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            147
        );
        expect_eq!(
            Ptr::to(&mut 0),
            BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"BaseMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            148
        );
        *G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p().m() = true as usize;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerInvocationPreservesOrderTest {
    pub base: PrefinalizerTest,
}

rt::derives!(PrefinalizerTestPrefinalizerInvocationPreservesOrderTest, base: PrefinalizerTest);

impl PrefinalizerTestPrefinalizerInvocationPreservesOrderTest {
    pub unsafe fn test_body(&self) {
        *BASE_MIXIN_PREFINALIZER_CALLCOUNT.p().m() = 0;
        *INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p().m() = 0;
        *G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p().m() = 0;
        make_garbage_collected::<GCedWithMixins>(self.get_allocation_handle());
        expect_eq!(
            Ptr::to(&mut 0),
            G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithMixins::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            159
        );
        expect_eq!(
            Ptr::to(&mut 0),
            INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"InheritingMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            160
        );
        expect_eq!(
            Ptr::to(&mut 0),
            BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"BaseMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            161
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCedWithMixins::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            163
        );
        expect_eq!(
            Ptr::to(&mut 1),
            INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"InheritingMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            164
        );
        expect_eq!(
            Ptr::to(&mut 1),
            BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"BaseMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            165
        );
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 1),
            G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCedWithMixins::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            167
        );
        expect_eq!(
            Ptr::to(&mut 1),
            INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"InheritingMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            168
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"BaseMixin::prefinalizer_callcount",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            169
        );
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_INVOCATION_PRESERVES_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_invocation_preserves_order_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_INVOCATION_PRESERVES_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PrefinalizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrefinalizerInvocationPreservesOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 153)).0), get_type_id_prefinalizer_test(), SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 153), SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 153), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPrefinalizerTestPrefinalizerInvocationPreservesOrderTest>(TestFactoryImpl::<PrefinalizerTestPrefinalizerInvocationPreservesOrderTest>::new_prefinalizer_test_prefinalizer_invocation_preserves_order_test())).0).release().cast())
    };
}

impl PrefinalizerTestPrefinalizerInvocationPreservesOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PrefinalizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PREFINALIZER_TEST_PREFINALIZER_INVOCATION_PRESERVES_ORDER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PrefinalizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerInvocationPreservesOrderTestVtable {
    pub destroy: unsafe fn(*mut PrefinalizerTestPrefinalizerInvocationPreservesOrderTest),
    pub delete: unsafe fn(*mut PrefinalizerTestPrefinalizerInvocationPreservesOrderTest),
    pub set_up: unsafe fn(*mut PrefinalizerTestPrefinalizerInvocationPreservesOrderTest),
    pub tear_down: unsafe fn(*mut PrefinalizerTestPrefinalizerInvocationPreservesOrderTest),
    pub test_body: unsafe fn(*mut PrefinalizerTestPrefinalizerInvocationPreservesOrderTest),
    pub setup:
        unsafe fn(*mut PrefinalizerTestPrefinalizerInvocationPreservesOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PREFINALIZER_TEST_PREFINALIZER_INVOCATION_PRESERVES_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTestPrefinalizerInvocationPreservesOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrefinalizerTestPrefinalizerInvocationPreservesOrderTestVtable {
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
pub struct LinkedNode {
    pub next: BasicMember<LinkedNode, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl LinkedNode {
    #[inline]
    pub unsafe fn construct(&self, next: Ptr<Self>) { self.next.construct(next); }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.next.p()); }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Self> { self.next.to_ptr() }

    #[inline]
    pub unsafe fn remove_next(&self) {
        check_5!(self.next, c"next_");
        self.next.assign(self.next.next.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatingPrefinalizer {
    pub parent_node: BasicMember<LinkedNode, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl MutatingPrefinalizer {
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive(self_) {
            return false;
        }
        self_.pre_finalizer();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn pre_finalizer(&self) {
        // Pre-finalizers are generally used to mutate the object graph. The API
        // does not allow distinguishing between live and dead objects. It is
        // generally safe to re-write the dead *or* the live object graph. Adding
        // a dead object to the live graph must not happen.
        //
        // remove_next() must not trigger a write barrier. In the case all LinkedNode
        // objects die at the same time, the graph is mutated with a dead object.
        // This is only safe when the dead object is added to a dead subgraph.
        self.parent_node.remove_next();
    }

    #[inline]
    pub unsafe fn construct(&self, parent: Ptr<LinkedNode>) {
        self.parent_node
            .p()
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
        self.parent_node.construct(parent);
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.parent_node.p()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest {
    pub base: PrefinalizerTest,
}

rt::derives!(PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest, base: PrefinalizerTest);

impl PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            root = BasicPersistent::<LinkedNode, StrongPersistentPolicy>::construct_linked_node(
                make_garbage_collected_4::<LinkedNode, _, _>(
                    self.get_allocation_handle(),
                    Ptr::to(&mut make_garbage_collected_4::<LinkedNode, _, _>(
                        self.get_allocation_handle(),
                        Ptr::to(&mut make_garbage_collected_4::<LinkedNode, Ptr<rt::c_void>, _>(
                            self.get_allocation_handle(),
                            Ptr::to(&mut Ptr::null())
                        ))
                    ))
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_597_VALUE.p() })
            )
        );
        check_2!(root.next(), c"root->next()");
        make_garbage_collected_4::<MutatingPrefinalizer, _, _>(self.get_allocation_handle(), Ptr::to(&mut root.get()));
        self.precise_gc();
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_CAN_REWIRE_GRAPH_WITH_LIVE_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_can_rewire_graph_with_live_objects_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_CAN_REWIRE_GRAPH_WITH_LIVE_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PrefinalizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrefinalizerCanRewireGraphWithLiveObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 218)).0), get_type_id_prefinalizer_test(), SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 218), SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest>(TestFactoryImpl::<PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest>::new_prefinalizer_test_prefinalizer_can_rewire_graph_with_live_objects_test())).0).release().cast())
    };
}

impl PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PrefinalizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PREFINALIZER_TEST_PREFINALIZER_CAN_REWIRE_GRAPH_WITH_LIVE_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PrefinalizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTestVtable {
    pub destroy: unsafe fn(*mut PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest),
    pub delete: unsafe fn(*mut PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest),
    pub set_up: unsafe fn(*mut PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest),
    pub tear_down: unsafe fn(*mut PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest),
    pub test_body: unsafe fn(*mut PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest),
    pub setup: unsafe fn(
        *mut PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PREFINALIZER_TEST_PREFINALIZER_CAN_REWIRE_GRAPH_WITH_LIVE_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTestVtable {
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
pub struct GCedBase {
    pub vptr: Ptr<rt::Table>,
}

impl GCedBase {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(G_CED_BASE_VTABLE));
        self.vptr
            .p()
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive(self_) {
            return false;
        }
        self_.dyn_pre_finalize();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline(always)]
    pub unsafe fn dyn_pre_finalize(&self) { ((*self.p().cast::<Ptr<GCedBaseVtable>>()).pre_finalize)(self.p().raw()) }

    #[inline]
    pub unsafe fn pre_finalize(&self) { *PREFINALIZER_COUNT.p().m() = (*PREFINALIZER_COUNT.p()).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedBaseVtable {
    pub pre_finalize: unsafe fn(*mut GCedBase),
}

pub static G_CED_BASE_VTABLE: rt::Const<(rt::VTable<GCedBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedBaseVtable { pre_finalize: |p0| unsafe { (*p0).pre_finalize() } },
},));

rt::derives!(GCedBase as GarbageCollected<GCedBase>);

pub static PREFINALIZER_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedInherited {
    pub base: GCedBase,
}

rt::derives!(GCedInherited, base: GCedBase);

impl GCedInherited {
    #[inline]
    pub unsafe fn construct(&self) {
        GCedBase::construct(self);
        self.m().vptr = Ptr::new(rt::table!(G_CED_INHERITED_VTABLE));
    }

    #[inline]
    pub unsafe fn pre_finalize(&self) {
        *G_CED_INHERITED_PREFINALIZER_COUNT.p().m() = (*G_CED_INHERITED_PREFINALIZER_COUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedInheritedVtable {
    pub pre_finalize: unsafe fn(*mut GCedInherited),
}

pub static G_CED_INHERITED_VTABLE: rt::Const<(rt::VTable<GCedInheritedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedInheritedVtable { pre_finalize: |p0| unsafe { (*p0).pre_finalize() } },
},));

pub static G_CED_INHERITED_PREFINALIZER_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestVirtualPrefinalizerTest {
    pub base: PrefinalizerTest,
}

rt::derives!(PrefinalizerTestVirtualPrefinalizerTest, base: PrefinalizerTest);

impl PrefinalizerTestVirtualPrefinalizerTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<GCedInherited>(self.get_allocation_handle());
        *PREFINALIZER_COUNT.p().m() = 0;
        *G_CED_INHERITED_PREFINALIZER_COUNT.p().m() = 0;
        self.precise_gc();
        expect_eq!(
            Ptr::to(&mut 0),
            PREFINALIZER_COUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedBase::prefinalizer_count_",
            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc",
            372
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_u32(c"0u".p(), c"GCedInherited::prefinalizer_count_".p(), Ptr::to(&mut 0), G_CED_INHERITED_PREFINALIZER_COUNT.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(),
                    373,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static PREFINALIZER_TEST_VIRTUAL_PREFINALIZER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_virtual_prefinalizer_test_test_info() {
    *PREFINALIZER_TEST_VIRTUAL_PREFINALIZER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PrefinalizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"VirtualPrefinalizer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 367)).0), get_type_id_prefinalizer_test(), SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 367), SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".p(), 367), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPrefinalizerTestVirtualPrefinalizerTest>(TestFactoryImpl::<PrefinalizerTestVirtualPrefinalizerTest>::new_prefinalizer_test_virtual_prefinalizer_test())).0).release().cast())
    };
}

impl PrefinalizerTestVirtualPrefinalizerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PrefinalizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PREFINALIZER_TEST_VIRTUAL_PREFINALIZER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PrefinalizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestVirtualPrefinalizerTestVtable {
    pub destroy: unsafe fn(*mut PrefinalizerTestVirtualPrefinalizerTest),
    pub delete: unsafe fn(*mut PrefinalizerTestVirtualPrefinalizerTest),
    pub set_up: unsafe fn(*mut PrefinalizerTestVirtualPrefinalizerTest),
    pub tear_down: unsafe fn(*mut PrefinalizerTestVirtualPrefinalizerTest),
    pub test_body: unsafe fn(*mut PrefinalizerTestVirtualPrefinalizerTest),
    pub setup: unsafe fn(*mut PrefinalizerTestVirtualPrefinalizerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PREFINALIZER_TEST_VIRTUAL_PREFINALIZER_TEST_VTABLE: rt::Const<(
    rt::VTable<PrefinalizerTestVirtualPrefinalizerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrefinalizerTestVirtualPrefinalizerTestVtable {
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
