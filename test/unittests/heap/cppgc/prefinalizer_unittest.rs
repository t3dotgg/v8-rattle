// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/prefinalizer-unittest.cc

use crate::include::cppgc::allocation::{
    CanContainMixins, make_garbage_collected_4, make_garbage_collected_allocation_handle_2,
};
use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMemberLinkedNode;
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
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_2, v8_fatal};
use crate::src::d8::d8_console;
use crate::src::execution::microtask_queue::Construct;
use crate::test_::unittests::copies::include::cppgc::allocation::make_garbage_collected_linked_node;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_162_VALUE, SOURCE_LOCATION_IMPL_421_VALUE, SOURCE_LOCATION_IMPL_474_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_prefinalizer_test;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTest {
    pub base: TestWithHeap,
}

impl PrefinalizerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeap::construct(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const PREFINALIZER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeap::destroy(this as *mut TestWithHeap); }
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
    type_info: std::ptr::null(),
    slots: PrefinalizerTestVtable {
        destroy: PrefinalizerTest::destroy,
        delete: |p0| unsafe {
            PrefinalizerTest::destroy(p0);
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
pub struct GCed {
    pub _empty: u8,
}

impl GCed {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PrefinalizerRegistration::construct(
            this as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
    }
}

impl Construct for GCed {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCed::construct(this) }
}

impl GCed {
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive::<Self>(liveness_broker, self_) {
            return false;
        }
        Self::pre_finalizer(self_);
        true
    }

    #[inline]
    pub unsafe fn pre_finalizer(this: *mut Self) {
        *PREFINALIZER_CALLCOUNT.p() = (*PREFINALIZER_CALLCOUNT.p()).wrapping_add(1);
    }
}

pub static PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerCalledOnDeadObjectTest {
    pub base: PrefinalizerTest,
}

impl PrefinalizerTestPrefinalizerCalledOnDeadObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        *PREFINALIZER_CALLCOUNT.p() = 0;
        make_garbage_collected_allocation_handle_2::<GCed, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::prefinalizer_callcount".as_ptr(),
                &0,
                PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        39,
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
                c"1u".as_ptr(),
                c"GCed::prefinalizer_callcount".as_ptr(),
                &1,
                PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        41,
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
                c"1u".as_ptr(),
                c"GCed::prefinalizer_callcount".as_ptr(),
                &1,
                PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPrefinalizerTestPrefinalizerCalledOnDeadObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrefinalizerCalledOnDeadObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_prefinalizer_test(),
            SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrPrefinalizerTestPrefinalizerCalledOnDeadObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PrefinalizerTestPrefinalizerCalledOnDeadObjectTest>>(TestFactoryImplVtable::<PrefinalizerTestPrefinalizerCalledOnDeadObjectTest>::new_prefinalizer_test_prefinalizer_called_on_dead_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTestPrefinalizerCalledOnDeadObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PrefinalizerTest::construct(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrefinalizerTest::destroy(this as *mut PrefinalizerTest); }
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
    type_info: std::ptr::null(),
    slots: PrefinalizerTestPrefinalizerCalledOnDeadObjectTestVtable {
        destroy: PrefinalizerTestPrefinalizerCalledOnDeadObjectTest::destroy,
        delete: |p0| unsafe {
            PrefinalizerTestPrefinalizerCalledOnDeadObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PrefinalizerTestPrefinalizerCalledOnDeadObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest {
    pub base: PrefinalizerTest,
}

impl PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        *PREFINALIZER_CALLCOUNT.p() = 0;
        {
            rt::object!(
                object = BasicPersistent::<GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
                    make_garbage_collected_allocation_handle_2::<GCed, { CanContainMixins::No as i32 }>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_162_VALUE.p() })
                )
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::prefinalizer_callcount".as_ptr(),
                    &0,
                    PREFINALIZER_CALLCOUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            50,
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
                    c"0u".as_ptr(),
                    c"GCed::prefinalizer_callcount".as_ptr(),
                    &0,
                    PREFINALIZER_CALLCOUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::prefinalizer_callcount".as_ptr(),
                &1,
                PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_not_called_on_live_object_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrefinalizerNotCalledOnLiveObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_prefinalizer_test(),
            SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrPrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest>>(TestFactoryImplVtable::<PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest>::new_prefinalizer_test_prefinalizer_not_called_on_live_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PrefinalizerTest::construct(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrefinalizerTest::destroy(this as *mut PrefinalizerTest); }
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
    type_info: std::ptr::null(),
    slots: PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTestVtable {
        destroy: PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest::destroy,
        delete: |p0| unsafe {
            PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PrefinalizerTestPrefinalizerNotCalledOnLiveObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mixin {
    pub base: GarbageCollectedMixin,
}

impl Mixin {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr = &raw const MIXIN_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::construct(
            &raw mut (*this).base as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_mixin::<Self>(liveness_broker, self_) {
            return false;
        }
        Self::pre_finalizer(self_);
        true
    }

    #[inline]
    pub unsafe fn pre_finalizer(this: *mut Self) {
        *MIXIN_PREFINALIZER_CALLCOUNT.p() = (*MIXIN_PREFINALIZER_CALLCOUNT.p()).wrapping_add(1);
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

pub static MIXIN_PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixin {
    pub base: Mixin,
}

impl GCedWithMixin {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Mixin::construct(this as *mut Mixin);
        (*this).base.base.vptr = &raw const G_CED_WITH_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Construct for GCedWithMixin {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCedWithMixin::construct(this) }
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
pub struct PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest {
    pub base: PrefinalizerTest,
}

impl PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        *MIXIN_PREFINALIZER_CALLCOUNT.p() = 0;
        make_garbage_collected_allocation_handle_2::<GCedWithMixin, { CanContainMixins::Yes as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"Mixin::prefinalizer_callcount".as_ptr(),
                &0,
                MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        78,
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
                c"1u".as_ptr(),
                c"Mixin::prefinalizer_callcount".as_ptr(),
                &1,
                MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        80,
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
                c"1u".as_ptr(),
                c"Mixin::prefinalizer_callcount".as_ptr(),
                &1,
                MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_MIXIN_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_called_on_dead_mixin_object_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_MIXIN_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrefinalizerCalledOnDeadMixinObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            get_type_id_prefinalizer_test(),
            SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrPrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest>>(TestFactoryImplVtable::<PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest>::new_prefinalizer_test_prefinalizer_called_on_dead_mixin_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PrefinalizerTest::construct(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PREFINALIZER_TEST_PREFINALIZER_CALLED_ON_DEAD_MIXIN_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrefinalizerTest::destroy(this as *mut PrefinalizerTest); }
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
    type_info: std::ptr::null(),
    slots: PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTestVtable {
        destroy: PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest::destroy,
        delete: |p0| unsafe {
            PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PrefinalizerTestPrefinalizerCalledOnDeadMixinObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest {
    pub base: PrefinalizerTest,
}

impl PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        *MIXIN_PREFINALIZER_CALLCOUNT.p() = 0;
        {
            rt::object!(
                object = BasicPersistent::<GCedWithMixin, StrongPersistentPolicy>::construct_g_ced_with_mixin(
                    make_garbage_collected_allocation_handle_2::<GCedWithMixin, { CanContainMixins::Yes as i32 }>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base)
                    ),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_474_VALUE.p() })
                )
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"Mixin::prefinalizer_callcount".as_ptr(),
                    &0,
                    MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            90,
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
                    c"0u".as_ptr(),
                    c"Mixin::prefinalizer_callcount".as_ptr(),
                    &0,
                    MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            92,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"Mixin::prefinalizer_callcount".as_ptr(),
                &1,
                MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_MIXIN_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_not_called_on_live_mixin_object_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_MIXIN_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrefinalizerNotCalledOnLiveMixinObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            get_type_id_prefinalizer_test(),
            SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                85,
            ),
            UniquePtrPrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest>,
                >(TestFactoryImplVtable::<
                    PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest,
                >::new_prefinalizer_test_prefinalizer_not_called_on_live_mixin_object_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PrefinalizerTest::construct(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PREFINALIZER_TEST_PREFINALIZER_NOT_CALLED_ON_LIVE_MIXIN_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrefinalizerTest::destroy(this as *mut PrefinalizerTest); }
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
    type_info: std::ptr::null(),
    slots: PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTestVtable {
        destroy: PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest::destroy,
        delete: |p0| unsafe {
            PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PrefinalizerTestPrefinalizerNotCalledOnLiveMixinObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseMixin {
    pub base: GarbageCollectedMixin,
}

impl BaseMixin {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut GarbageCollectedMixin) = GarbageCollectedMixin::new();
        (*this).base.vptr = &raw const BASE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::construct(
            &raw mut (*this).base as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_base_mixin(liveness_broker, self_) {
            return false;
        }
        Self::pre_finalizer(self_);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseMixinVtable {
    pub trace: unsafe fn(*const BaseMixin, *mut Visitor),
}

pub static BASE_MIXIN_VTABLE: rt::Const<(rt::VTable<BaseMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseMixinVtable {
        trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

pub static BASE_MIXIN_PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InheritingMixin {
    pub base: BaseMixin,
    pub pad_8: [u8; 8],
}

impl InheritingMixin {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BaseMixin::construct(this as *mut BaseMixin);
        (*this).base.base.vptr = &raw const INHERITING_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::construct(
            (this as *mut u8).add(8) as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_inheriting_mixin(liveness_broker, self_) {
            return false;
        }
        Self::pre_finalizer(self_);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InheritingMixinVtable {
    pub trace: unsafe fn(*const InheritingMixin, *mut Visitor),
}

pub static INHERITING_MIXIN_VTABLE: rt::Const<(rt::VTable<InheritingMixinVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InheritingMixinVtable {
        trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

pub static INHERITING_MIXIN_PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixins {
    pub base: InheritingMixin,
}

impl GCedWithMixins {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InheritingMixin::construct(this as *mut InheritingMixin);
        *(this as *mut *const rt::Table) = &raw const G_CED_WITH_MIXINS_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::construct(
            (&raw mut (*this).base as *mut u8).add(9) as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
    }
}

impl Construct for GCedWithMixins {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCedWithMixins::construct(this) }
}

impl GCedWithMixins {
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_g_ced_with_mixins(liveness_broker, self_) {
            return false;
        }
        Self::pre_finalizer(self_);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedWithMixinsVtable {
    pub trace: unsafe fn(*const GCedWithMixins, *mut Visitor),
}

pub static G_CED_WITH_MIXINS_VTABLE: rt::Const<(rt::VTable<GCedWithMixinsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedWithMixinsVtable {
        trace: |p0, p1| unsafe { GarbageCollectedMixin::trace(p0 as *const GarbageCollectedMixin, p1) },
    },
},));

pub static G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT: rt::Global<usize> = rt::Global::new(0);

impl BaseMixin {
    pub unsafe fn pre_finalizer(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &1,
                G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        132,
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
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &1,
                INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        133,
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
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &0,
                BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *BASE_MIXIN_PREFINALIZER_CALLCOUNT.p() = (*BASE_MIXIN_PREFINALIZER_CALLCOUNT.p()).wrapping_add(1);
    }
}

impl InheritingMixin {
    pub unsafe fn pre_finalizer(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &1,
                G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        139,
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
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &0,
                INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        140,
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
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &0,
                BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p() = true as usize;
    }
}

impl GCedWithMixins {
    pub unsafe fn pre_finalizer(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &0,
                G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        146,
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
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &0,
                INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        147,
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
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &0,
                BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p() = true as usize;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerInvocationPreservesOrderTest {
    pub base: PrefinalizerTest,
}

impl PrefinalizerTestPrefinalizerInvocationPreservesOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        *BASE_MIXIN_PREFINALIZER_CALLCOUNT.p() = 0;
        *INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p() = 0;
        *G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p() = 0;
        make_garbage_collected_allocation_handle_2::<GCedWithMixins, { CanContainMixins::Yes as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &0,
                G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        159,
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
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &0,
                INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        160,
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
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &0,
                BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        161,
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
                c"1u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &1,
                G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        163,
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
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &1,
                INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        164,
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
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &1,
                BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        165,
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
                c"1u".as_ptr(),
                c"GCedWithMixins::prefinalizer_callcount".as_ptr(),
                &1,
                G_CED_WITH_MIXINS_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        167,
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
                c"InheritingMixin::prefinalizer_callcount".as_ptr(),
                &1,
                INHERITING_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        168,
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
                c"BaseMixin::prefinalizer_callcount".as_ptr(),
                &1,
                BASE_MIXIN_PREFINALIZER_CALLCOUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_INVOCATION_PRESERVES_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_invocation_preserves_order_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_INVOCATION_PRESERVES_ORDER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPrefinalizerTestPrefinalizerInvocationPreservesOrderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrefinalizerInvocationPreservesOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            get_type_id_prefinalizer_test(),
            SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                153,
            ),
            UniquePtrPrefinalizerTestPrefinalizerInvocationPreservesOrderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PrefinalizerTestPrefinalizerInvocationPreservesOrderTest>>(TestFactoryImplVtable::<PrefinalizerTestPrefinalizerInvocationPreservesOrderTest>::new_prefinalizer_test_prefinalizer_invocation_preserves_order_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTestPrefinalizerInvocationPreservesOrderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PrefinalizerTest::construct(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PREFINALIZER_TEST_PREFINALIZER_INVOCATION_PRESERVES_ORDER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrefinalizerTest::destroy(this as *mut PrefinalizerTest); }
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
    type_info: std::ptr::null(),
    slots: PrefinalizerTestPrefinalizerInvocationPreservesOrderTestVtable {
        destroy: PrefinalizerTestPrefinalizerInvocationPreservesOrderTest::destroy,
        delete: |p0| unsafe {
            PrefinalizerTestPrefinalizerInvocationPreservesOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PrefinalizerTestPrefinalizerInvocationPreservesOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkedNode {
    pub next: BasicMemberLinkedNode,
}

impl LinkedNode {
    #[inline]
    pub unsafe fn construct(this: *mut Self, next: *mut Self) {
        BasicMemberLinkedNode::construct(&raw mut (*this).next, next);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<Self>(visitor, &raw const (*this).next);
    }

    #[inline]
    pub unsafe fn next(this: *const Self) -> *mut Self {
        BasicMemberLinkedNode::to_linked_node_ptr(&raw const (*this).next)
    }

    #[inline]
    pub unsafe fn remove_next(this: *mut Self) {
        rt::check!(BasicMemberLinkedNode::to_bool(&raw const (*this).next), v8_fatal, c"next_");
        BasicMemberLinkedNode::assign(
            &raw mut (*this).next,
            &raw const (*BasicMemberLinkedNode::arrow(&raw const (*this).next)).next,
        );
    }
}

impl d8_console::Construct<*mut LinkedNode> for LinkedNode {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, next: *mut Self) { LinkedNode::construct(this, next) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatingPrefinalizer {
    pub parent_node: BasicMemberLinkedNode,
}

impl MutatingPrefinalizer {
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_mutating_prefinalizer(liveness_broker, self_) {
            return false;
        }
        Self::pre_finalizer(self_);
        true
    }

    #[inline]
    pub unsafe fn pre_finalizer(this: *mut Self) {
        // Pre-finalizers are generally used to mutate the object graph. The API
        // does not allow distinguishing between live and dead objects. It is
        // generally safe to re-write the dead *or* the live object graph. Adding
        // a dead object to the live graph must not happen.
        //
        // remove_next() must not trigger a write barrier. In the case all LinkedNode
        // objects die at the same time, the graph is mutated with a dead object.
        // This is only safe when the dead object is added to a dead subgraph.
        LinkedNode::remove_next(BasicMemberLinkedNode::arrow(&raw const (*this).parent_node));
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, parent: *mut LinkedNode) {
        PrefinalizerRegistration::construct(
            &raw mut (*this).parent_node as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
        BasicMemberLinkedNode::construct(&raw mut (*this).parent_node, parent);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<LinkedNode>(visitor, &raw const (*this).parent_node);
    }
}

impl d8_console::Construct<*mut LinkedNode> for MutatingPrefinalizer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, parent: *mut LinkedNode) { MutatingPrefinalizer::construct(this, parent) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest {
    pub base: PrefinalizerTest,
}

impl PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            root = BasicPersistent::<LinkedNode, StrongPersistentPolicy>::construct_linked_node(
                make_garbage_collected_4::<*mut LinkedNode, LinkedNode, { CanContainMixins::No as i32 }>(
                    TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                    &mut make_garbage_collected_4::<*mut LinkedNode, LinkedNode, { CanContainMixins::No as i32 }>(
                        TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                        &mut make_garbage_collected_linked_node(
                            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
                            &mut std::ptr::null_mut::<rt::c_void>()
                        )
                    )
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_421_VALUE.p() })
            )
        );
        check_2!(LinkedNode::next(BasicPersistent::<LinkedNode, StrongPersistentPolicy>::arrow(root)), c"root->next()");
        make_garbage_collected_4::<*mut LinkedNode, MutatingPrefinalizer, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
            &mut BasicPersistent::<LinkedNode, StrongPersistentPolicy>::get(root),
        );
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
    }
}

pub static PREFINALIZER_TEST_PREFINALIZER_CAN_REWIRE_GRAPH_WITH_LIVE_OBJECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_prefinalizer_can_rewire_graph_with_live_objects_test_test_info() {
    *PREFINALIZER_TEST_PREFINALIZER_CAN_REWIRE_GRAPH_WITH_LIVE_OBJECTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrefinalizerCanRewireGraphWithLiveObjects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            get_type_id_prefinalizer_test(),
            SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                218,
            ),
            UniquePtrPrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest>>(TestFactoryImplVtable::<PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest>::new_prefinalizer_test_prefinalizer_can_rewire_graph_with_live_objects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PrefinalizerTest::construct(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PREFINALIZER_TEST_PREFINALIZER_CAN_REWIRE_GRAPH_WITH_LIVE_OBJECTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrefinalizerTest::destroy(this as *mut PrefinalizerTest); }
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
    type_info: std::ptr::null(),
    slots: PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTestVtable {
        destroy: PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest::destroy,
        delete: |p0| unsafe {
            PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PrefinalizerTestPrefinalizerCanRewireGraphWithLiveObjectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedBase {
    pub vptr: *const rt::Table,
}

impl GCedBase {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const G_CED_BASE_VTABLE.0.0.slots as *const rt::Table;
        PrefinalizerRegistration::construct(
            &raw mut (*this).vptr as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
    }

    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_g_ced_base(liveness_broker, self_) {
            return false;
        }
        ((**(self_ as *const *const GCedBaseVtable)).pre_finalize)(self_);
        true
    }

    #[inline]
    pub unsafe fn pre_finalize(this: *mut Self) { *PREFINALIZER_COUNT.p() = (*PREFINALIZER_COUNT.p()).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedBaseVtable {
    pub pre_finalize: unsafe fn(*mut GCedBase),
}

pub static G_CED_BASE_VTABLE: rt::Const<(rt::VTable<GCedBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedBaseVtable { pre_finalize: GCedBase::pre_finalize },
},));

pub static PREFINALIZER_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedInherited {
    pub base: GCedBase,
}

impl GCedInherited {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GCedBase::construct(this as *mut GCedBase);
        (*this).base.vptr = &raw const G_CED_INHERITED_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Construct for GCedInherited {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { GCedInherited::construct(this) }
}

impl GCedInherited {
    #[inline]
    pub unsafe fn pre_finalize(this: *mut Self) {
        *G_CED_INHERITED_PREFINALIZER_COUNT.p() = (*G_CED_INHERITED_PREFINALIZER_COUNT.p()).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCedInheritedVtable {
    pub pre_finalize: unsafe fn(*mut GCedInherited),
}

pub static G_CED_INHERITED_VTABLE: rt::Const<(rt::VTable<GCedInheritedVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCedInheritedVtable { pre_finalize: GCedInherited::pre_finalize },
},));

pub static G_CED_INHERITED_PREFINALIZER_COUNT: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefinalizerTestVirtualPrefinalizerTest {
    pub base: PrefinalizerTest,
}

impl PrefinalizerTestVirtualPrefinalizerTest {
    pub unsafe fn test_body(this: *mut Self) {
        make_garbage_collected_allocation_handle_2::<GCedInherited, { CanContainMixins::No as i32 }>(
            TestWithHeap::get_allocation_handle(&raw const (*this).base.base),
        );
        *PREFINALIZER_COUNT.p() = 0;
        *G_CED_INHERITED_PREFINALIZER_COUNT.p() = 0;
        TestWithHeap::precise_gc(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedBase::prefinalizer_count_".as_ptr(),
                &0,
                PREFINALIZER_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCedInherited::prefinalizer_count_".as_ptr(),
                &0,
                G_CED_INHERITED_PREFINALIZER_COUNT.p(),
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
                        c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static PREFINALIZER_TEST_VIRTUAL_PREFINALIZER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_prefinalizer_test_virtual_prefinalizer_test_test_info() {
    *PREFINALIZER_TEST_VIRTUAL_PREFINALIZER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPrefinalizerTestVirtualPrefinalizerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PrefinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"VirtualPrefinalizer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    367,
                );
                t_2.live()
            },
            get_type_id_prefinalizer_test(),
            SuiteApiResolver::<PrefinalizerTest>::get_set_up_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                367,
            ),
            SuiteApiResolver::<PrefinalizerTest>::get_tear_down_case_or_suite_str(
                c"../../test/unittests/heap/cppgc/prefinalizer-unittest.cc".as_ptr(),
                367,
            ),
            UniquePtrPrefinalizerTestVirtualPrefinalizerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PrefinalizerTestVirtualPrefinalizerTest>>(TestFactoryImplVtable::<PrefinalizerTestVirtualPrefinalizerTest>::new_prefinalizer_test_virtual_prefinalizer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PrefinalizerTestVirtualPrefinalizerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PrefinalizerTest::construct(this as *mut PrefinalizerTest);
        *(this as *mut *const rt::Table) =
            &raw const PREFINALIZER_TEST_VIRTUAL_PREFINALIZER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PrefinalizerTest::destroy(this as *mut PrefinalizerTest); }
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
    type_info: std::ptr::null(),
    slots: PrefinalizerTestVirtualPrefinalizerTestVtable {
        destroy: PrefinalizerTestVirtualPrefinalizerTest::destroy,
        delete: |p0| unsafe {
            PrefinalizerTestVirtualPrefinalizerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PrefinalizerTestVirtualPrefinalizerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
