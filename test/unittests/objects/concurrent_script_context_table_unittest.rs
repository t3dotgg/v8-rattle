// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/concurrent-script-context-table-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::include::v8_local_handle::HandleScope;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic};
use crate::lib::memory::{
    UniquePtrConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest,
    UniquePtrConcurrentScriptContextTableTestScriptContextTableExtendTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{ACQUIRE_LOAD, AllocationType, ThreadKind};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::contexts::{Context, NativeContext, ScriptContextTable};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::objects::{VARIABLE_SIZE_SENTINEL, WriteBarrierMode};
use crate::src::objects::scope_info::ScopeInfo;
use crate::test_::unittests::copies::lib::memory::{
    make_unique_with_args_access_script_context_table_thread,
    make_unique_with_args_script_context_table_access_used_thread,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static G_INITIALIZED_ENTRIES: rt::Global<atomic<i32, __atomic_base<i32>>> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptContextTableAccessUsedThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub sema_started: Ptr<Semaphore>,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub script_context_table: Handle_2<ScriptContextTable>,
}

rt::derives!(ScriptContextTableAccessUsedThread, base: Thread);

impl ScriptContextTableAccessUsedThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ScriptContextTableAccessUsedThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ph.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        heap: Ptr<Heap>,
        sema_started: Ptr<Semaphore>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        script_context_table: Handle_2<ScriptContextTable>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ScriptContextTableAccessUsedThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(SCRIPT_CONTEXT_TABLE_ACCESS_USED_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().sema_started = sema_started;
        self.m().ph = unique_ptr::new_move(ph.p());
        self.m().script_context_table = script_context_table;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::new_move(self.ph.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        self.sema_started.signal();
        let len = *Ptr::to(&mut self.script_context_table.length(ACQUIRE_LOAD)).value_move();
        for i in 0..len {
            let context = self.script_context_table.get(i);
            expect_true_2!(
                context.is_script_context(),
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc",
                c"context->IsScriptContext()",
                50
            );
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
    type_info: ptr::null(),
    slots: ScriptContextTableAccessUsedThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessScriptContextTableThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub sema_started: Ptr<Semaphore>,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub native_context: Handle_2<NativeContext>,
}

rt::derives!(AccessScriptContextTableThread, base: Thread);

impl AccessScriptContextTableThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<AccessScriptContextTableThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ph.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        heap: Ptr<Heap>,
        sema_started: Ptr<Semaphore>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        native_context: Handle_2<NativeContext>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"AccessScriptContextTableThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(ACCESS_SCRIPT_CONTEXT_TABLE_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().sema_started = sema_started;
        self.m().ph = unique_ptr::new_move(ph.p());
        self.m().native_context = native_context;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::new_move(self.ph.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        self.sema_started.signal();
        for i in 0..1000u32 {
            // Read upper bound with relaxed semantics to not add any ordering
            // constraints.
            while i >= G_INITIALIZED_ENTRIES.p().load(MEMORY_ORDER_RELAXED) as u32 {}
            let script_context_table = Handle_2::with_object_and_local_heap(
                self.native_context.synchronized_script_context_table(),
                local_heap,
            );
            let context = <DirectHandle<Context>>::with_object_and_local_heap(script_context_table.get(i), local_heap);
            expect_true_2!(
                !context.is_null(),
                c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc",
                c"!context.is_null()",
                90
            );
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
        type_info: ptr::null(),
        slots: AccessScriptContextTableThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentScriptContextTableTestScriptContextTableExtendTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentScriptContextTableTestScriptContextTableExtendTest, base: TestWithContext);

impl ConcurrentScriptContextTableTestScriptContextTableExtendTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let ignore_duplicate_names = true;
        let factory = TestWithIsolate::i_isolate(self).factory();
        let native_context = <DirectHandle<NativeContext>>::from_handle(factory.new_native_context());
        let script_context_map = factory.new_contextful_map_native_context(
            native_context,
            instance_types::SCRIPT_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        script_context_map.set_native_context(native_context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        native_context.set_script_context_map(script_context_map.deref());
        let mut script_context_table = factory.new_script_context_table();
        let scope_info = <DirectHandle<ScopeInfo>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().global_this_binding_scope_info(),
        );
        for _ in 0..10i32 {
            let script_context = factory.new_script_context(native_context, scope_info);
            script_context_table = ScriptContextTable::add(
                TestWithIsolate::i_isolate(self),
                script_context_table,
                script_context,
                ignore_duplicate_names,
            );
        }
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let mut persistent_script_context_table = ph.new_handle_handle(script_context_table);
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(unique_ptr<ScriptContextTableAccessUsedThread, default_delete<ScriptContextTableAccessUsedThread>>, thread = make_unique_with_args_script_context_table_access_used_thread(TestWithIsolate::i_isolate(self), TestWithIsolate::i_isolate(self).heap_mut(), sema_started, ph.p(), persistent_script_context_table.p()));
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc",
            c"thread->Start()",
            137
        );
        sema_started.wait();
        for _ in 0..100i32 {
            let context = factory.new_script_context(native_context, scope_info);
            script_context_table = ScriptContextTable::add(
                TestWithIsolate::i_isolate(self),
                script_context_table,
                context,
                ignore_duplicate_names,
            );
        }
        thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentScriptContextTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScriptContextTable_Extend".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 101)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".p(), 101), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".p(), 101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentScriptContextTableTestScriptContextTableExtendTest>(TestFactoryImpl::<ConcurrentScriptContextTableTestScriptContextTableExtendTest>::new_concurrent_script_context_table_test_script_context_table_extend_test())).0).release().cast())
    };
}

impl ConcurrentScriptContextTableTestScriptContextTableExtendTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_EXTEND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ConcurrentScriptContextTableTestScriptContextTableExtendTestVtable {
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
pub struct ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest {
    pub base: TestWithContext,
}

rt::derives!(ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest, base: TestWithContext);

impl ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let factory = TestWithIsolate::i_isolate(self).factory();
        let native_context = factory.new_native_context();
        let script_context_map = factory.new_contextful_map_native_context(
            DirectHandle::from_handle(native_context),
            instance_types::SCRIPT_CONTEXT_TYPE,
            VARIABLE_SIZE_SENTINEL,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            0,
            AllocationType::Map,
        );
        script_context_map.set_native_context(native_context.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        native_context.set_script_context_map(script_context_map.deref());
        let scope_info = <DirectHandle<ScopeInfo>>::from_handle(
            TestWithIsolate::i_isolate(self).factory().global_this_binding_scope_info(),
        );
        let mut script_context_table = factory.new_script_context_table();
        let context = factory.new_script_context(DirectHandle::from_handle(native_context), scope_info);
        script_context_table =
            ScriptContextTable::add(TestWithIsolate::i_isolate(self), script_context_table, context, false);
        let mut initialized_entries: i32 = 1;
        G_INITIALIZED_ENTRIES.p().store(initialized_entries, MEMORY_ORDER_RELEASE);
        native_context.set_script_context_table(script_context_table.deref());
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = TestWithIsolate::i_isolate(self).new_persistent_handles());
        let mut persistent_native_context = ph.new_handle_handle(native_context);
        rt::object!(sema_started = Semaphore::construct(0));
        rt::scoped!(unique_ptr<AccessScriptContextTableThread, default_delete<AccessScriptContextTableThread>>, thread = make_unique_with_args_access_script_context_table_thread(TestWithIsolate::i_isolate(self), TestWithIsolate::i_isolate(self).heap_mut(), sema_started, ph.p(), persistent_native_context.p()));
        expect_true!(
            thread.start(),
            c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc",
            c"thread->Start()",
            185
        );
        sema_started.wait();
        let ignore_duplicate_names = true;
        while initialized_entries < 1000 {
            let new_context = factory.new_script_context(DirectHandle::from_handle(native_context), scope_info);
            script_context_table = ScriptContextTable::add(
                TestWithIsolate::i_isolate(self),
                script_context_table,
                new_context,
                ignore_duplicate_names,
            );
            native_context.synchronized_set_script_context_table(script_context_table.deref());
            // Update with relaxed semantics to not introduce ordering constraints.
            G_INITIALIZED_ENTRIES.p().store(initialized_entries, MEMORY_ORDER_RELAXED);
            initialized_entries += 1;
        }
        G_INITIALIZED_ENTRIES.p().store(initialized_entries, MEMORY_ORDER_RELAXED);
        thread.join();
    }
}

pub static CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_ACCESS_SCRIPT_CONTEXT_TABLE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_concurrent_script_context_table_test_script_context_table_access_script_context_table_test_test_info()
 {
    *CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_ACCESS_SCRIPT_CONTEXT_TABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ConcurrentScriptContextTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ScriptContextTable_AccessScriptContextTable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 152)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".p(), 152), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/concurrent-script-context-table-unittest.cc".p(), 152), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest>(TestFactoryImpl::<ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest>::new_concurrent_script_context_table_test_script_context_table_access_script_context_table_test())).0).release().cast())
    };
}

impl ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            CONCURRENT_SCRIPT_CONTEXT_TABLE_TEST_SCRIPT_CONTEXT_TABLE_ACCESS_SCRIPT_CONTEXT_TABLE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ConcurrentScriptContextTableTestScriptContextTableAccessScriptContextTableTestVtable {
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
