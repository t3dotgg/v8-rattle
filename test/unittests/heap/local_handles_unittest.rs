// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-handles-unittest.cc

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    Delete, UniquePtrLocalHandlesTestCreateLocalHandlesTest,
    UniquePtrLocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest,
    UniquePtrLocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest,
    UniquePtrLocalHandlesTestDereferenceLocalHandleTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorHeapNumberHandle;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::ThreadKind;
use crate::src::copies::base::logging;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::Call;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged_local_heap, handle_local_heap};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedSmi};
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub object: usize,
    pub sema_started: *mut Semaphore,
    pub sema_gc_finished: *mut Semaphore,
}

impl LocalHandlesThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LocalHandlesThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

rt::forward!(LocalHandlesThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LocalHandlesThread {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        object: usize,
        sema_started: *mut Semaphore,
        sema_gc_finished: *mut Semaphore,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = rt::table!(LOCAL_HANDLES_THREAD_VTABLE);
        (*this).heap = heap;
        (*this).object = object;
        (*this).sema_started = sema_started;
        (*this).sema_gc_finished = sema_gc_finished;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>()
                ),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        rt::scoped!(VectorHeapNumberHandle, handles = VectorHeapNumberHandle::new());
        VectorHeapNumberHandle::reserve(&raw mut handles, NUM_HANDLES as usize);
        for _ in 0..NUM_HANDLES {
            let number = handle_local_heap::<Tagged<HeapNumber>, HeapNumber>(
                cast::<TaggedHeapObject, Tagged<HeapNumber>, HeapNumber, HeapObject>(HeapObject::from_address(
                    (*this).object,
                )),
                local_heap,
            );
            VectorHeapNumberHandle::push_back_copy(&raw mut handles, number);
        }
        Semaphore::signal((*this).sema_started);
        LocalHeap::execute_while_parked::<LocalHandlesThreadRunClosure>(
            local_heap,
            LocalHandlesThreadRunClosure { this_: this },
        );
        let mut begin = VectorHeapNumberHandle::begin_mut(&raw mut handles);
        let end = VectorHeapNumberHandle::end_mut(&raw mut handles);
        while !eq_wrap_iter::<Handle<HeapNumber>>(begin, end) {
            let handle = DirectHandle::<HeapNumber>::from_handle(*begin.deref());
            let _cmp = cmp_eq_impl_f64(42.0, HeapNumber::value(handle.arrow().arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"42.0 == handle->value()");
            __wrap_iter::<*mut Handle<HeapNumber>>::inc(&raw mut begin);
        }
    }
}

pub const NUM_HANDLES: i32 = HANDLE_BLOCK_SIZE * 2 + HANDLE_BLOCK_SIZE / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesThreadRunClosure {
    pub this_: *mut LocalHandlesThread,
}

impl LocalHandlesThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::wait((*(*this).this_).sema_gc_finished); }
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
        type_info: std::ptr::null(),
        slots: LocalHandlesThreadVtable {
            destroy: LocalHandlesThread::destroy,
            delete: |p0| unsafe {
                LocalHandlesThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: LocalHandlesThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

rt::forward!(LocalHandlesThreadRunClosure as Call: call(this: *const Self) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTestCreateLocalHandlesTest {
    pub base: InternalTestWithIsolate,
}

impl LocalHandlesTestCreateLocalHandlesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let object: usize = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                42.0,
            ));
            HeapObject::address(number.arrow().arrow().arrow() as *const HeapObject)
        };
        rt::object!(sema_started = Semaphore::construct(0));
        rt::object!(sema_gc_finished = Semaphore::construct(0));
        let p = rt::operator_new(size_of::<LocalHandlesThread>()) as *mut LocalHandlesThread;
        LocalHandlesThread::construct(p, Isolate::heap_mut(isolate), object, sema_started, sema_gc_finished);
        rt::scoped!(unique_ptr<LocalHandlesThread, default_delete<LocalHandlesThread>>, thread = unique_ptr::<LocalHandlesThread, default_delete<LocalHandlesThread>>::with_p(p));
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(sema_started);
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<Isolate>());
        Semaphore::signal(sema_gc_finished);
        Thread::join(thread.arrow() as *mut Thread);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CreateLocalHandles".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 70)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(), 70), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(), 70), UniquePtrLocalHandlesTestCreateLocalHandlesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LocalHandlesTestCreateLocalHandlesTest>, UniquePtrLocalHandlesTestCreateLocalHandlesTest>(TestFactoryImpl::<LocalHandlesTestCreateLocalHandlesTest>::new_local_handles_test_create_local_handles_test())).0) as *mut TestFactoryBase)
    };
}

impl LocalHandlesTestCreateLocalHandlesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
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
    type_info: std::ptr::null(),
    slots: LocalHandlesTestCreateLocalHandlesTestVtable {
        destroy: LocalHandlesTestCreateLocalHandlesTest::destroy,
        delete: |p0| unsafe {
            LocalHandlesTestCreateLocalHandlesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalHandlesTestCreateLocalHandlesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest {
    pub base: InternalTestWithIsolate,
}

impl LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        handle_local_heap::<TaggedSmi, Smi>(Smi::from_int(17), Isolate::main_thread_local_heap(isolate));
    }
}

pub static LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_WITHOUT_LOCAL_HANDLE_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_local_handles_test_create_local_handles_without_local_handle_scope_test_test_info() {
    *LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_WITHOUT_LOCAL_HANDLE_SCOPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CreateLocalHandlesWithoutLocalHandleScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                96,
            ))
            .0,
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                96,
            ),
            UniquePtrLocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest>,
                        UniquePtrLocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest,
                    >(TestFactoryImpl::<
                        LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest,
                    >::new_local_handles_test_create_local_handles_without_local_handle_scope_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(LOCAL_HANDLES_TEST_CREATE_LOCAL_HANDLES_WITHOUT_LOCAL_HANDLE_SCOPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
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
    type_info: std::ptr::null(),
    slots: LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTestVtable {
        destroy: LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest::destroy,
        delete: |p0| unsafe {
            LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalHandlesTestCreateLocalHandlesWithoutLocalHandleScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTestDereferenceLocalHandleTest {
    pub base: InternalTestWithIsolate,
}

impl LocalHandlesTestDereferenceLocalHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Create a PersistentHandle to create the LocalHandle, and thus not have a
        // HandleScope present to override the LocalHandleScope.
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, phs = Isolate::new_persistent_handles(isolate));
        let ph: Handle<HeapNumber> = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                42.0,
            );
            PersistentHandles::new_handle_handle::<HeapNumber>(phs.arrow(), number)
        };
        {
            rt::object!(
                local_heap = LocalHeap::construct(
                    Isolate::heap_mut(isolate),
                    ThreadKind::Background,
                    unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut phs),
                    Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
                )
            );
            let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
            rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
            let local_number = direct_handle_tagged_local_heap::<HeapNumber>(ph.deref(), local_heap);
            let _cmp = logging::cmp_eq_impl_f64(42, HeapNumber::value(local_number.arrow().arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"42 == local_number->value()");
        }
    }
}

pub static LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_local_handles_test_dereference_local_handle_test_test_info() {
    *LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DereferenceLocalHandle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 103)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(), 103), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(), 103), UniquePtrLocalHandlesTestDereferenceLocalHandleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LocalHandlesTestDereferenceLocalHandleTest>, UniquePtrLocalHandlesTestDereferenceLocalHandleTest>(TestFactoryImpl::<LocalHandlesTestDereferenceLocalHandleTest>::new_local_handles_test_dereference_local_handle_test())).0) as *mut TestFactoryBase)
    };
}

impl LocalHandlesTestDereferenceLocalHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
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
    type_info: std::ptr::null(),
    slots: LocalHandlesTestDereferenceLocalHandleTestVtable {
        destroy: LocalHandlesTestDereferenceLocalHandleTest::destroy,
        delete: |p0| unsafe {
            LocalHandlesTestDereferenceLocalHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalHandlesTestDereferenceLocalHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest {
    pub base: InternalTestWithIsolate,
}

impl LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Create a PersistentHandle to create the LocalHandle, and thus not have a
        // HandleScope present to override the LocalHandleScope.
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, phs = Isolate::new_persistent_handles(isolate));
        let ph: Handle<HeapNumber> = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                42.0,
            );
            PersistentHandles::new_handle_handle::<HeapNumber>(phs.arrow(), number)
        };
        {
            rt::object!(
                local_heap = LocalHeap::construct(
                    Isolate::heap_mut(isolate),
                    ThreadKind::Background,
                    unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut phs),
                    Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
                )
            );
            let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
            rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
            let local_number = direct_handle_tagged_local_heap::<HeapNumber>(ph.deref(), local_heap);
            let _cmp = logging::cmp_eq_impl_f64(42, HeapNumber::value(local_number.arrow().arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"42 == local_number->value()");
        }
    }
}

pub static LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_FAILS_WHEN_DISALLOWED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_local_handles_test_dereference_local_handle_fails_when_disallowed_test_test_info() {
    *LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_FAILS_WHEN_DISALLOWED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DereferenceLocalHandleFailsWhenDisallowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                125,
            ))
            .0,
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                125,
            ),
            UniquePtrLocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest>,
                        UniquePtrLocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest,
                    >(TestFactoryImpl::<
                        LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest,
                    >::new_local_handles_test_dereference_local_handle_fails_when_disallowed_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(LOCAL_HANDLES_TEST_DEREFERENCE_LOCAL_HANDLE_FAILS_WHEN_DISALLOWED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }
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
    type_info: std::ptr::null(),
    slots: LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTestVtable {
        destroy: LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest::destroy,
        delete: |p0| unsafe {
            LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LocalHandlesTestDereferenceLocalHandleFailsWhenDisallowedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
