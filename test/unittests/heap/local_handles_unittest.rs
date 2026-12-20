// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-handles-unittest.cc

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::thread_kind;
use crate::src::copies::base::logging::CmpEQImpl_i32_f64;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::kHandleBlockSize;
use crate::src::handles::handles::{DirectHandle_HeapNumber, HandleScope, Handle_HeapNumber};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::Cast_HeapNumber_HeapObject_Tagged;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Handle_HeapNumber_ptr, op_eq___wrap_iter_Handle_HeapNumber_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_185a, make_unique_854b, make_unique_b39e, make_unique_ce40, unique_ptr_6b70, unique_ptr_82f8,
    unique_ptr_8ebc, unique_ptr_LocalHandlesThread, unique_ptr_f7cd,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Handle_HeapNumber;
use crate::test_::unittests::copies::src::handles::handles::{direct_handle_HeapNumber, handle_HeapNumber, handle_Smi};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::test_utils::{internal_TestWithIsolate, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub object_: usize,
    pub sema_started_: *mut Semaphore,
    pub sema_gc_finished_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesThread_vtable {
    pub destroy: unsafe fn(*mut LocalHandlesThread),
    pub delete: unsafe fn(*mut LocalHandlesThread),
    pub Run: unsafe fn(*mut LocalHandlesThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut LocalHandlesThread),
    pub Dispatch: unsafe fn(*mut LocalHandlesThread),
}

pub static LocalHandlesThread_VTABLE: rt::Const<(rt::VTable<LocalHandlesThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LocalHandlesThread_vtable {
            destroy: LocalHandlesThread::dtor,
            delete: |p0| unsafe {
                LocalHandlesThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: LocalHandlesThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl LocalHandlesThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        object: usize,
        sema_started: *mut Semaphore,
        sema_gc_finished: *mut Semaphore,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const LocalHandlesThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).object_ = object;
        (*this).sema_started_ = sema_started;
        (*this).sema_gc_finished_ = sema_gc_finished;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::large!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_48cf(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        let mut scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor(&raw mut scope, local_heap);
        let _scope = rt::guard(&raw mut scope);
        let mut handles = vector_Handle_HeapNumber::new();
        let _handles = rt::guard(&raw mut handles);
        vector_Handle_HeapNumber::reserve(&raw mut handles, LocalHandlesThread_Run_kNumHandles as usize);
        for _ in 0..LocalHandlesThread_Run_kNumHandles {
            let number = handle_HeapNumber(
                Cast_HeapNumber_HeapObject_Tagged(
                    HeapObject::FromAddress((*this).object_),
                    SourceLocation::CurrentIfDebug(),
                ),
                local_heap,
            );
            vector_Handle_HeapNumber::__Cr_push_back_Handle_HeapNumber_ref_cb042(&raw mut handles, &raw const number);
        }
        Semaphore::Signal((*this).sema_started_);
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_f2bfd(
            local_heap,
            LocalHandlesThread_Run_Lambda { this_: this },
        );
        let mut begin_1 = vector_Handle_HeapNumber::begin(&raw mut handles);
        let end_1 = vector_Handle_HeapNumber::end(&raw mut handles);
        while !op_eq___wrap_iter_Handle_HeapNumber_ptr_ref(begin_1, end_1) {
            let handle = DirectHandle_HeapNumber::new_HeapNumber(*begin_1.op_deref());
            let _cmp = CmpEQImpl_f64_f64(42.0, HeapNumber::value(handle.op_arrow().op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"42.0 == handle->value()");
            __wrap_iter_Handle_HeapNumber_ptr::op_inc(&raw mut begin_1);
        }
    }
}

pub const LocalHandlesThread_Run_kNumHandles: i32 = kHandleBlockSize * 2 + kHandleBlockSize / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesThread_Run_Lambda {
    pub this_: *mut LocalHandlesThread,
}

impl LocalHandlesThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::Wait((*(*this).this_).sema_gc_finished_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_CreateLocalHandles_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_CreateLocalHandles_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHandlesTest_CreateLocalHandles_Test),
    pub delete: unsafe fn(*mut LocalHandlesTest_CreateLocalHandles_Test),
    pub SetUp: unsafe fn(*mut LocalHandlesTest_CreateLocalHandles_Test),
    pub TearDown: unsafe fn(*mut LocalHandlesTest_CreateLocalHandles_Test),
    pub TestBody: unsafe fn(*mut LocalHandlesTest_CreateLocalHandles_Test),
    pub Setup: unsafe fn(*mut LocalHandlesTest_CreateLocalHandles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHandlesTest_CreateLocalHandles_Test_VTABLE: rt::Const<(
    rt::VTable<LocalHandlesTest_CreateLocalHandles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalHandlesTest_CreateLocalHandles_Test_vtable {
        destroy: LocalHandlesTest_CreateLocalHandles_Test::dtor,
        delete: |p0| unsafe {
            LocalHandlesTest_CreateLocalHandles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalHandlesTest_CreateLocalHandles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalHandlesTest_CreateLocalHandles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LocalHandlesTest_CreateLocalHandles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut object: usize = kNullAddress;
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = DirectHandle_HeapNumber::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                42.0,
            ));
            object = HeapObject::address(&raw const (*number.op_arrow().op_arrow().op_arrow()).base.base);
        }
        rt::large!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        rt::large!(sema_gc_finished, Semaphore);
        Semaphore::ctor(sema_gc_finished, 0);
        let _sema_gc_finished = rt::guard(sema_gc_finished);
        let p_1 = rt::operator_new(size_of::<LocalHandlesThread>()) as *mut LocalHandlesThread;
        LocalHandlesThread::ctor(p_1, Isolate::heap(isolate), object, sema_started, sema_gc_finished);
        let mut thread = unique_ptr_LocalHandlesThread::new_fca7(p_1);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(sema_started);
        v8_TestWithIsolate::InvokeMajorGC(this as *mut v8_TestWithIsolate, std::ptr::null_mut::<Isolate>());
        Semaphore::Signal(sema_gc_finished);
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static LocalHandlesTest_CreateLocalHandles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalHandlesTest_CreateLocalHandles_Test_test_info_() {
    *LocalHandlesTest_CreateLocalHandles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7cd);
        string::ctor_0(t_1.p(), c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CreateLocalHandles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                70,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_f7cd::release({
                *t_4.p() = make_unique_b39e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTest_CreateLocalHandles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test),
    pub delete: unsafe fn(*mut LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test),
    pub SetUp: unsafe fn(*mut LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test),
    pub TearDown: unsafe fn(*mut LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test),
    pub TestBody: unsafe fn(*mut LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test),
    pub Setup: unsafe fn(
        *mut LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_VTABLE: rt::Const<(
    rt::VTable<LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_vtable {
        destroy: LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test::dtor,
        delete: |p0| unsafe {
            LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        handle_Smi(Smi::FromInt(17), Isolate::main_thread_local_heap(isolate));
    }
}

pub static LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_test_info_() {
    *LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82f8);
        string::ctor_0(t_1.p(), c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CreateLocalHandlesWithoutLocalHandleScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                96,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_82f8::release({
                *t_4.p() = make_unique_ce40();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_DereferenceLocalHandle_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_DereferenceLocalHandle_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandle_Test),
    pub delete: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandle_Test),
    pub SetUp: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandle_Test),
    pub TearDown: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandle_Test),
    pub TestBody: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandle_Test),
    pub Setup: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHandlesTest_DereferenceLocalHandle_Test_VTABLE: rt::Const<(
    rt::VTable<LocalHandlesTest_DereferenceLocalHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalHandlesTest_DereferenceLocalHandle_Test_vtable {
        destroy: LocalHandlesTest_DereferenceLocalHandle_Test::dtor,
        delete: |p0| unsafe {
            LocalHandlesTest_DereferenceLocalHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalHandlesTest_DereferenceLocalHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalHandlesTest_DereferenceLocalHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LocalHandlesTest_DereferenceLocalHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        // Create a PersistentHandle to create the LocalHandle, and thus not have a
        // HandleScope present to override the LocalHandleScope.
        let mut phs = Isolate::NewPersistentHandles(isolate);
        let _phs = rt::guard(&raw mut phs);
        let mut ph = Handle_HeapNumber::new();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number =
                FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 42.0);
            ph = PersistentHandles::NewHandle_HeapNumber(phs.op_arrow(), number);
        }
        {
            rt::large!(local_heap, LocalHeap);
            LocalHeap::ctor(
                local_heap,
                Isolate::heap(isolate),
                thread_kind::kBackground,
                unique_ptr_PersistentHandles::new(&raw mut phs),
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _local_heap = rt::guard(local_heap);
            let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
            let mut scope = rt::room!(LocalHandleScope);
            LocalHandleScope::ctor(&raw mut scope, local_heap);
            let _scope = rt::guard(&raw mut scope);
            let local_number = direct_handle_HeapNumber(ph.op_deref(), local_heap);
            let _cmp = CmpEQImpl_i32_f64(42, HeapNumber::value(local_number.op_arrow().op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"42 == local_number->value()");
        }
    }
}

pub static LocalHandlesTest_DereferenceLocalHandle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalHandlesTest_DereferenceLocalHandle_Test_test_info_() {
    *LocalHandlesTest_DereferenceLocalHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b70);
        string::ctor_0(t_1.p(), c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DereferenceLocalHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                103,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_6b70::release({
                *t_4.p() = make_unique_185a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTest_DereferenceLocalHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_vtable {
    pub destroy: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test),
    pub delete: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test),
    pub SetUp: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test),
    pub TearDown: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test),
    pub TestBody: unsafe fn(*mut LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test),
    pub Setup: unsafe fn(
        *mut LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_VTABLE: rt::Const<(
    rt::VTable<LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_vtable {
        destroy: LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test::dtor,
        delete: |p0| unsafe {
            LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        // Create a PersistentHandle to create the LocalHandle, and thus not have a
        // HandleScope present to override the LocalHandleScope.
        let mut phs = Isolate::NewPersistentHandles(isolate);
        let _phs = rt::guard(&raw mut phs);
        let mut ph = Handle_HeapNumber::new();
        {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number =
                FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 42.0);
            ph = PersistentHandles::NewHandle_HeapNumber(phs.op_arrow(), number);
        }
        {
            rt::large!(local_heap, LocalHeap);
            LocalHeap::ctor(
                local_heap,
                Isolate::heap(isolate),
                thread_kind::kBackground,
                unique_ptr_PersistentHandles::new(&raw mut phs),
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _local_heap = rt::guard(local_heap);
            let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
            let mut scope = rt::room!(LocalHandleScope);
            LocalHandleScope::ctor(&raw mut scope, local_heap);
            let _scope = rt::guard(&raw mut scope);
            let local_number = direct_handle_HeapNumber(ph.op_deref(), local_heap);
            let _cmp = CmpEQImpl_i32_f64(42, HeapNumber::value(local_number.op_arrow().op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"42 == local_number->value()");
        }
    }
}

pub static LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_test_info_() {
    *LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ebc);
        string::ctor_0(t_1.p(), c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DereferenceLocalHandleFailsWhenDisallowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    125,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                125,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                125,
            ),
            unique_ptr_8ebc::release({
                *t_4.p() = make_unique_854b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
