// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/garbage-collected-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
    make_garbage_collected_allocation_handle_2, make_garbage_collected_allocation_handle_6,
};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::trace_trait::TraceTraitBase;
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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::v8_fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::execution::microtask_queue::Construct;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::objects::string::New;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_check_g_ced_with_mixin_in_construction_before_initializer_list;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_void;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_garbage_collected_test_with_heap;
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub vptr: *const rt::Table,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const G_CED_VTABLE.0.0.slots as *const rt::Table } }
}

impl New for GCed {
    #[inline(always)]
    unsafe fn new() -> Self { GCed::new() }
}

impl GCed {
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
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

impl Mixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GarbageCollectedMixin::new() };
        this.base.vptr = &raw const MIXIN_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MixinVtable {
        trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Mixin::new() };
        this.base.base.vptr = &raw const G_CED_WITH_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for GCedWithMixin {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithMixin::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinVtable {
    pub trace: unsafe fn(*const GCedWithMixin, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_VTABLE: rt::Const<(rt::VTable<GCedWithMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixinVtable {
        trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeap {
    pub base: TestSupportingAllocationOnly,
}

impl GarbageCollectedTestWithHeap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestSupportingAllocationOnly::construct(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) =
            &raw const GARBAGE_COLLECTED_TEST_WITH_HEAP_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestSupportingAllocationOnly::destroy(this as *mut TestSupportingAllocationOnly);
    }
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
        type_info: std::ptr::null(),
        slots: GarbageCollectedTestWithHeapVtable {
            destroy: GarbageCollectedTestWithHeap::destroy,
            delete: |p0| unsafe {
                GarbageCollectedTestWithHeap::destroy(p0);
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
pub struct GarbageCollectedTestGarbageCollectedTraitTest {
    pub base: Test,
}

impl GarbageCollectedTestGarbageCollectedTraitTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestGarbageCollectedTraitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GarbageCollectedTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                48,
            ),
            UniquePtrGarbageCollectedTestGarbageCollectedTraitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestGarbageCollectedTraitTest>>(TestFactoryImplVtable::<GarbageCollectedTestGarbageCollectedTraitTest>::new_garbage_collected_test_garbage_collected_trait_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestGarbageCollectedTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_TRAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestGarbageCollectedTraitTestVtable {
        destroy: GarbageCollectedTestGarbageCollectedTraitTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestGarbageCollectedTraitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestGarbageCollectedTraitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestGarbageCollectedMixinTraitTest {
    pub base: Test,
}

impl GarbageCollectedTestGarbageCollectedMixinTraitTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_MIXIN_TRAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_garbage_collected_mixin_trait_test_test_info() {
    *GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_MIXIN_TRAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestGarbageCollectedMixinTraitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GarbageCollectedMixinTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrGarbageCollectedTestGarbageCollectedMixinTraitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestGarbageCollectedMixinTraitTest>>(TestFactoryImplVtable::<GarbageCollectedTestGarbageCollectedMixinTraitTest>::new_garbage_collected_test_garbage_collected_mixin_trait_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestGarbageCollectedMixinTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_MIXIN_TRAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestGarbageCollectedMixinTraitTestVtable {
        destroy: GarbageCollectedTestGarbageCollectedMixinTraitTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestGarbageCollectedMixinTraitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestGarbageCollectedMixinTraitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestGarbageCollectedOrMixinTraitTest {
    pub base: Test,
}

impl GarbageCollectedTestGarbageCollectedOrMixinTraitTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_OR_MIXIN_TRAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_garbage_collected_or_mixin_trait_test_test_info() {
    *GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_OR_MIXIN_TRAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestGarbageCollectedOrMixinTraitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GarbageCollectedOrMixinTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                68,
            ),
            UniquePtrGarbageCollectedTestGarbageCollectedOrMixinTraitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestGarbageCollectedOrMixinTraitTest>>(TestFactoryImplVtable::<GarbageCollectedTestGarbageCollectedOrMixinTraitTest>::new_garbage_collected_test_garbage_collected_or_mixin_trait_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestGarbageCollectedOrMixinTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_OR_MIXIN_TRAIT_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestGarbageCollectedOrMixinTraitTestVtable {
        destroy: GarbageCollectedTestGarbageCollectedOrMixinTraitTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestGarbageCollectedOrMixinTraitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestGarbageCollectedOrMixinTraitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestGarbageCollectedWithMixinTraitTest {
    pub base: Test,
}

impl GarbageCollectedTestGarbageCollectedWithMixinTraitTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_WITH_MIXIN_TRAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_garbage_collected_with_mixin_trait_test_test_info() {
    *GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_WITH_MIXIN_TRAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestGarbageCollectedWithMixinTraitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GarbageCollectedWithMixinTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrGarbageCollectedTestGarbageCollectedWithMixinTraitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestGarbageCollectedWithMixinTraitTest>>(TestFactoryImplVtable::<GarbageCollectedTestGarbageCollectedWithMixinTraitTest>::new_garbage_collected_test_garbage_collected_with_mixin_trait_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestGarbageCollectedWithMixinTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GARBAGE_COLLECTED_TEST_GARBAGE_COLLECTED_WITH_MIXIN_TRAIT_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestGarbageCollectedWithMixinTraitTestVtable {
        destroy: GarbageCollectedTestGarbageCollectedWithMixinTraitTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestGarbageCollectedWithMixinTraitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestGarbageCollectedWithMixinTraitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestCompleteTypeTraitTest {
    pub base: Test,
}

impl GarbageCollectedTestCompleteTypeTraitTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static GARBAGE_COLLECTED_TEST_COMPLETE_TYPE_TRAIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_complete_type_trait_test_test_info() {
    *GARBAGE_COLLECTED_TEST_COMPLETE_TYPE_TRAIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestCompleteTypeTraitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GarbageCollectedTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompleteTypeTrait".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrGarbageCollectedTestCompleteTypeTraitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestCompleteTypeTraitTest>>(TestFactoryImplVtable::<GarbageCollectedTestCompleteTypeTraitTest>::new_garbage_collected_test_complete_type_trait_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestCompleteTypeTraitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GARBAGE_COLLECTED_TEST_COMPLETE_TYPE_TRAIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestCompleteTypeTraitTestVtable {
        destroy: GarbageCollectedTestCompleteTypeTraitTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestCompleteTypeTraitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestCompleteTypeTraitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest {
    pub base: GarbageCollectedTestWithHeap,
}

impl GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest {
    pub unsafe fn test_body(this: *mut Self) {
        let gced = make_garbage_collected::<
            GCed,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCed, { CanContainMixins::No as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let gced_with_mixin = make_garbage_collected::<
            GCedWithMixin,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<GCedWithMixin, { CanContainMixins::Yes as i32 }>,
            0,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        let base_object_payload =
            TraceTraitBase::<Mixin>::get_trace_descriptor_void(gced_with_mixin as *const rt::c_void)
                .base_object_payload;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut GCedWithMixin, *const rt::c_void>(
                &raw mut gtest_ar,
                c"gced_with_mixin".as_ptr(),
                c"base_object_payload".as_ptr(),
                &raw const gced_with_mixin,
                &raw const base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_void(
                &raw mut gtest_ar,
                c"gced".as_ptr(),
                c"base_object_payload".as_ptr(),
                &raw const gced,
                &raw const base_object_payload,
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
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GET_OBJECT_START_RETURNS_CURRENT_ADDRESS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_get_object_start_returns_current_address_test_test_info() {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_GET_OBJECT_START_RETURNS_CURRENT_ADDRESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"GarbageCollectedTestWithHeap".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"GetObjectStartReturnsCurrentAddress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            get_type_id_garbage_collected_test_with_heap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrGarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest>>(TestFactoryImplVtable::<GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest>::new_garbage_collected_test_with_heap_get_object_start_returns_current_address_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GarbageCollectedTestWithHeap::construct(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GARBAGE_COLLECTED_TEST_WITH_HEAP_GET_OBJECT_START_RETURNS_CURRENT_ADDRESS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GarbageCollectedTestWithHeap::destroy(this as *mut GarbageCollectedTestWithHeap);
    }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTestVtable {
        destroy: GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestWithHeapGetObjectStartReturnsCurrentAddressTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithPostConstructionCallback {
    pub base: GCed,
}

impl GCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCed::new() };
        this.base.vptr = &raw const G_CED_WITH_POST_CONSTRUCTION_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
        *CB_CALLCOUNT.p() = 0;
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
    type_info: std::ptr::null(),
    slots: GCedWithPostConstructionCallbackVtable { trace: |p0, p1| unsafe { GCed::trace(p0 as *const GCed, p1) } },
},));

impl New for GCedWithPostConstructionCallback {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithPostConstructionCallback::new() }
}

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
        *MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p() = 0;
        this
    }
}

pub static MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT: rt::Global<usize> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithPostConstructionCallback {
    pub base: GCed,
}

impl GCedWithMixinWithPostConstructionCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: GCed::new() };
        _ = MixinWithPostConstructionCallback::new();
        this.base.vptr =
            &raw const G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl New for GCedWithMixinWithPostConstructionCallback {
    #[inline(always)]
    unsafe fn new() -> Self { GCedWithMixinWithPostConstructionCallback::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinWithPostConstructionCallbackVtable {
    pub trace: unsafe fn(*const GCedWithMixinWithPostConstructionCallback, *mut Visitor),
}

pub static G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_VTABLE: rt::Const<(
    rt::VTable<GCedWithMixinWithPostConstructionCallbackVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixinWithPostConstructionCallbackVtable {
        trace: |p0, p1| unsafe { GCed::trace(p0 as *const GCed, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostConstructionCallbackTraitGCedWithPostConstructionCallback {
    pub _empty: u8,
}

impl PostConstructionCallbackTraitGCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn call(object: *mut GCedWithPostConstructionCallback) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_in_construction::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        object as *mut rt::c_void
                    ))),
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
                            __data: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internal::HeapObjectHeader::FromObject(object).IsInConstruction()".as_ptr(),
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
        *CB_CALLCOUNT.p() = (*CB_CALLCOUNT.p()).wrapping_add(1);
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(object: *mut T);
}

impl Call<GCedWithPostConstructionCallback> for PostConstructionCallbackTraitGCedWithPostConstructionCallback {
    #[inline(always)]
    unsafe fn call(object: *mut GCedWithPostConstructionCallback) {
        PostConstructionCallbackTraitGCedWithPostConstructionCallback::call(object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback {
    pub _empty: u8,
}

impl PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback {
    /// The parameter could just be T*.
    #[inline]
    pub unsafe fn call(object: *mut GCedWithMixinWithPostConstructionCallback) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_in_construction::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        object as *mut rt::c_void
                    ))),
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
                            __data: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        151,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internal::HeapObjectHeader::FromObject(object).IsInConstruction()".as_ptr(),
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
        *MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p() =
            (*MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl Call<GCedWithMixinWithPostConstructionCallback>
    for PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback
{
    #[inline(always)]
    unsafe fn call(object: *mut GCedWithMixinWithPostConstructionCallback) {
        PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback::call(object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapPostConstructionCallbackTest {
    pub base: GarbageCollectedTestWithHeap,
}

impl GarbageCollectedTestWithHeapPostConstructionCallbackTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithPostConstructionCallback::cb_callcount".as_ptr(),
                &0,
                CB_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        make_garbage_collected_allocation_handle_6::<
            GCedWithPostConstructionCallback,
            PostConstructionCallbackTraitGCedWithPostConstructionCallback,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithPostConstructionCallback::cb_callcount".as_ptr(),
                &1,
                CB_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_post_construction_callback_test_test_info() {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestWithHeapPostConstructionCallbackTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"GarbageCollectedTestWithHeap".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"PostConstructionCallback".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_garbage_collected_test_with_heap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrGarbageCollectedTestWithHeapPostConstructionCallbackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestWithHeapPostConstructionCallbackTest>>(TestFactoryImplVtable::<GarbageCollectedTestWithHeapPostConstructionCallbackTest>::new_garbage_collected_test_with_heap_post_construction_callback_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeapPostConstructionCallbackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GarbageCollectedTestWithHeap::construct(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GarbageCollectedTestWithHeap::destroy(this as *mut GarbageCollectedTestWithHeap);
    }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeapPostConstructionCallbackTestVtable {
        destroy: GarbageCollectedTestWithHeapPostConstructionCallbackTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeapPostConstructionCallbackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestWithHeapPostConstructionCallbackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest {
    pub base: GarbageCollectedTestWithHeap,
}

impl GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"MixinWithPostConstructionCallback::cb_callcount".as_ptr(),
                &0,
                MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        make_garbage_collected_allocation_handle_6::<
            GCedWithMixinWithPostConstructionCallback,
            PostConstructionCallbackTraitGCedWithMixinWithPostConstructionCallback,
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"MixinWithPostConstructionCallback::cb_callcount".as_ptr(),
                &1,
                MIXIN_WITH_POST_CONSTRUCTION_CALLBACK_CB_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_FOR_MIXIN_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_post_construction_callback_for_mixin_test_test_info() {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_FOR_MIXIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"GarbageCollectedTestWithHeap".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"PostConstructionCallbackForMixin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            get_type_id_garbage_collected_test_with_heap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                164,
            ),
            UniquePtrGarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest>>(TestFactoryImplVtable::<GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest>::new_garbage_collected_test_with_heap_post_construction_callback_for_mixin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GarbageCollectedTestWithHeap::construct(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GARBAGE_COLLECTED_TEST_WITH_HEAP_POST_CONSTRUCTION_CALLBACK_FOR_MIXIN_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GarbageCollectedTestWithHeap::destroy(this as *mut GarbageCollectedTestWithHeap);
    }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTestVtable {
        destroy: GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestWithHeapPostConstructionCallbackForMixinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_dummy_value() -> i32 {
    if GET_DUMMY_VALUE_MUTEX_GUARD.begin() {
        Mutex::construct(GET_DUMMY_VALUE_MUTEX.p());
        rt::at_exit!(GET_DUMMY_VALUE_MUTEX.p());
        GET_DUMMY_VALUE_MUTEX_GUARD.end();
    }
    // Global lock access to avoid reordering.
    let _guard = rt::scoped(LockGuard::<Mutex>::new(GET_DUMMY_VALUE_MUTEX.p()));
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).in_construction_before_initializer_list =
            HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(
                this as *mut rt::c_void,
            ));
        (*this).unused_int = get_dummy_value();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*this).in_construction_before_initializer_list),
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
                            __data: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        188,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"in_construction_before_initializer_list_".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_in_construction::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        this as *mut rt::c_void
                    ))),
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
                            __data: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(this).IsInConstruction()".as_ptr(),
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

impl Construct for CheckObjectInConstructionBeforeInitializerList {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CheckObjectInConstructionBeforeInitializerList::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckMixinInConstructionBeforeInitializerList {
    pub base: GarbageCollectedMixin,
    pub in_construction_before_initializer_list: bool,
    pub unused_int: i32,
}

impl CheckMixinInConstructionBeforeInitializerList {
    #[inline]
    pub unsafe fn construct(this: *mut Self, payload_start: *mut rt::c_void) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr =
            &raw const CHECK_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE.0.0.slots as *const rt::Table;
        (*this).in_construction_before_initializer_list = HeapObjectHeader::is_in_construction::<
            { AccessMode::NonAtomic as u8 },
        >(HeapObjectHeader::from_object(payload_start));
        (*this).unused_int = get_dummy_value();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool((*this).in_construction_before_initializer_list),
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
                            __data: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        206,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"in_construction_before_initializer_list_".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(HeapObjectHeader::is_in_construction::<
                        { AccessMode::NonAtomic as u8 },
                    >(HeapObjectHeader::from_object(
                        payload_start
                    ))),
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
                            __data: c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        207,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"HeapObjectHeader::FromObject(payload_start).IsInConstruction()".as_ptr(),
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

    #[inline]
    pub unsafe fn trace(this: *const Self, p1: *mut Visitor) {}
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
    type_info: std::ptr::null(),
    slots: CheckMixinInConstructionBeforeInitializerListVtable {
        trace: CheckMixinInConstructionBeforeInitializerList::trace,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinForcingVTable {
    pub vptr: *const rt::Table,
}

impl UnmanagedMixinForcingVTable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const UNMANAGED_MIXIN_FORCING_V_TABLE_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn force_v_table(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedMixinForcingVTableVtable {
    pub force_v_table: unsafe fn(*mut UnmanagedMixinForcingVTable),
}

pub static UNMANAGED_MIXIN_FORCING_V_TABLE_VTABLE: rt::Const<(rt::VTable<UnmanagedMixinForcingVTableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedMixinForcingVTableVtable { force_v_table: UnmanagedMixinForcingVTable::force_v_table },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckGCedWithMixinInConstructionBeforeInitializerList {
    pub base_unmanaged_mixin_forcing_v_table: UnmanagedMixinForcingVTable,
    pub base_check_mixin_in_construction_before_initializer_list: CheckMixinInConstructionBeforeInitializerList,
}

impl CheckGCedWithMixinInConstructionBeforeInitializerList {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut UnmanagedMixinForcingVTable) = UnmanagedMixinForcingVTable::new();
        (*this).base_unmanaged_mixin_forcing_v_table.vptr =
            &raw const CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_check_mixin_in_construction_before_initializer_list.base.vptr =
            &raw const CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE.0.1.slots
                as *const rt::Table;
        CheckMixinInConstructionBeforeInitializerList::construct(
            &raw mut (*this).base_check_mixin_in_construction_before_initializer_list,
            this as *mut rt::c_void,
        );
        (*this).base_unmanaged_mixin_forcing_v_table.vptr =
            &raw const CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).base_check_mixin_in_construction_before_initializer_list.base.vptr =
            &raw const CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST_VTABLE.0.1.slots
                as *const rt::Table;
        // Ensure that compiler indeed generated an inner object.
        let _cmp = cmp_ne_impl_check_g_ced_with_mixin_in_construction_before_initializer_list(
            this,
            &raw mut (*this).base_check_mixin_in_construction_before_initializer_list as *mut rt::c_void,
        );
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
        type_info: std::ptr::null(),
        slots: CheckGCedWithMixinInConstructionBeforeInitializerListVtable {
            force_v_table: |p0| unsafe {
                UnmanagedMixinForcingVTable::force_v_table(p0 as *mut UnmanagedMixinForcingVTable)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            CheckGCedWithMixinInConstructionBeforeInitializerList,
            base_check_mixin_in_construction_before_initializer_list
        ) as isize),
        type_info: std::ptr::null(),
        slots: CheckMixinInConstructionBeforeInitializerListVtable {
            trace: |p0, p1| unsafe { CheckMixinInConstructionBeforeInitializerList::trace(p0, p1) },
        },
    },
));

impl Construct for CheckGCedWithMixinInConstructionBeforeInitializerList {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CheckGCedWithMixinInConstructionBeforeInitializerList::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest {
    pub base: GarbageCollectedTestWithHeap,
}

impl GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_allocation_handle_2::<
            CheckObjectInConstructionBeforeInitializerList,
            { CanContainMixins::No as i32 },
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_IN_CONSTRUCTION_DURING_CTOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_garbage_collected_in_construction_during_ctor_test_test_info() {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_IN_CONSTRUCTION_DURING_CTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"GarbageCollectedTestWithHeap".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"GarbageCollectedInConstructionDuringCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            get_type_id_garbage_collected_test_with_heap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                240,
            ),
            UniquePtrGarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest>>(TestFactoryImplVtable::<GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest>::new_garbage_collected_test_with_heap_garbage_collected_in_construction_during_ctor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GarbageCollectedTestWithHeap::construct(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_IN_CONSTRUCTION_DURING_CTOR_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GarbageCollectedTestWithHeap::destroy(this as *mut GarbageCollectedTestWithHeap);
    }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTestVtable {
        destroy: GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestWithHeapGarbageCollectedInConstructionDuringCtorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest {
    pub base: GarbageCollectedTestWithHeap,
}

impl GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_allocation_handle_2::<
            CheckGCedWithMixinInConstructionBeforeInitializerList,
            { CanContainMixins::Yes as i32 },
        >(TestWithHeap::get_allocation_handle(&raw const (*this).base.base.base));
    }
}

pub static GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_MIXIN_IN_CONSTRUCTION_DURING_CTOR_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_garbage_collected_test_with_heap_garbage_collected_mixin_in_construction_during_ctor_test_test_info()
 {
    *GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_MIXIN_IN_CONSTRUCTION_DURING_CTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"GarbageCollectedTestWithHeap".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"GarbageCollectedMixinInConstructionDuringCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            get_type_id_garbage_collected_test_with_heap(),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                246,
            ),
            SuiteApiResolver::<GarbageCollectedTestWithHeap>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/garbage-collected-unittest.cc".as_ptr(),
                246,
            ),
            UniquePtrGarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest,
                    >::new_garbage_collected_test_with_heap_garbage_collected_mixin_in_construction_during_ctor_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GarbageCollectedTestWithHeap::construct(this as *mut GarbageCollectedTestWithHeap);
        *(this as *mut *const rt::Table) =
            &raw const GARBAGE_COLLECTED_TEST_WITH_HEAP_GARBAGE_COLLECTED_MIXIN_IN_CONSTRUCTION_DURING_CTOR_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        GarbageCollectedTestWithHeap::destroy(this as *mut GarbageCollectedTestWithHeap);
    }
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
    type_info: std::ptr::null(),
    slots: GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTestVtable {
        destroy: GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest::destroy,
        delete: |p0| unsafe {
            GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GarbageCollectedTestWithHeapGarbageCollectedMixinInConstructionDuringCtorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
