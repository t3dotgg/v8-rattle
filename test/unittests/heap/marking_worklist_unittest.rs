// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-worklist-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrMarkingWorklistTestContextWorklistCrossTaskTest, UniquePtrMarkingWorklistTestContextWorklistsEmptyTest,
    UniquePtrMarkingWorklistTestContextWorklistsPushPopTest, UniquePtrMarkingWorklistTestMergeOnHoldTest,
    UniquePtrMarkingWorklistTestPushPopOnHoldTest, UniquePtrMarkingWorklistTestPushPopTest,
    UniquePtrMarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest, allocator, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::roots::roots::RootIndex;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestPushPopTest {
    pub base: TestWithContext,
}

rt::derives!(MarkingWorklistTestPushPopTest, base: TestWithContext);

impl MarkingWorklistTestPushPopTest {
    pub unsafe fn test_body(&self) {
        rt::object!(holder = MarkingWorklists::construct());
        rt::object!(worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null())));
        let pushed_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            TestWithIsolate::i_isolate(self)
                .roots_table()
                .slot(RootIndex::FIRST_STRONG_ROOT)
                .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithIsolate::i_isolate(self))),
        );
        worklists.push(pushed_object);
        let mut popped_object = TaggedHeapObject::new();
        expect_true!(
            worklists.pop(popped_object.p()),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worklists.Pop(&popped_object)",
            31
        );
        expect_eq_2!(
            popped_object.p(),
            pushed_object.p(),
            TaggedHeapObject,
            TaggedHeapObject,
            c"popped_object",
            c"pushed_object",
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            32
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MarkingWorklistTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"PushPop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    21,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".p(),
                21,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".p(),
                21,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMarkingWorklistTestPushPopTest>(
                    TestFactoryImpl::<MarkingWorklistTestPushPopTest>::new_marking_worklist_test_push_pop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MarkingWorklistTestPushPopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_WORKLIST_TEST_PUSH_POP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestPushPopTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestPushPopTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestPushPopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_PUSH_POP_TEST_VTABLE: rt::Const<(rt::VTable<MarkingWorklistTestPushPopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkingWorklistTestPushPopTestVtable {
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
pub struct MarkingWorklistTestPushPopOnHoldTest {
    pub base: TestWithContext,
}

rt::derives!(MarkingWorklistTestPushPopOnHoldTest, base: TestWithContext);

impl MarkingWorklistTestPushPopOnHoldTest {
    pub unsafe fn test_body(&self) {
        rt::object!(holder = MarkingWorklists::construct());
        rt::object!(worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null())));
        let pushed_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            TestWithIsolate::i_isolate(self)
                .roots_table()
                .slot(RootIndex::FIRST_STRONG_ROOT)
                .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithIsolate::i_isolate(self))),
        );
        worklists.push_on_hold(pushed_object);
        let mut popped_object = TaggedHeapObject::new();
        expect_true!(
            worklists.pop_on_hold(popped_object.p()),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worklists.PopOnHold(&popped_object)",
            45
        );
        expect_eq_2!(
            popped_object.p(),
            pushed_object.p(),
            TaggedHeapObject,
            TaggedHeapObject,
            c"popped_object",
            c"pushed_object",
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            46
        );
    }
}

pub static MARKING_WORKLIST_TEST_PUSH_POP_ON_HOLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_push_pop_on_hold_test_test_info() {
    *MARKING_WORKLIST_TEST_PUSH_POP_ON_HOLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingWorklistTest".p(), rt::zeroed!(allocator<i8>))).0), c"PushPopOnHold".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 35)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 35), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 35), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingWorklistTestPushPopOnHoldTest>(TestFactoryImpl::<MarkingWorklistTestPushPopOnHoldTest>::new_marking_worklist_test_push_pop_on_hold_test())).0).release().cast())
    };
}

impl MarkingWorklistTestPushPopOnHoldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_WORKLIST_TEST_PUSH_POP_ON_HOLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestPushPopOnHoldTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestPushPopOnHoldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_PUSH_POP_ON_HOLD_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestPushPopOnHoldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingWorklistTestPushPopOnHoldTestVtable {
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
pub struct MarkingWorklistTestMergeOnHoldTest {
    pub base: TestWithContext,
}

rt::derives!(MarkingWorklistTestMergeOnHoldTest, base: TestWithContext);

impl MarkingWorklistTestMergeOnHoldTest {
    pub unsafe fn test_body(&self) {
        rt::object!(holder = MarkingWorklists::construct());
        rt::object!(
            main_worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null()))
        );
        rt::object!(
            worker_worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null()))
        );
        let pushed_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            TestWithIsolate::i_isolate(self)
                .roots_table()
                .slot(RootIndex::FIRST_STRONG_ROOT)
                .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithIsolate::i_isolate(self))),
        );
        worker_worklists.push_on_hold(pushed_object);
        worker_worklists.publish();
        main_worklists.merge_on_hold();
        let mut popped_object = TaggedHeapObject::new();
        expect_true!(
            main_worklists.pop(popped_object.p()),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"main_worklists.Pop(&popped_object)",
            62
        );
        expect_eq_2!(
            popped_object.p(),
            pushed_object.p(),
            TaggedHeapObject,
            TaggedHeapObject,
            c"popped_object",
            c"pushed_object",
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            63
        );
    }
}

pub static MARKING_WORKLIST_TEST_MERGE_ON_HOLD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_merge_on_hold_test_test_info() {
    *MARKING_WORKLIST_TEST_MERGE_ON_HOLD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MarkingWorklistTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MergeOnHold".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-worklist-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    49,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".p(),
                49,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-worklist-unittest.cc".p(),
                49,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMarkingWorklistTestMergeOnHoldTest>(
                    TestFactoryImpl::<MarkingWorklistTestMergeOnHoldTest>::new_marking_worklist_test_merge_on_hold_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MarkingWorklistTestMergeOnHoldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MARKING_WORKLIST_TEST_MERGE_ON_HOLD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestMergeOnHoldTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestMergeOnHoldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_MERGE_ON_HOLD_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestMergeOnHoldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingWorklistTestMergeOnHoldTestVtable {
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
pub struct MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest {
    pub base: TestWithContext,
}

rt::derives!(MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest, base: TestWithContext);

impl MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(holder = MarkingWorklists::construct());
        rt::object!(
            main_worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null()))
        );
        rt::object!(
            worker_worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null()))
        );
        let pushed_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            TestWithIsolate::i_isolate(self)
                .roots_table()
                .slot(RootIndex::FIRST_STRONG_ROOT)
                .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithIsolate::i_isolate(self))),
        );
        main_worklists.push(pushed_object);
        main_worklists.share_work();
        let mut popped_object = TaggedHeapObject::new();
        expect_true!(
            worker_worklists.pop(popped_object.p()),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worker_worklists.Pop(&popped_object)",
            78
        );
        expect_eq_2!(
            popped_object.p(),
            pushed_object.p(),
            TaggedHeapObject,
            TaggedHeapObject,
            c"popped_object",
            c"pushed_object",
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            79
        );
    }
}

pub static MARKING_WORKLIST_TEST_SHARE_WORK_IF_GLOBAL_POOL_IS_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_share_work_if_global_pool_is_empty_test_test_info() {
    *MARKING_WORKLIST_TEST_SHARE_WORK_IF_GLOBAL_POOL_IS_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingWorklistTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShareWorkIfGlobalPoolIsEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 66), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest>(TestFactoryImpl::<MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest>::new_marking_worklist_test_share_work_if_global_pool_is_empty_test())).0).release().cast())
    };
}

impl MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_WORKLIST_TEST_SHARE_WORK_IF_GLOBAL_POOL_IS_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest),
    pub setup:
        unsafe fn(*mut MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_SHARE_WORK_IF_GLOBAL_POOL_IS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingWorklistTestShareWorkIfGlobalPoolIsEmptyTestVtable {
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
pub struct MarkingWorklistTestContextWorklistsPushPopTest {
    pub base: TestWithContext,
}

rt::derives!(MarkingWorklistTestContextWorklistsPushPopTest, base: TestWithContext);

impl MarkingWorklistTestContextWorklistsPushPopTest {
    pub unsafe fn test_body(&self) {
        let context: usize = 0xabcdef;
        rt::object!(holder = MarkingWorklists::construct());
        holder.create_context_worklists(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[context]))).0,
        ));
        rt::object!(worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null())));
        let pushed_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            TestWithIsolate::i_isolate(self)
                .roots_table()
                .slot(RootIndex::FIRST_STRONG_ROOT)
                .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithIsolate::i_isolate(self))),
        );
        worklists.switch_to_context(context);
        worklists.push(pushed_object);
        worklists.switch_to_shared_for_testing();
        let mut popped_object = TaggedHeapObject::new();
        expect_true!(
            worklists.pop(popped_object.p()),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worklists.Pop(&popped_object)",
            96
        );
        expect_eq!(
            popped_object.p(),
            pushed_object.p(),
            TaggedHeapObject,
            TaggedHeapObject,
            c"popped_object",
            c"pushed_object",
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            97
        );
        holder.release_context_worklists();
    }
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_PUSH_POP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_context_worklists_push_pop_test_test_info() {
    *MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_PUSH_POP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingWorklistTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContextWorklistsPushPop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 82), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingWorklistTestContextWorklistsPushPopTest>(TestFactoryImpl::<MarkingWorklistTestContextWorklistsPushPopTest>::new_marking_worklist_test_context_worklists_push_pop_test())).0).release().cast())
    };
}

impl MarkingWorklistTestContextWorklistsPushPopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_PUSH_POP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistsPushPopTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestContextWorklistsPushPopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_PUSH_POP_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestContextWorklistsPushPopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingWorklistTestContextWorklistsPushPopTestVtable {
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
pub struct MarkingWorklistTestContextWorklistsEmptyTest {
    pub base: TestWithContext,
}

rt::derives!(MarkingWorklistTestContextWorklistsEmptyTest, base: TestWithContext);

impl MarkingWorklistTestContextWorklistsEmptyTest {
    pub unsafe fn test_body(&self) {
        let context: usize = 0xabcdef;
        rt::object!(holder = MarkingWorklists::construct());
        holder.create_context_worklists(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[context]))).0,
        ));
        rt::object!(worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null())));
        let pushed_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            TestWithIsolate::i_isolate(self)
                .roots_table()
                .slot(RootIndex::FIRST_STRONG_ROOT)
                .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithIsolate::i_isolate(self))),
        );
        worklists.switch_to_context(context);
        worklists.push(pushed_object);
        expect_false!(
            worklists.is_empty(),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worklists.IsEmpty()",
            113
        );
        worklists.switch_to_shared_for_testing();
        expect_false!(
            worklists.is_empty(),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worklists.IsEmpty()",
            115
        );
        let mut popped_object = TaggedHeapObject::new();
        expect_true!(
            worklists.pop(popped_object.p()),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worklists.Pop(&popped_object)",
            117
        );
        expect_eq!(
            popped_object.p(),
            pushed_object.p(),
            TaggedHeapObject,
            TaggedHeapObject,
            c"popped_object",
            c"pushed_object",
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            118
        );
        expect_true!(
            worklists.is_empty(),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worklists.IsEmpty()",
            119
        );
        holder.release_context_worklists();
    }
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_context_worklists_empty_test_test_info() {
    *MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingWorklistTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContextWorklistsEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 101), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingWorklistTestContextWorklistsEmptyTest>(TestFactoryImpl::<MarkingWorklistTestContextWorklistsEmptyTest>::new_marking_worklist_test_context_worklists_empty_test())).0).release().cast())
    };
}

impl MarkingWorklistTestContextWorklistsEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistsEmptyTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestContextWorklistsEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLISTS_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestContextWorklistsEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingWorklistTestContextWorklistsEmptyTestVtable {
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
pub struct MarkingWorklistTestContextWorklistCrossTaskTest {
    pub base: TestWithContext,
}

rt::derives!(MarkingWorklistTestContextWorklistCrossTaskTest, base: TestWithContext);

impl MarkingWorklistTestContextWorklistCrossTaskTest {
    pub unsafe fn test_body(&self) {
        let context1: usize = 0x1abcdef;
        let context2: usize = 0x2abcdef;
        rt::object!(holder = MarkingWorklists::construct());
        holder.create_context_worklists(Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[context1, context2]))).0,
        ));
        rt::object!(
            main_worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null()))
        );
        rt::object!(
            worker_worklists = MarkingWorklistsLocal::construct(holder, unique_ptr::from_ptrrtcvoid(Ptr::null()))
        );
        let pushed_object = cast::<HeapObject, Object, _, TaggedHeapObject>(
            TestWithIsolate::i_isolate(self)
                .roots_table()
                .slot(RootIndex::FIRST_STRONG_ROOT)
                .load_with_cage_base(PtrComprCageBase::from_isolate(TestWithIsolate::i_isolate(self))),
        );
        main_worklists.switch_to_context(context1);
        main_worklists.push(pushed_object);
        main_worklists.share_work();
        worker_worklists.switch_to_context(context2);
        let mut popped_object = TaggedHeapObject::new();
        expect_true!(
            worker_worklists.pop(popped_object.p()),
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            c"worker_worklists.Pop(&popped_object)",
            140
        );
        expect_eq!(
            popped_object.p(),
            pushed_object.p(),
            TaggedHeapObject,
            TaggedHeapObject,
            c"popped_object",
            c"pushed_object",
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            141
        );
        expect_eq!(
            context1.p(),
            Ptr::to(&mut worker_worklists.context()),
            usize,
            usize,
            c"context1",
            c"worker_worklists.Context()",
            c"../../test/unittests/heap/marking-worklist-unittest.cc",
            142
        );
        holder.release_context_worklists();
    }
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLIST_CROSS_TASK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_marking_worklist_test_context_worklist_cross_task_test_test_info() {
    *MARKING_WORKLIST_TEST_CONTEXT_WORKLIST_CROSS_TASK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MarkingWorklistTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContextWorklistCrossTask".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 123), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-worklist-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMarkingWorklistTestContextWorklistCrossTaskTest>(TestFactoryImpl::<MarkingWorklistTestContextWorklistCrossTaskTest>::new_marking_worklist_test_context_worklist_cross_task_test())).0).release().cast())
    };
}

impl MarkingWorklistTestContextWorklistCrossTaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MARKING_WORKLIST_TEST_CONTEXT_WORKLIST_CROSS_TASK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingWorklistTestContextWorklistCrossTaskTestVtable {
    pub destroy: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub delete: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub set_up: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub tear_down: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub test_body: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest),
    pub setup: unsafe fn(*mut MarkingWorklistTestContextWorklistCrossTaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MARKING_WORKLIST_TEST_CONTEXT_WORKLIST_CROSS_TASK_TEST_VTABLE: rt::Const<(
    rt::VTable<MarkingWorklistTestContextWorklistCrossTaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MarkingWorklistTestContextWorklistCrossTaskTestVtable {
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
