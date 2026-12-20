// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/local-handles-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_6b70, unique_ptr_82f8, unique_ptr_8ebc, unique_ptr_LocalHandlesThread,
    unique_ptr_PersistentHandles, unique_ptr_f7cd,
};
use crate::lib::__vector::vector::vector_Handle_HeapNumber;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::thread_kind;
use crate::src::copies::base::logging::CmpEQImpl_i32_f64;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::kHandleBlockSize;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_LocalHeap_ptr, handle_LocalHeap_ptr};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::unittests::copies::src::handles::handles::handle_Smi;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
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
        rt::local!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            (*this).heap_,
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        rt::local!(scope, LocalHandleScope);
        LocalHandleScope::ctor(scope, local_heap);
        let _scope = rt::guard(scope);
        let mut handles = vector_Handle_HeapNumber::new();
        let _handles = rt::guard(&raw mut handles);
        vector_Handle_HeapNumber::__Cr_reserve_usize_4df19(
            &raw mut handles,
            LocalHandlesThread_Run_kNumHandles as usize,
        );
        for _ in 0..LocalHandlesThread_Run_kNumHandles {
            let number = handle_LocalHeap_ptr::<HeapNumber>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<HeapNumber>(
                    HeapObject::FromAddress((*this).object_),
                    SourceLocation::CurrentIfDebug(),
                ),
                local_heap,
            );
            vector_Handle_HeapNumber::__Cr_push_back_T_7444b(&raw mut handles, number);
        }
        Semaphore::Signal((*this).sema_started_);
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_f2bfd(
            local_heap,
            LocalHandlesThread_Run_Lambda { this_: this },
        );
        let mut begin_1 = vector_Handle_HeapNumber::begin(&raw mut handles);
        let end_1 = vector_Handle_HeapNumber::end(&raw mut handles);
        while !__Cr_op_eq_T_T_bc68b::<Handle<HeapNumber>>(begin_1, end_1) {
            let handle = DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(*begin_1.op_deref());
            let _cmp = CmpEQImpl_f64_f64(
                42.0,
                HeapNumber::value(handle.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"42.0 == handle->value()");
            __wrap_iter::<*mut Handle<HeapNumber>>::__Cr_op_inc_0be8d(&raw mut begin_1);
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
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LocalHandlesTest_CreateLocalHandles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let object: usize = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number =
                DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<Factory>::NewHeapNumber::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    42.0,
                ));
            HeapObject::address(number.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
        };
        rt::local!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        rt::local!(sema_gc_finished, Semaphore);
        Semaphore::ctor(sema_gc_finished, 0);
        let _sema_gc_finished = rt::guard(sema_gc_finished);
        let p_1 = rt::operator_new(size_of::<LocalHandlesThread>()) as *mut LocalHandlesThread;
        LocalHandlesThread::ctor(p_1, Isolate::heap(isolate), object, sema_started, sema_gc_finished);
        let mut thread = unique_ptr_LocalHandlesThread::new_165(p_1);
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(sema_started);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        Semaphore::Signal(sema_gc_finished);
        Thread::Join(thread.op_arrow() as *mut Thread);
    }
}

pub static LocalHandlesTest_CreateLocalHandles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LocalHandlesTest_CreateLocalHandles_Test_test_info_() {
    *LocalHandlesTest_CreateLocalHandles_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f7cd);
            string::ctor_0(t_1.p(), c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        70,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                    70,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                    70,
                ),
                unique_ptr_f7cd::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LocalHandlesTest_CreateLocalHandles_Test>>(
                        TestFactoryImpl::<LocalHandlesTest_CreateLocalHandles_Test>::internal_new_2a09d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LocalHandlesTest_CreateLocalHandles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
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
        string::ctor_0(t_1.p(), c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    96,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                96,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                96,
            ),
            unique_ptr_82f8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test>,
                >(TestFactoryImpl::<
                    LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test,
                >::internal_new_419ad());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTest_CreateLocalHandlesWithoutLocalHandleScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_DereferenceLocalHandle_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LocalHandlesTest_DereferenceLocalHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Create a PersistentHandle to create the LocalHandle, and thus not have a
        // HandleScope present to override the LocalHandleScope.
        let mut phs = Isolate::NewPersistentHandles(isolate);
        let _phs = rt::guard(&raw mut phs);
        let ph: Handle<HeapNumber> = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = FactoryBase::<Factory>::NewHeapNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                42.0,
            );
            PersistentHandles::NewHandle_44::<HeapNumber>(phs.op_arrow(), number)
        };
        {
            rt::local!(local_heap, LocalHeap);
            LocalHeap::ctor(
                local_heap,
                Isolate::heap(isolate),
                thread_kind::kBackground,
                unique_ptr_PersistentHandles::new(&raw mut phs),
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _local_heap = rt::guard(local_heap);
            let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
            rt::local!(scope, LocalHandleScope);
            LocalHandleScope::ctor(scope, local_heap);
            let _scope = rt::guard(scope);
            let local_number =
                direct_handle_LocalHeap_ptr::<HeapNumber>(ph.internal_op_deref_const_a21ff(), local_heap);
            let _cmp = CmpEQImpl_i32_f64(
                42,
                HeapNumber::value(local_number.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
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
        string::ctor_0(t_1.p(), c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                103,
            ),
            unique_ptr_6b70::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LocalHandlesTest_DereferenceLocalHandle_Test>>(
                    TestFactoryImpl::<LocalHandlesTest_DereferenceLocalHandle_Test>::internal_new_30e1b1c064fbc2a8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTest_DereferenceLocalHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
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
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        // Create a PersistentHandle to create the LocalHandle, and thus not have a
        // HandleScope present to override the LocalHandleScope.
        let mut phs = Isolate::NewPersistentHandles(isolate);
        let _phs = rt::guard(&raw mut phs);
        let ph: Handle<HeapNumber> = {
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let number = FactoryBase::<Factory>::NewHeapNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                42.0,
            );
            PersistentHandles::NewHandle_44::<HeapNumber>(phs.op_arrow(), number)
        };
        {
            rt::local!(local_heap, LocalHeap);
            LocalHeap::ctor(
                local_heap,
                Isolate::heap(isolate),
                thread_kind::kBackground,
                unique_ptr_PersistentHandles::new(&raw mut phs),
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _local_heap = rt::guard(local_heap);
            let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
            rt::local!(scope, LocalHandleScope);
            LocalHandleScope::ctor(scope, local_heap);
            let _scope = rt::guard(scope);
            let local_number =
                direct_handle_LocalHeap_ptr::<HeapNumber>(ph.internal_op_deref_const_a21ff(), local_heap);
            let _cmp = CmpEQImpl_i32_f64(
                42,
                HeapNumber::value(local_number.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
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
        string::ctor_0(t_1.p(), c"LocalHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    125,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                125,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/local-handles-unittest.cc".as_ptr(),
                125,
            ),
            unique_ptr_8ebc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test>,
                >(TestFactoryImpl::<
                    LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test,
                >::internal_new_7b1cb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LocalHandlesTest_DereferenceLocalHandleFailsWhenDisallowed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
