// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-handles-unittest.cc

use std::ptr;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    UniquePtrLocalHandlesTestCreateLocalHandlesTest,
    UniquePtrLocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest,
    UniquePtrLocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest,
    UniquePtrLocalHandlesTestDereferenceLocalHandleTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorHeapNumberHandle;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::ThreadKind;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged_local_heap, handle_local_heap,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub object: usize,
    pub sema_started: Ptr<Semaphore>,
    pub sema_gc_finished: Ptr<Semaphore>,
}

rt::derives!(LocalHandlesThread, base: Thread);

impl LocalHandlesThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LocalHandlesThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        object: usize,
        sema_started: Ptr<Semaphore>,
        sema_gc_finished: Ptr<Semaphore>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(LOCAL_HANDLES_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().object = object;
        self.m().sema_started = sema_started;
        self.m().sema_gc_finished = sema_gc_finished;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        rt::scoped!(VectorHeapNumberHandle, handles = VectorHeapNumberHandle::new());
        handles.reserve(NUM_HANDLES as usize);
        for _ in 0..NUM_HANDLES {
            let number = handle_local_heap::<_, Handle_2<HeapNumber>>(
                cast::<HeapNumber, HeapObject, _, Tagged<HeapNumber>>(HeapObject::from_address(self.object)),
                local_heap,
            );
            handles.push_back_copy(number);
        }
        self.sema_started.signal();
        local_heap.execute_while_parked(LocalHandlesThreadRunClosure { this_: self.p() });
        let begin = handles.begin_mut();
        let end = handles.end_mut();
        while !eq_wrap_iter(begin, end) {
            let handle = <DirectHandle<HeapNumber>>::from_handle(*begin.deref());
            check_eq!(42.0, handle.value(), c"42.0 == handle->value()");
            begin.inc();
        }
    }
}

pub const NUM_HANDLES: i32 = HANDLE_BLOCK_SIZE * 2 + HANDLE_BLOCK_SIZE / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesThreadRunClosure {
    pub this_: Ptr<LocalHandlesThread>,
}

impl LocalHandlesThreadRunClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.sema_gc_finished.wait(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesThreadVtable {
    pub destroy: unsafe fn(*mut LocalHandlesThread),
    pub delete: unsafe fn(*mut LocalHandlesThread),
    pub run: unsafe fn(*mut LocalHandlesThread),
    pub notify_started_and_dispatch: unsafe fn(*mut LocalHandlesThread),
    pub dispatch: unsafe fn(*mut LocalHandlesThread),
}

pub static LOCAL_HANDLES_THREAD_VTABLE: rt::Const<(rt::VTable<LocalHandlesThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LocalHandlesThreadVtable {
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
pub struct LocalHandlesTestCreateLocalHandlesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHandlesTestCreateLocalHandlesTest, base: InternalTestWithIsolate);

impl LocalHandlesTestCreateLocalHandlesTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let object: usize = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = <DirectHandle<HeapNumber>>::from_handle(isolate.factory().new_heap_number_young(42.0));
            HeapObject::address(&number)
        };
        rt::object!(sema_started = Semaphore::construct(0));
        rt::object!(sema_gc_finished = Semaphore::construct(0));
        let p = rt::operator_new(size_of::<LocalHandlesThread>()).cast::<LocalHandlesThread>();
        p.construct(isolate.heap_mut(), object, sema_started, sema_gc_finished);
        rt::scoped!(unique_ptr<LocalHandlesThread, default_delete<LocalHandlesThread>>, thread = unique_ptr::<LocalHandlesThread, default_delete<LocalHandlesThread>>::with_ptr(p));
        check!(thread.start(), c"thread->Start()");
        sema_started.wait();
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        sema_gc_finished.signal();
        thread.join();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreateLocalHandles".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 70)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".p(), 70), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".p(), 70), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalHandlesTestCreateLocalHandlesTest>(TestFactoryImpl::<LocalHandlesTestCreateLocalHandlesTest>::new_local_handles_test_create_local_handles_test())).0).release().cast())
    };
}

impl LocalHandlesTestCreateLocalHandlesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTestCreateLocalHandlesTestVtable {
    pub destroy: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesTest),
    pub delete: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesTest),
    pub set_up: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesTest),
    pub tear_down: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesTest),
    pub test_body: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesTest),
    pub setup: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalHandlesTestCreateLocalHandlesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalHandlesTestCreateLocalHandlesTestVtable {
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
pub struct LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest, base: InternalTestWithIsolate);

impl LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        handle_local_heap::<_, Handle<Smi>>(Smi::from_int(17), isolate.main_thread_local_heap());
    }
}

pub static LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_WITHOUT_LOCAL_HANDLE_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_local_handles_test_create_local_handles_without_local_handle_scope_test_test_info() {
    *LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_WITHOUT_LOCAL_HANDLE_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreateLocalHandlesWithoutLocalHandleScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 96)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".p(), 96), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".p(), 96), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest>(TestFactoryImpl::<LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest>::new_local_handles_test_create_local_handles_without_local_handle_scope_test())).0).release().cast())
    };
}

impl LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_WITHOUT_LOCAL_HANDLE_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTestVtable {
    pub destroy: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest),
    pub delete: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest),
    pub set_up: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest),
    pub tear_down: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest),
    pub test_body: unsafe fn(*mut LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest),
    pub setup: unsafe fn(
        *mut LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_WITHOUT_LOCAL_HANDLE_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTestVtable {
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
pub struct LocalHandlesTestDereferenceLocalHandleTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHandlesTestDereferenceLocalHandleTest, base: InternalTestWithIsolate);

impl LocalHandlesTestDereferenceLocalHandleTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        // Create a PersistentHandle to create the LocalHandle, and thus not have a
        // HandleScope present to override the LocalHandleScope.
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, phs = isolate.new_persistent_handles());
        let ph: Handle_2<HeapNumber> = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = isolate.factory().new_heap_number_young(42.0);
            phs.new_handle_handle(number)
        };
        rt::object!(
            local_heap = LocalHeap::construct(
                isolate.heap_mut(),
                ThreadKind::Background,
                unique_ptr::new_move(phs.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        let local_number = direct_handle_tagged_local_heap(ph.deref(), local_heap);
        let _cmp = 42.0 == local_number.value();
        rt::check!(_cmp, v8_fatal, c"42 == local_number->value()");
    }
}

pub static LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_local_handles_test_dereference_local_handle_test_test_info() {
    *LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"DereferenceLocalHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".p(), 103), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalHandlesTestDereferenceLocalHandleTest>(TestFactoryImpl::<LocalHandlesTestDereferenceLocalHandleTest>::new_local_handles_test_dereference_local_handle_test())).0).release().cast())
    };
}

impl LocalHandlesTestDereferenceLocalHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTestDereferenceLocalHandleTestVtable {
    pub destroy: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleTest),
    pub delete: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleTest),
    pub set_up: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleTest),
    pub tear_down: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleTest),
    pub test_body: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleTest),
    pub setup: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalHandlesTestDereferenceLocalHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalHandlesTestDereferenceLocalHandleTestVtable {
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
pub struct LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest, base: InternalTestWithIsolate);

impl LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        // Create a PersistentHandle to create the LocalHandle, and thus not have a
        // HandleScope present to override the LocalHandleScope.
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, phs = isolate.new_persistent_handles());
        let ph: Handle_2<HeapNumber> = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = isolate.factory().new_heap_number_young(42.0);
            phs.new_handle_handle(number)
        };
        rt::object!(
            local_heap = LocalHeap::construct(
                isolate.heap_mut(),
                ThreadKind::Background,
                unique_ptr::new_move(phs.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        let local_number = direct_handle_tagged_local_heap(ph.deref(), local_heap);
        let _cmp = 42.0 == local_number.value();
        rt::check!(_cmp, v8_fatal, c"42 == local_number->value()");
    }
}

pub static LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_FAILS_WHEN_DISALLOWED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_local_handles_test_dereference_local_handle_fails_when_disallowed_test_test_info() {
    *LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_FAILS_WHEN_DISALLOWED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LocalHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"DereferenceLocalHandleFailsWhenDisallowed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/local-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 125)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".p(), 125), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".p(), 125), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest>(TestFactoryImpl::<LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest>::new_local_handles_test_dereference_local_handle_fails_when_disallowed_test())).0).release().cast())
    };
}

impl LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_FAILS_WHEN_DISALLOWED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTestVtable {
    pub destroy: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest),
    pub delete: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest),
    pub set_up: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest),
    pub tear_down: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest),
    pub test_body: unsafe fn(*mut LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest),
    pub setup: unsafe fn(
        *mut LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_FAILS_WHEN_DISALLOWED_TEST_VTABLE: rt::Const<(
    rt::VTable<LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTestVtable {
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
