// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-script-context-table-unittest.cc

use crate::instance_types;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::__atomic::atomic::{__atomic_base_i32_0, atomic_i32};
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_release};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_1814, unique_ptr_PersistentHandles, unique_ptr_b984};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{allocation_type, kAcquireLoad, thread_kind};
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
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, kVariableSizeSentinel};
use crate::src::objects::scope_info::ScopeInfo;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_130b, make_unique_863d};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub static g_initialized_entries: rt::Global<atomic_i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableAccessUsedThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub sema_started_: *mut Semaphore,
    pub ph_: unique_ptr_PersistentHandles,
    pub script_context_table_: Handle<ScriptContextTable>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableAccessUsedThread_vtable {
    pub destroy: unsafe fn(*mut ScriptContextTableAccessUsedThread),
    pub delete: unsafe fn(*mut ScriptContextTableAccessUsedThread),
    pub Run: unsafe fn(*mut ScriptContextTableAccessUsedThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ScriptContextTableAccessUsedThread),
    pub Dispatch: unsafe fn(*mut ScriptContextTableAccessUsedThread),
}

pub static ScriptContextTableAccessUsedThread_VTABLE: rt::Const<(
    rt::VTable<ScriptContextTableAccessUsedThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptContextTableAccessUsedThread_vtable {
        destroy: ScriptContextTableAccessUsedThread::dtor,
        delete: |p0| unsafe {
            ScriptContextTableAccessUsedThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ScriptContextTableAccessUsedThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl ScriptContextTableAccessUsedThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        mut ph: unique_ptr_PersistentHandles,
        script_context_table: Handle<ScriptContextTable>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(
            this as *mut Thread,
            &Thread_Options::new_i8_ptr_i32(c"ScriptContextTableAccessUsedThread".as_ptr(), 0),
        );
        (*this).base.vptr = &raw const ScriptContextTableAccessUsedThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).sema_started_ = sema_started;
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).script_context_table_ = script_context_table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new(&raw mut (*this).ph_),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        rt::local!(scope, LocalHandleScope);
        LocalHandleScope::ctor(scope, local_heap);
        let _scope = rt::guard(scope);
        Semaphore::Signal((*this).sema_started_);
        let len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ScriptContextTable::length(
            (*this).script_context_table_.internal_op_arrow_const_e867b().op_arrow(),
            kAcquireLoad,
        ));
        for i in 0..len {
            let context =
                ScriptContextTable::get((*this).script_context_table_.internal_op_arrow_const_e867b().op_arrow(), i);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Context::IsScriptContext(context.op_arrow())),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc"
                                    .as_ptr(),
                                __size_: 72,
                                _of: std::marker::PhantomData,
                            },
                            50,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"context->IsScriptContext()".as_ptr(),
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
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessScriptContextTableThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub sema_started_: *mut Semaphore,
    pub ph_: unique_ptr_PersistentHandles,
    pub native_context_: Handle<NativeContext>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessScriptContextTableThread_vtable {
    pub destroy: unsafe fn(*mut AccessScriptContextTableThread),
    pub delete: unsafe fn(*mut AccessScriptContextTableThread),
    pub Run: unsafe fn(*mut AccessScriptContextTableThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut AccessScriptContextTableThread),
    pub Dispatch: unsafe fn(*mut AccessScriptContextTableThread),
}

pub static AccessScriptContextTableThread_VTABLE: rt::Const<(rt::VTable<AccessScriptContextTableThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AccessScriptContextTableThread_vtable {
            destroy: AccessScriptContextTableThread::dtor,
            delete: |p0| unsafe {
                AccessScriptContextTableThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: AccessScriptContextTableThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl AccessScriptContextTableThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).ph_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        heap: *mut Heap,
        sema_started: *mut Semaphore,
        mut ph: unique_ptr_PersistentHandles,
        native_context: Handle<NativeContext>,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(
            this as *mut Thread,
            &Thread_Options::new_i8_ptr_i32(c"AccessScriptContextTableThread".as_ptr(), 0),
        );
        (*this).base.vptr = &raw const AccessScriptContextTableThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).sema_started_ = sema_started;
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).native_context_ = native_context;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new(&raw mut (*this).ph_),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        rt::local!(scope, LocalHandleScope);
        LocalHandleScope::ctor(scope, local_heap);
        let _scope = rt::guard(scope);
        Semaphore::Signal((*this).sema_started_);
        for i in 0..1000u32 {
            // Read upper bound with relaxed semantics to not add any ordering
            // constraints.
            while i
                >= __atomic_base_i32_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*g_initialized_entries.p()).base.base,
                    memory_order_relaxed,
                ) as u32
            {}
            let script_context_table = Handle::<ScriptContextTable>::new_T_LocalHeap_ptr(
                NativeContext::synchronized_script_context_table(
                    (*this).native_context_.internal_op_arrow_const_e867b().op_arrow(),
                ),
                local_heap,
            );
            let context = DirectHandle::<Context>::new_T_LocalHeap_ptr(
                ScriptContextTable::get(script_context_table.internal_op_arrow_const_e867b().op_arrow(), i),
                local_heap,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!context.is_null()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc"
                                    .as_ptr(),
                                __size_: 72,
                                _of: std::marker::PhantomData,
                            },
                            90,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!context.is_null()".as_ptr(),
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
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test),
    pub delete: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test),
    pub SetUp: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test),
    pub TearDown: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test),
    pub TestBody: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test_vtable {
        destroy: ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let kIgnoreDuplicateNames = true;
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let native_context =
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Factory::NewNativeContext(factory));
        let script_context_map = Factory::NewContextfulMap_DirectHandle_NativeContext_InstanceType_i32_Ele(
            factory,
            native_context,
            instance_types::SCRIPT_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            script_context_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            native_context.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_script_context_map(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            script_context_map.internal_op_deref_const_6bcd5(),
        );
        let mut script_context_table = Factory::NewScriptContextTable(factory);
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_global_this_binding_scope_info_9a825(Isolate::factory(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )
                as *mut FactoryBase<Factory>),
        );
        for _ in 0..10i32 {
            let script_context = Factory::NewScriptContext(factory, native_context, scope_info);
            script_context_table = ScriptContextTable::Add(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                script_context_table,
                script_context,
                kIgnoreDuplicateNames,
            );
        }
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let mut persistent_script_context_table =
            PersistentHandles::NewHandle_44::<ScriptContextTable>(ph.op_arrow(), script_context_table);
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        let mut thread = make_unique_130b(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            sema_started,
            &raw mut ph,
            &raw mut persistent_script_context_table,
        );
        let _thread = rt::guard(&raw mut thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Thread::Start(thread.op_arrow() as *mut Thread)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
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
        Semaphore::Wait(sema_started);
        for _ in 0..100i32 {
            let context = Factory::NewScriptContext(factory, native_context, scope_info);
            script_context_table = ScriptContextTable::Add(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                script_context_table,
                context,
                kIgnoreDuplicateNames,
            );
        }
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test_test_info_() {
    *ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b984);
        string::ctor_0(t_1.p(), c"ConcurrentScriptContextTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScriptContextTable_Extend".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_b984::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test>,
                >(TestFactoryImpl::<
                    ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test,
                >::internal_new_3358d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentScriptContextTableTest_ScriptContextTable_Extend_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test_vtable {
    pub destroy: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test),
    pub delete: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test),
    pub SetUp: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test),
    pub TearDown: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test),
    pub TestBody: unsafe fn(*mut ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test),
    pub Setup: unsafe fn(
        *mut ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test_VTABLE: rt::Const<(
    rt::VTable<ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test_vtable {
        destroy: ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test::dtor,
        delete: |p0| unsafe {
            ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let native_context = Factory::NewNativeContext(factory);
        let script_context_map = Factory::NewContextfulMap_DirectHandle_NativeContext_InstanceType_i32_Ele(
            factory,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(native_context),
            instance_types::SCRIPT_CONTEXT_TYPE,
            kVariableSizeSentinel,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        );
        Map::set_native_context(
            script_context_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            native_context.internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        Context::set_script_context_map(
            native_context.internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            script_context_map.internal_op_deref_const_6bcd5(),
        );
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_global_this_binding_scope_info_9a825(Isolate::factory(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )
                as *mut FactoryBase<Factory>),
        );
        let mut script_context_table = Factory::NewScriptContextTable(factory);
        let context = Factory::NewScriptContext(
            factory,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(native_context),
            scope_info,
        );
        script_context_table = ScriptContextTable::Add(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            script_context_table,
            context,
            false,
        );
        let mut initialized_entries: i32 = 1;
        __atomic_base_i32_0::store(
            &raw mut (*g_initialized_entries.p()).base.base,
            initialized_entries,
            memory_order_release,
        );
        Context::set_script_context_table(
            native_context.internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            script_context_table.internal_op_deref_const_a21ff(),
        );
        let mut ph =
            Isolate::NewPersistentHandles(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let _ph = rt::guard(&raw mut ph);
        let mut persistent_native_context =
            PersistentHandles::NewHandle_44::<NativeContext>(ph.op_arrow(), native_context);
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        let mut thread = make_unique_863d(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            sema_started,
            &raw mut ph,
            &raw mut persistent_native_context,
        );
        let _thread = rt::guard(&raw mut thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Thread::Start(thread.op_arrow() as *mut Thread)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc"
                                .as_ptr(),
                            __size_: 72,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"thread->Start()".as_ptr(),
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
        Semaphore::Wait(sema_started);
        let kIgnoreDuplicateNames = true;
        while initialized_entries < 1000 {
            let new_context = Factory::NewScriptContext(
                factory,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(native_context),
                scope_info,
            );
            script_context_table = ScriptContextTable::Add(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                script_context_table,
                new_context,
                kIgnoreDuplicateNames,
            );
            NativeContext::synchronized_set_script_context_table(
                native_context.internal_op_arrow_const_e867b().op_arrow(),
                script_context_table.internal_op_deref_const_a21ff(),
            );
            // Update with relaxed semantics to not introduce ordering constraints.
            __atomic_base_i32_0::store(
                &raw mut (*g_initialized_entries.p()).base.base,
                initialized_entries,
                memory_order_relaxed,
            );
            initialized_entries = initialized_entries.wrapping_add(1);
        }
        __atomic_base_i32_0::store(
            &raw mut (*g_initialized_entries.p()).base.base,
            initialized_entries,
            memory_order_relaxed,
        );
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test_test_info_() {
    *ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1814);
        string::ctor_0(t_1.p(), c"ConcurrentScriptContextTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ScriptContextTable_AccessScriptContextTable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".as_ptr(),
                152,
            ),
            unique_ptr_1814::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test>,
                >(TestFactoryImpl::<
                    ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test,
                >::internal_new_39c95());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ConcurrentScriptContextTableTest_ScriptContextTable_AccessScriptContextTable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
