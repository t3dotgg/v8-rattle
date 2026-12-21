// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/garbage-collected-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{CallWithObject, New, make_garbage_collected, make_garbage_collected_2};
use crate::include::cppgc::garbage_collected::{GarbageCollected, GarbageCollectedMixin};
use crate::include::cppgc::trace_trait::{Trace, TraceTraitBase};
use crate::include::cppgc::visitor::Visitor;
use crate::lib::memory::{
    UniquePtrGarbageCollectedTestCompleteTypeTraitTest, UniquePtrGarbageCollectedTestGarbageCollectedMixinTraitTest,
    UniquePtrGarbageCollectedTestGarbageCollectedOrMixinTraitTest,
    UniquePtrGarbageCollectedTestGarbageCollectedTraitTest,
    UniquePtrGarbageCollectedTestGarbageCollectedWithMixinTraitTest,
    UniquePtrGarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest,
    UniquePtrGarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest,
    UniquePtrGarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest,
    UniquePtrGarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest,
    UniquePtrGarbageCollectedTestWithHeapPostConstructionCallbackTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_void;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_garbage_collected_test_with_heap;
use crate::test_::unittests::heap::cppgc::tests::TestSupportingAllocationOnly;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: Ptr<rt::Table>,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(G_CED_VTABLE)) } }
}

rt::forward!(GCed as New: new() -> Self = Self::new);

impl GCed {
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

rt::forward!(GCed as Trace: trace(&self, p1: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

rt::derives!(Mixin, base: GarbageCollectedMixin);

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.vptr = Ptr::new(rt::table!(MIXIN_VTABLE));
        this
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

rt::derives!(GCedWithMixin, base: Mixin);

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_VTABLE));
        this
    }
}

rt::forward!(GCedWithMixin as New: new() -> Self = Self::new);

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
pub struct GarbageCollectedTestWithHeap {
    pub base: TestSupportingAllocationOnly,
}

rt::derives!(GarbageCollectedTestWithHeap, base: TestSupportingAllocationOnly);

impl GarbageCollectedTestWithHeap {
    #[inline]
    pub unsafe fn construct(&self) {
        TestSupportingAllocationOnly::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_WITH_HEAP_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestSupportingAllocationOnly::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub set_up: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub test_body: unsafe fn(*mut GarbageCollectedTestWithHeap),
    pub setup: unsafe fn(*mut GarbageCollectedTestWithHeap) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_VTABLE: rt::Const<(rt::VTable<GarbageCollectedTestWithHeapVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GarbageCollectedTestWithHeapVtable {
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
pub struct GarbageCollectedTestGarbageCollectedTraitTest {
    pub base: Test,
}

rt::derives!(GarbageCollectedTestGarbageCollectedTraitTest, base: Test);

impl GarbageCollectedTestGarbageCollectedTraitTest {
    pub unsafe fn test_body(&self) {}
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTest".p(), rt::zeroed!(allocator<i8>))).0), c"GarbageCollectedTrait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 48)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 48), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 48), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestGarbageCollectedTraitTest>(TestFactoryImpl::<GarbageCollectedTestGarbageCollectedTraitTest>::new_garbage_collected_test_garbage_collected_trait_test())).0).release().cast())
    };
}

impl GarbageCollectedTestGarbageCollectedTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestGarbageCollectedTraitTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestGarbageCollectedTraitTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestGarbageCollectedTraitTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestGarbageCollectedTraitTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestGarbageCollectedTraitTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestGarbageCollectedTraitTest),
    pub setup: unsafe fn(*mut GarbageCollectedTestGarbageCollectedTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_TRAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestGarbageCollectedTraitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestGarbageCollectedTraitTestVtable {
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
pub struct GarbageCollectedTestGarbageCollectedMixinTraitTest {
    pub base: Test,
}

rt::derives!(GarbageCollectedTestGarbageCollectedMixinTraitTest, base: Test);

impl GarbageCollectedTestGarbageCollectedMixinTraitTest {
    pub unsafe fn test_body(&self) {}
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_MIXIN_TRAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_garbage_collected_mixin_trait_test_test_info() {
    *GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_MIXIN_TRAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTest".p(), rt::zeroed!(allocator<i8>))).0), c"GarbageCollectedMixinTrait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 58)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 58), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 58), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestGarbageCollectedMixinTraitTest>(TestFactoryImpl::<GarbageCollectedTestGarbageCollectedMixinTraitTest>::new_garbage_collected_test_garbage_collected_mixin_trait_test())).0).release().cast())
    };
}

impl GarbageCollectedTestGarbageCollectedMixinTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_MIXIN_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestGarbageCollectedMixinTraitTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestGarbageCollectedMixinTraitTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestGarbageCollectedMixinTraitTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestGarbageCollectedMixinTraitTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestGarbageCollectedMixinTraitTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestGarbageCollectedMixinTraitTest),
    pub setup: unsafe fn(*mut GarbageCollectedTestGarbageCollectedMixinTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_MIXIN_TRAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestGarbageCollectedMixinTraitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestGarbageCollectedMixinTraitTestVtable {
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
pub struct GarbageCollectedTestGarbageCollectedOrMixinTraitTest {
    pub base: Test,
}

rt::derives!(GarbageCollectedTestGarbageCollectedOrMixinTraitTest, base: Test);

impl GarbageCollectedTestGarbageCollectedOrMixinTraitTest {
    pub unsafe fn test_body(&self) {}
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_OR_MIXIN_TRAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_garbage_collected_or_mixin_trait_test_test_info() {
    *GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_OR_MIXIN_TRAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTest".p(), rt::zeroed!(allocator<i8>))).0), c"GarbageCollectedOrMixinTrait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 68)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 68), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 68), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestGarbageCollectedOrMixinTraitTest>(TestFactoryImpl::<GarbageCollectedTestGarbageCollectedOrMixinTraitTest>::new_garbage_collected_test_garbage_collected_or_mixin_trait_test())).0).release().cast())
    };
}

impl GarbageCollectedTestGarbageCollectedOrMixinTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_OR_MIXIN_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestGarbageCollectedOrMixinTraitTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestGarbageCollectedOrMixinTraitTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestGarbageCollectedOrMixinTraitTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestGarbageCollectedOrMixinTraitTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestGarbageCollectedOrMixinTraitTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestGarbageCollectedOrMixinTraitTest),
    pub setup:
        unsafe fn(*mut GarbageCollectedTestGarbageCollectedOrMixinTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_OR_MIXIN_TRAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestGarbageCollectedOrMixinTraitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestGarbageCollectedOrMixinTraitTestVtable {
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
pub struct GarbageCollectedTestGarbageCollectedWithMixinTraitTest {
    pub base: Test,
}

rt::derives!(GarbageCollectedTestGarbageCollectedWithMixinTraitTest, base: Test);

impl GarbageCollectedTestGarbageCollectedWithMixinTraitTest {
    pub unsafe fn test_body(&self) {}
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_WITH_MIXIN_TRAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_garbage_collected_with_mixin_trait_test_test_info() {
    *GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_WITH_MIXIN_TRAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTest".p(), rt::zeroed!(allocator<i8>))).0), c"GarbageCollectedWithMixinTrait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 78), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestGarbageCollectedWithMixinTraitTest>(TestFactoryImpl::<GarbageCollectedTestGarbageCollectedWithMixinTraitTest>::new_garbage_collected_test_garbage_collected_with_mixin_trait_test())).0).release().cast())
    };
}

impl GarbageCollectedTestGarbageCollectedWithMixinTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_WITH_MIXIN_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestGarbageCollectedWithMixinTraitTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestGarbageCollectedWithMixinTraitTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestGarbageCollectedWithMixinTraitTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestGarbageCollectedWithMixinTraitTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestGarbageCollectedWithMixinTraitTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestGarbageCollectedWithMixinTraitTest),
    pub setup:
        unsafe fn(*mut GarbageCollectedTestGarbageCollectedWithMixinTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_WITH_MIXIN_TRAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestGarbageCollectedWithMixinTraitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestGarbageCollectedWithMixinTraitTestVtable {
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
pub struct GarbageCollectedTestCompleteTypeTraitTest {
    pub base: Test,
}

rt::derives!(GarbageCollectedTestCompleteTypeTraitTest, base: Test);

impl GarbageCollectedTestCompleteTypeTraitTest {
    pub unsafe fn test_body(&self) {}
}

pub static GARBAGE_COLLECTED_TEST_COMPLETE_TYPE_TRAIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_complete_type_trait_test_test_info() {
    *GARBAGE_COLLECTED_TEST_COMPLETE_TYPE_TRAIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompleteTypeTrait".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 94), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestCompleteTypeTraitTest>(TestFactoryImpl::<GarbageCollectedTestCompleteTypeTraitTest>::new_garbage_collected_test_complete_type_trait_test())).0).release().cast())
    };
}

impl GarbageCollectedTestCompleteTypeTraitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_COMPLETE_TYPE_TRAIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestCompleteTypeTraitTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestCompleteTypeTraitTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestCompleteTypeTraitTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestCompleteTypeTraitTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestCompleteTypeTraitTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestCompleteTypeTraitTest),
    pub setup: unsafe fn(*mut GarbageCollectedTestCompleteTypeTraitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_COMPLETE_TYPE_TRAIT_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestCompleteTypeTraitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestCompleteTypeTraitTestVtable {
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
pub struct GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest {
    pub base: GarbageCollectedTestWithHeap,
}

rt::derives!(GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest, base: GarbageCollectedTestWithHeap);

impl GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest {
    pub unsafe fn test_body(&self) {
        let gced = make_garbage_collected::<GCed>(self.get_allocation_handle());
        let gced_with_mixin = make_garbage_collected::<GCedWithMixin>(self.get_allocation_handle());
        let base_object_payload =
            TraceTraitBase::<Mixin>::get_trace_descriptor_2(gced_with_mixin.cast()).base_object_payload;
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_void::<GCedWithMixin>(c"gced_with_mixin".p(), c"base_object_payload".p(), gced_with_mixin.p(), base_object_payload.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(),
                        106,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_void(c"gced".p(), c"base_object_payload".p(), gced.p(), base_object_payload.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(),
                    107,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GET_OBJECT_START_RETURNS_CURRENT_ADDRESS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_get_object_start_returns_current_address_test_test_info() {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_GET_OBJECT_START_RETURNS_CURRENT_ADDRESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTestWithHeap".p(), rt::zeroed!(allocator<i8>))).0), c"GetObjectStartReturnsCurrentAddress".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 99)).0), get_type_id_garbage_collected_test_with_heap(), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 99), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 99), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest>(TestFactoryImpl::<GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest>::new_garbage_collected_test_with_heap_get_object_start_returns_current_address_test())).0).release().cast())
    };
}

impl GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GarbageCollectedTestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_WITH_HEAP_GET_OBJECT_START_RETURNS_CURRENT_ADDRESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GarbageCollectedTestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest),
    pub setup: unsafe fn(
        *mut GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GET_OBJECT_START_RETURNS_CURRENT_ADDRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTestVtable {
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
pub struct GCedWithPostConstructionCallback {
    pub base: GCed,
}

rt::derives!(GCedWithPostConstructionCallback, base: GCed);

impl GCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCed::new() };
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_POST_CONSTRUCTION_CALLBACK_VTABLE));
        *CB_CALLCOUNT.p().m() = 0;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithPostConstructionCallbackVtable {
    pub trace: unsafe fn(*const GCedWithPostConstructionCallback, *mut Visitor),
}

pub static G_CED_WITH_POST_CONSTRUCTION_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<GCedWithPostConstructionCallbackVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedWithPostConstructionCallbackVtable {
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GCed).trace(Ptr::new(p1)) },
    },
},));

rt::forward!(GCedWithPostConstructionCallback as New: new() -> Self = Self::new);

pub static CB_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MixinWithPostConstructionCallback {
    pub _empty: u8,
}

impl MixinWithPostConstructionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { _empty: 0 };
        *MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p().m() = 0;
        this
    }
}

pub static MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithPostConstructionCallback {
    pub base: GCed,
}

rt::derives!(GCedWithMixinWithPostConstructionCallback, base: GCed);

impl GCedWithMixinWithPostConstructionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCed::new() };
        _ = MixinWithPostConstructionCallback::new();
        this.vptr = Ptr::new(rt::table!(G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_VTABLE));
        this
    }
}

rt::forward!(GCedWithMixinWithPostConstructionCallback as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithPostConstructionCallbackVtable {
    pub trace: unsafe fn(*const GCedWithMixinWithPostConstructionCallback, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<GCedWithMixinWithPostConstructionCallbackVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCedWithMixinWithPostConstructionCallbackVtable {
        trace: |p0, p1| unsafe { Ptr::new(p0 as *mut GCed).trace(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostConstructionCallbackTraitGCedWithPostConstructionCallback {
    pub _empty: u8,
}

impl PostConstructionCallbackTraitGCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn call(object: Ptr<GCedWithPostConstructionCallback>) {
        expect_false!(
            HeapObjectHeader::from_object_mut(object.cast()).is_in_construction::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            c"internal::HeapObjectHeader::FromObject(object).IsInConstruction()",
            139
        );
        *CB_CALLCOUNT.p().m() = (*CB_CALLCOUNT.p()).wrapping_add(1);
    }
}

rt::forward!(PostConstructionCallbackTraitGCedWithPostConstructionCallback as CallWithObject<GCedWithPostConstructionCallback>: call(object: Ptr<GCedWithPostConstructionCallback>) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback {
    pub _empty: u8,
}

impl PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback {
    /// The parameter could just be T*.
    #[inline]
    pub unsafe fn call(object: Ptr<GCedWithMixinWithPostConstructionCallback>) {
        expect_false!(
            HeapObjectHeader::from_object_mut(object.cast()).is_in_construction::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            c"internal::HeapObjectHeader::FromObject(object).IsInConstruction()",
            151
        );
        *MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p().m() =
            (*MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p()).wrapping_add(1);
    }
}

rt::forward!(PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback as CallWithObject<GCedWithMixinWithPostConstructionCallback>: call(object: Ptr<GCedWithMixinWithPostConstructionCallback>) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapPostConstructionCallbackTest {
    pub base: GarbageCollectedTestWithHeap,
}

rt::derives!(GarbageCollectedTestWithHeapPostConstructionCallbackTest, base: GarbageCollectedTestWithHeap);

impl GarbageCollectedTestWithHeapPostConstructionCallbackTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            CB_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"GCedWithPostConstructionCallback::cb_callcount",
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            159
        );
        make_garbage_collected_2::<
            GCedWithPostConstructionCallback,
            PostConstructionCallbackTraitGCedWithPostConstructionCallback,
        >(self.get_allocation_handle());
        expect_eq_2!(
            Ptr::to(&mut 1),
            CB_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"GCedWithPostConstructionCallback::cb_callcount",
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            161
        );
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_post_construction_callback_test_test_info() {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTestWithHeap".p(), rt::zeroed!(allocator<i8>))).0), c"PostConstructionCallback".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_garbage_collected_test_with_heap(), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 158), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestWithHeapPostConstructionCallbackTest>(TestFactoryImpl::<GarbageCollectedTestWithHeapPostConstructionCallbackTest>::new_garbage_collected_test_with_heap_post_construction_callback_test())).0).release().cast())
    };
}

impl GarbageCollectedTestWithHeapPostConstructionCallbackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GarbageCollectedTestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GarbageCollectedTestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapPostConstructionCallbackTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackTest),
    pub setup:
        unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeapPostConstructionCallbackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestWithHeapPostConstructionCallbackTestVtable {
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
pub struct GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest {
    pub base: GarbageCollectedTestWithHeap,
}

rt::derives!(GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest, base: GarbageCollectedTestWithHeap);

impl GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest {
    pub unsafe fn test_body(&self) {
        expect_eq!(
            Ptr::to(&mut 0),
            MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p(),
            u32,
            usize,
            c"0u",
            c"MixinWithPostConstructionCallback::cb_callcount",
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            165
        );
        make_garbage_collected_2::<
            GCedWithMixinWithPostConstructionCallback,
            PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback,
        >(self.get_allocation_handle());
        expect_eq_2!(
            Ptr::to(&mut 1),
            MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p(),
            u32,
            usize,
            c"1u",
            c"MixinWithPostConstructionCallback::cb_callcount",
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            168
        );
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_FOR_MIXIN_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_post_construction_callback_for_mixin_test_test_info() {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_FOR_MIXIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTestWithHeap".p(), rt::zeroed!(allocator<i8>))).0), c"PostConstructionCallbackForMixin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_type_id_garbage_collected_test_with_heap(), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 164), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest>(TestFactoryImpl::<GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest>::new_garbage_collected_test_with_heap_post_construction_callback_for_mixin_test())).0).release().cast())
    };
}

impl GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GarbageCollectedTestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_FOR_MIXIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GarbageCollectedTestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest),
    pub setup: unsafe fn(
        *mut GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_FOR_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTestVtable {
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

pub unsafe fn get_dummy_value() -> i32 {
    if GET_DUMMY_VALUE_MUTEX_GUARD.begin() {
        GET_DUMMY_VALUE_MUTEX.p().construct();
        rt::at_exit!(GET_DUMMY_VALUE_MUTEX.p());
        GET_DUMMY_VALUE_MUTEX_GUARD.end();
    }
    // Global lock access to avoid reordering.
    let _guard = rt::scoped(MutexGuard::new(GET_DUMMY_VALUE_MUTEX.p()));
    *GET_DUMMY_VALUE_RET.p()
}

pub static GET_DUMMY_VALUE_MUTEX: rt::Global<Mutex> = rt::Global::zeroed();

pub static GET_DUMMY_VALUE_MUTEX_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static GET_DUMMY_VALUE_RET: rt::Global<i32> = rt::Global::new(43);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckObjectInConstructionBeforeInitializerList {
    pub in_construction_before_initializer_list: bool,
    pub unused_int: i32,
}

impl CheckObjectInConstructionBeforeInitializerList {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().in_construction_before_initializer_list =
            HeapObjectHeader::from_object_mut(self.p().cast()).is_in_construction::<{ AccessMode::NonAtomic as u8 }>();
        self.m().unused_int = get_dummy_value();
        expect_true!(
            self.in_construction_before_initializer_list,
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            c"in_construction_before_initializer_list_",
            188
        );
        expect_true_2!(
            HeapObjectHeader::from_object_mut(self.p().cast()).is_in_construction::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            c"HeapObjectHeader::FromObject(this).IsInConstruction()",
            189
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMixinInConstructionBeforeInitializerList {
    pub base: GarbageCollectedMixin,
    pub in_construction_before_initializer_list: bool,
    pub unused_int: i32,
}

rt::derives!(CheckMixinInConstructionBeforeInitializerList, base: GarbageCollectedMixin);

impl CheckMixinInConstructionBeforeInitializerList {
    #[inline]
    pub unsafe fn construct(&self, payload_start: Ptr<rt::c_void>) {
        *self.p().cast::<GarbageCollectedMixin>().m() = GarbageCollectedMixin::new();
        self.m().vptr = Ptr::new(rt::table!(CHECK_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE));
        self.m().in_construction_before_initializer_list =
            HeapObjectHeader::from_object_mut(payload_start).is_in_construction::<{ AccessMode::NonAtomic as u8 }>();
        self.m().unused_int = get_dummy_value();
        expect_true!(
            self.in_construction_before_initializer_list,
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            c"in_construction_before_initializer_list_",
            206
        );
        expect_true_2!(
            HeapObjectHeader::from_object_mut(payload_start).is_in_construction::<{ AccessMode::NonAtomic as u8 }>(),
            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc",
            c"HeapObjectHeader::FromObject(payload_start).IsInConstruction()",
            207
        );
    }

    #[inline]
    pub unsafe fn trace(&self, p1: Ptr<Visitor>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMixinInConstructionBeforeInitializerListVtable {
    pub trace: unsafe fn(*const CheckMixinInConstructionBeforeInitializerList, *mut Visitor),
}

pub static CHECK_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE: rt::Const<(
    rt::VTable<CheckMixinInConstructionBeforeInitializerListVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CheckMixinInConstructionBeforeInitializerListVtable { trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinForcingVTable {
    pub vptr: Ptr<rt::Table>,
}

impl UnmanagedMixinForcingVTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(UNMANAGED_MIXIN_FORCING_V_TABLE_VTABLE)) } }

    #[inline]
    pub unsafe fn force_v_table(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinForcingVTableVtable {
    pub force_v_table: unsafe fn(*mut UnmanagedMixinForcingVTable),
}

pub static UNMANAGED_MIXIN_FORCING_V_TABLE_VTABLE: rt::Const<(rt::VTable<UnmanagedMixinForcingVTableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnmanagedMixinForcingVTableVtable { force_v_table: |p0| unsafe { (*p0).force_v_table() } },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckGCedWithMixinInConstructionBeforeInitializerList {
    pub base_unmanaged_mixin_forcing_v_table: UnmanagedMixinForcingVTable,
    pub base_check_mixin_in_construction_before_initializer_list: CheckMixinInConstructionBeforeInitializerList,
}

rt::derives!(CheckGCedWithMixinInConstructionBeforeInitializerList, base_unmanaged_mixin_forcing_v_table: UnmanagedMixinForcingVTable);

impl CheckGCedWithMixinInConstructionBeforeInitializerList {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<UnmanagedMixinForcingVTable>().m() = UnmanagedMixinForcingVTable::new();
        self.m().vptr = Ptr::new(rt::table!(CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE));
        self.m().base_check_mixin_in_construction_before_initializer_list.vptr =
            Ptr::new(rt::table!(CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE, 1));
        self.base_check_mixin_in_construction_before_initializer_list.construct(self.p().cast());
        self.m().vptr = Ptr::new(rt::table!(CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE));
        self.m().base_check_mixin_in_construction_before_initializer_list.vptr =
            Ptr::new(rt::table!(CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE, 1));
        // Ensure that compiler indeed generated an inner object.
        let _cmp =
            self.p().cast::<rt::c_void>() != self.base_check_mixin_in_construction_before_initializer_list.p().cast();
        rt::check!(
            _cmp,
            v8_fatal,
            c"this != static_cast<void*>( static_cast<CheckMixinInConstructionBeforeInitializerList*>(this))"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckGCedWithMixinInConstructionBeforeInitializerListVtable {
    pub force_v_table: unsafe fn(*mut CheckGCedWithMixinInConstructionBeforeInitializerList),
}

pub static CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE: rt::Const<(
    rt::VTable<CheckGCedWithMixinInConstructionBeforeInitializerListVtable>,
    rt::VTable<CheckMixinInConstructionBeforeInitializerListVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CheckGCedWithMixinInConstructionBeforeInitializerListVtable {
            force_v_table: |p0| unsafe { Ptr::new(p0 as *mut UnmanagedMixinForcingVTable).force_v_table() },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CheckGCedWithMixinInConstructionBeforeInitializerList,
            base_check_mixin_in_construction_before_initializer_list
        ) as isize),
        type_info: ptr::null(),
        slots: CheckMixinInConstructionBeforeInitializerListVtable {
            trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest {
    pub base: GarbageCollectedTestWithHeap,
}

rt::derives!(GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest, base: GarbageCollectedTestWithHeap);

impl GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<CheckObjectInConstructionBeforeInitializerList>(self.get_allocation_handle());
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_IN_CONSTRUCTION_DURING_CTOR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_garbage_collected_in_construction_during_ctor_test_test_info() {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_IN_CONSTRUCTION_DURING_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTestWithHeap".p(), rt::zeroed!(allocator<i8>))).0), c"GarbageCollectedInConstructionDuringCtor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 240)).0), get_type_id_garbage_collected_test_with_heap(), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 240), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 240), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest>(TestFactoryImpl::<GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest>::new_garbage_collected_test_with_heap_garbage_collected_in_construction_during_ctor_test())).0).release().cast())
    };
}

impl GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GarbageCollectedTestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_IN_CONSTRUCTION_DURING_CTOR_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GarbageCollectedTestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest),
    pub setup: unsafe fn(
        *mut GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_IN_CONSTRUCTION_DURING_CTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTestVtable {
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
pub struct GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest {
    pub base: GarbageCollectedTestWithHeap,
}

rt::derives!(GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest, base: GarbageCollectedTestWithHeap);

impl GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest {
    pub unsafe fn test_body(&self) {
        make_garbage_collected::<CheckGCedWithMixinInConstructionBeforeInitializerList>(self.get_allocation_handle());
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_MIXIN_IN_CONSTRUCTION_DURING_CTOR_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_garbage_collected_mixin_in_construction_during_ctor_test_test_info()
 {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_MIXIN_IN_CONSTRUCTION_DURING_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GarbageCollectedTestWithHeap".p(), rt::zeroed!(allocator<i8>))).0), c"GarbageCollectedMixinInConstructionDuringCtor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 246)).0), get_type_id_garbage_collected_test_with_heap(), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 246), SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".p(), 246), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest>(TestFactoryImpl::<GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest>::new_garbage_collected_test_with_heap_garbage_collected_mixin_in_construction_during_ctor_test())).0).release().cast())
    };
}

impl GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GarbageCollectedTestWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_MIXIN_IN_CONSTRUCTION_DURING_CTOR_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GarbageCollectedTestWithHeap::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTestVtable {
    pub destroy: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest),
    pub delete: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest),
    pub set_up: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest),
    pub tear_down: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest),
    pub test_body: unsafe fn(*mut GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest),
    pub setup: unsafe fn(
        *mut GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_MIXIN_IN_CONSTRUCTION_DURING_CTOR_TEST_VTABLE: rt::Const<
    (rt::VTable<GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTestVtable {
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
