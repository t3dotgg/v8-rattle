// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-script-context-table-unittest.cc

use crate::instance_types;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::atomic::{AtomicBaseI32, AtomicI32, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE};
use crate::lib::memory::{
    UniquePtrAccessScriptContextTableThread,
    UniquePtrConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest,
    UniquePtrConcurrentScriptContextTableTestScriptContextTableExtendTest, UniquePtrPersistentHandles,
    UniquePtrScriptContextTableAccessUsedThread, allocator, make_unique, make_unique_with_args_handle_ref,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{VARIABLE_SIZE_SENTINEL, WriteBarrierMode};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub static G_INITIALIZED_ENTRIES: rt::Global<AtomicI32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableAccessUsedThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub sema_started: *mut Semaphore,
    pub ph: UniquePtrPersistentHandles,
    pub script_context_table: Handle<ScriptContextTable>,
}

impl ScriptContextTableAccessUsedThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).ph);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        mut ph: UniquePtrPersistentHandles,
        script_context_table: Handle<ScriptContextTable>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name(c"ScriptContextTableAccessUsedThread".as_ptr(), 0),
        );
        (*this).base.vptr = &raw const SCRIPT_CONTEXT_TABLE_ACCESS_USED_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).sema_started = sema_started;
        (*this).ph = UniquePtrPersistentHandles::new_move(&raw mut ph);
        (*this).script_context_table = script_context_table;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::new_move(&raw mut (*this).ph),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        Semaphore::signal((*this).sema_started);
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ScriptContextTable::length(
            (*this).script_context_table.arrow().arrow(),
            ACQUIRE_LOAD,
        ));
        for i in 0..len {
            let context = ScriptContextTable::get((*this).script_context_table.arrow().arrow(), i);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Context::is_script_context(context.arrow())),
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
                                __data: c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc"
                                    .as_ptr(),
                                __size: 72,
                                _of: std::marker::PhantomData,
                            },
                            50,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"context->IsScriptContext()".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableAccessUsedThreadVtable {
    pub destroy: unsafe fn(*mut ScriptContextTableAccessUsedThread),
    pub delete: unsafe fn(*mut ScriptContextTableAccessUsedThread),
    pub run: unsafe fn(*mut ScriptContextTableAccessUsedThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ScriptContextTableAccessUsedThread),
    pub dispatch: unsafe fn(*mut ScriptContextTableAccessUsedThread),
}

pub static SCRIPT_CONTEXT_TABLE_ACCESS_USED_THREAD_VTABLE: rt::Const<(
    rt::VTable<ScriptContextTableAccessUsedThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptContextTableAccessUsedThreadVtable {
        destroy: ScriptContextTableAccessUsedThread::destroy,
        delete: |p0| unsafe {
            ScriptContextTableAccessUsedThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: ScriptContextTableAccessUsedThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

pub trait Construct<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        ph: UniquePtrPersistentHandles,
        native_context: Handle<T>,
    );
}

impl Construct<ScriptContextTable> for ScriptContextTableAccessUsedThread {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        ph: UniquePtrPersistentHandles,
        script_context_table: Handle<ScriptContextTable>,
    ) {
        ScriptContextTableAccessUsedThread::construct(this, isolate, heap, sema_started, ph, script_context_table)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessScriptContextTableThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub sema_started: *mut Semaphore,
    pub ph: UniquePtrPersistentHandles,
    pub native_context: Handle<NativeContext>,
}

impl AccessScriptContextTableThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).ph);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        mut ph: UniquePtrPersistentHandles,
        native_context: Handle<NativeContext>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name(c"AccessScriptContextTableThread".as_ptr(), 0),
        );
        (*this).base.vptr = &raw const ACCESS_SCRIPT_CONTEXT_TABLE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).sema_started = sema_started;
        (*this).ph = UniquePtrPersistentHandles::new_move(&raw mut ph);
        (*this).native_context = native_context;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::new_move(&raw mut (*this).ph),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        Semaphore::signal((*this).sema_started);
        for i in 0..1000u32 {
            // Read upper bound with relaxed semantics to not add any ordering
            // constraints.
            while i
                >= AtomicBaseI32::load(&raw const (*G_INITIALIZED_ENTRIES.p()).base.base, MEMORY_ORDER_RELAXED) as u32
            {
            }
            let script_context_table = Handle::<ScriptContextTable>::with_object_and_local_heap(
                NativeContext::synchronized_script_context_table((*this).native_context.arrow().arrow()),
                local_heap,
            );
            let context = DirectHandle::<Context>::with_object_and_local_heap::<Tagged<Context>>(
                ScriptContextTable::get(script_context_table.arrow().arrow(), i),
                local_heap,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!context.is_null()),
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
                                __data: c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc"
                                    .as_ptr(),
                                __size: 72,
                                _of: std::marker::PhantomData,
                            },
                            90,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!context.is_null()".as_ptr(),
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessScriptContextTableThreadVtable {
    pub destroy: unsafe fn(*mut AccessScriptContextTableThread),
    pub delete: unsafe fn(*mut AccessScriptContextTableThread),
    pub run: unsafe fn(*mut AccessScriptContextTableThread),
    pub notify_started_and_dispatch: unsafe fn(*mut AccessScriptContextTableThread),
    pub dispatch: unsafe fn(*mut AccessScriptContextTableThread),
}

pub static ACCESS_SCRIPT_CONTEXT_TABLE_THREAD_VTABLE: rt::Const<(rt::VTable<AccessScriptContextTableThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccessScriptContextTableThreadVtable {
            destroy: AccessScriptContextTableThread::destroy,
            delete: |p0| unsafe {
                AccessScriptContextTableThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: AccessScriptContextTableThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

impl Construct<NativeContext> for AccessScriptContextTableThread {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        ph: UniquePtrPersistentHandles,
        native_context: Handle<NativeContext>,
    ) {
        AccessScriptContextTableThread::construct(this, isolate, heap, sema_started, ph, native_context)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTestScriptContextTableExtendTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentScriptContextTableTestScriptContextTableExtendTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let ignore_duplicate_names = true;
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let native_context = DirectHandle::<NativeContext>::from_handle(Factory::new_native_context(factory));
        let script_context_map = Factory::new_contextful_map_native_context(
            factory,
            native_context,
            instance_types::SCRIPT_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            script_context_map.arrow().arrow().arrow(),
            native_context.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_script_context_map(
            native_context.arrow().arrow().arrow() as *mut Context,
            script_context_map.deref(),
        );
        let mut script_context_table = Factory::new_script_context_table(factory);
        let scope_info =
            DirectHandle::<ScopeInfo>::from_handle(FactoryBase::<Factory>::global_this_binding_scope_info::<Isolate>(
                Isolate::factory(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )) as *mut FactoryBase<Factory>,
            ));
        for _ in 0..10i32 {
            let script_context = Factory::new_script_context(factory, native_context, scope_info);
            script_context_table = ScriptContextTable::add(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), script_context_table, script_context, ignore_duplicate_names);
        }
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let mut persistent_script_context_table =
            PersistentHandles::new_handle_handle::<ScriptContextTable>(ph.arrow(), script_context_table);
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(UniquePtrScriptContextTableAccessUsedThread, thread = make_unique_with_args_handle_ref::<ScriptContextTable, ScriptContextTableAccessUsedThread>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), sema_started, &raw mut ph, &raw mut persistent_script_context_table));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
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
                            __data: c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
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
        Semaphore::wait(sema_started);
        for _ in 0..100i32 {
            let context = Factory::new_script_context(factory, native_context, scope_info);
            script_context_table = ScriptContextTable::add(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), script_context_table, context, ignore_duplicate_names);
        }
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentScriptContextTableTestScriptContextTableExtendTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentScriptContextTableTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ScriptContextTable_Extend".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrConcurrentScriptContextTableTestScriptContextTableExtendTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<ConcurrentScriptContextTableTestScriptContextTableExtendTest>,
                >(TestFactoryImplVtable::<
                    ConcurrentScriptContextTableTestScriptContextTableExtendTest,
                >::new_concurrent_script_context_table_test_script_context_table_extend_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentScriptContextTableTestScriptContextTableExtendTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_EXTEND_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTestScriptContextTableExtendTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableExtendTest),
    pub delete: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableExtendTest),
    pub set_up: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableExtendTest),
    pub tear_down: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableExtendTest),
    pub test_body: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableExtendTest),
    pub setup: unsafe fn(
        *mut ConcurrentScriptContextTableTestScriptContextTableExtendTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_EXTEND_TEST_VTABLE: rt::Const<(
    rt::VTable<ConcurrentScriptContextTableTestScriptContextTableExtendTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentScriptContextTableTestScriptContextTableExtendTestVtable {
        destroy: ConcurrentScriptContextTableTestScriptContextTableExtendTest::destroy,
        delete: |p0| unsafe {
            ConcurrentScriptContextTableTestScriptContextTableExtendTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ConcurrentScriptContextTableTestScriptContextTableExtendTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let native_context = Factory::new_native_context(factory);
        let script_context_map = Factory::new_contextful_map_native_context(
            factory,
            DirectHandle::<NativeContext>::from_handle(native_context),
            instance_types::SCRIPT_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        Map::set_native_context(
            script_context_map.arrow().arrow().arrow(),
            native_context.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Context::set_script_context_map(native_context.arrow().arrow() as *mut Context, script_context_map.deref());
        let scope_info =
            DirectHandle::<ScopeInfo>::from_handle(FactoryBase::<Factory>::global_this_binding_scope_info::<Isolate>(
                Isolate::factory(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )) as *mut FactoryBase<Factory>,
            ));
        let mut script_context_table = Factory::new_script_context_table(factory);
        let context = Factory::new_script_context(
            factory,
            DirectHandle::<NativeContext>::from_handle(native_context),
            scope_info,
        );
        script_context_table = ScriptContextTable::add(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), script_context_table, context, false);
        let mut initialized_entries: i32 = 1;
        AtomicBaseI32::store(
            &raw mut (*G_INITIALIZED_ENTRIES.p()).base.base,
            initialized_entries,
            MEMORY_ORDER_RELEASE,
        );
        Context::set_script_context_table(native_context.arrow().arrow() as *mut Context, script_context_table.deref());
        rt::scoped!(
            UniquePtrPersistentHandles,
            ph = Isolate::new_persistent_handles(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let mut persistent_native_context =
            PersistentHandles::new_handle_handle::<NativeContext>(ph.arrow(), native_context);
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(UniquePtrAccessScriptContextTableThread, thread = make_unique_with_args_handle_ref::<NativeContext, AccessScriptContextTableThread>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Isolate::heap(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)), sema_started, &raw mut ph, &raw mut persistent_native_context));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Thread::start(thread.arrow() as *mut Thread)),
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
                            __data: c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc"
                                .as_ptr(),
                            __size: 72,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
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
        Semaphore::wait(sema_started);
        let ignore_duplicate_names = true;
        while initialized_entries < 1000 {
            let new_context = Factory::new_script_context(
                factory,
                DirectHandle::<NativeContext>::from_handle(native_context),
                scope_info,
            );
            script_context_table = ScriptContextTable::add(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), script_context_table, new_context, ignore_duplicate_names);
            NativeContext::synchronized_set_script_context_table(
                native_context.arrow().arrow(),
                script_context_table.deref(),
            );
            // Update with relaxed semantics to not introduce ordering constraints.
            AtomicBaseI32::store(
                &raw mut (*G_INITIALIZED_ENTRIES.p()).base.base,
                initialized_entries,
                MEMORY_ORDER_RELAXED,
            );
            initialized_entries += 1;
        }
        AtomicBaseI32::store(
            &raw mut (*G_INITIALIZED_ENTRIES.p()).base.base,
            initialized_entries,
            MEMORY_ORDER_RELAXED,
        );
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_ACCESS_SCRIPT_CONTEXT_TABLE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_concurrent_script_context_table_test_script_context_table_access_script_context_table_test_test_info()
 {
    *CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_ACCESS_SCRIPT_CONTEXT_TABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"ConcurrentScriptContextTableTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ScriptContextTable_AccessScriptContextTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                152,
            ),
            UniquePtrConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest,
                    >::new_concurrent_script_context_table_test_script_context_table_access_script_context_table_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_ACCESS_SCRIPT_CONTEXT_TABLE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTestVtable {
    pub destroy: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest),
    pub delete: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest),
    pub set_up: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest),
    pub tear_down: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest),
    pub test_body: unsafe fn(*mut ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest),
    pub setup: unsafe fn(
        *mut ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_ACCESS_SCRIPT_CONTEXT_TABLE_TEST_VTABLE:
    rt::Const<(rt::VTable<ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTestVtable {
            destroy: ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest::destroy,
            delete: |p0| unsafe {
                ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
