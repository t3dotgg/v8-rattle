// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/persistent-handles-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::{GarbageCollector, thread_kind};
use crate::src::copies::base::logging::{
    CmpEQImpl_i32_f64, CmpEQImpl_u32_i32, CmpEQImpl_usize_i32, CmpEQImpl_usize_ptr_usize_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::{HandleScopeImplementer, kHandleBlockSize};
use crate::src::handles::handles::{
    DirectHandle_HeapNumber, DirectHandle_String_, HandleScope, Handle_HeapNumber, Handle_Object, Handle_String_,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapNumber, Tagged_Object};
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Handle_HeapNumber_ptr, op_eq___wrap_iter_Handle_HeapNumber_ptr_ref,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_7f51_712_a7f51, __Cr_unique_ptr_ff11_9ff11, make_unique_2ed2, make_unique_3d65, make_unique_624d,
    make_unique_6673, make_unique_d7e5, make_unique_e3dd, unique_ptr_013b, unique_ptr_1380, unique_ptr_830b,
    unique_ptr_PersistentHandlesThread, unique_ptr_a535, unique_ptr_ece8, unique_ptr_fc6a,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Handle_HeapNumber;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_bc5f, CmpNEImpl_usize_ptr_usize_ptr};
use crate::test_::unittests::copies::src::handles::handles::{
    direct_handle_ReadOnly_InternalizedString, handle_ReadOnly_InternalizedString,
};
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
pub struct PersistentHandlesTest_OrderOfBlocks_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_OrderOfBlocks_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTest_OrderOfBlocks_Test),
    pub delete: unsafe fn(*mut PersistentHandlesTest_OrderOfBlocks_Test),
    pub SetUp: unsafe fn(*mut PersistentHandlesTest_OrderOfBlocks_Test),
    pub TearDown: unsafe fn(*mut PersistentHandlesTest_OrderOfBlocks_Test),
    pub TestBody: unsafe fn(*mut PersistentHandlesTest_OrderOfBlocks_Test),
    pub Setup: unsafe fn(*mut PersistentHandlesTest_OrderOfBlocks_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentHandlesTest_OrderOfBlocks_Test_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTest_OrderOfBlocks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PersistentHandlesTest_OrderOfBlocks_Test_vtable {
        destroy: PersistentHandlesTest_OrderOfBlocks_Test::dtor,
        delete: |p0| unsafe {
            PersistentHandlesTest_OrderOfBlocks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PersistentHandlesTest_OrderOfBlocks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PersistentHandlesTest_OrderOfBlocks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const PersistentHandlesTest_OrderOfBlocks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let heap = Isolate::heap(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        handle_ReadOnly_InternalizedString(ReadOnlyRoots::new(heap).empty_string(), isolate);
        let data = Isolate::handle_scope_data(isolate);
        let mut next = std::ptr::null_mut::<usize>();
        let mut limit = std::ptr::null_mut::<usize>();
        let mut first_empty = DirectHandle_String_::new();
        let mut last_empty = DirectHandle_String_::new();
        let mut ph = unique_ptr_PersistentHandles::new_98e8();
        let _ph = rt::guard(&raw mut ph);
        {
            let mut persistent_scope = rt::room!(PersistentHandlesScope);
            PersistentHandlesScope::ctor(&raw mut persistent_scope, isolate);
            let _persistent_scope = rt::guard(&raw mut persistent_scope);
            // fill block
            first_empty = DirectHandle_String_::new_ReadOnly_InternalizedString(
                direct_handle_ReadOnly_InternalizedString(ReadOnlyRoots::new(heap).empty_string(), isolate),
            );
            while (*data).next < (*data).limit {
                handle_ReadOnly_InternalizedString(ReadOnlyRoots::new(heap).empty_string(), isolate);
            }
            // add second block and two more handles on it
            handle_ReadOnly_InternalizedString(ReadOnlyRoots::new(heap).empty_string(), isolate);
            last_empty = DirectHandle_String_::new_ReadOnly_InternalizedString(
                direct_handle_ReadOnly_InternalizedString(ReadOnlyRoots::new(heap).empty_string(), isolate),
            );
            // remember next and limit in second block
            next = (*data).next;
            limit = (*data).limit;
            unique_ptr_PersistentHandles::op_assign(
                &raw mut ph,
                &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0,
            );
        }
        let _cmp = CmpEQImpl_usize_ptr_usize_ptr((*ph.op_arrow()).block_next_, next);
        rt::check!(_cmp, V8_Fatal, c"ph->block_next_ == next");
        let _cmp = CmpEQImpl_usize_ptr_usize_ptr((*ph.op_arrow()).block_limit_, limit);
        rt::check!(_cmp, V8_Fatal, c"ph->block_limit_ == limit");
        let _cmp = CmpEQImpl_u32_i32(String_::length(first_empty.op_arrow().op_arrow().op_arrow()), 0);
        rt::check!(_cmp, V8_Fatal, c"first_empty->length() == 0");
        let _cmp = CmpEQImpl_u32_i32(String_::length(last_empty.op_arrow().op_arrow().op_arrow()), 0);
        rt::check!(_cmp, V8_Fatal, c"last_empty->length() == 0");
        let _cmp = CmpEQImpl_bc5f(first_empty.op_deref(), last_empty.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*first_empty == *last_empty");
    }
}

pub static PersistentHandlesTest_OrderOfBlocks_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PersistentHandlesTest_OrderOfBlocks_Test_test_info_() {
    *PersistentHandlesTest_OrderOfBlocks_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_830b);
        string::ctor_0(t_1.p(), c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderOfBlocks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                17,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_830b::release({
                *t_4.p() = make_unique_3d65();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTest_OrderOfBlocks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CounterDummyVisitor {
    pub base: RootVisitor,
    pub counter: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CounterDummyVisitor_vtable {
    pub destroy: unsafe fn(*mut CounterDummyVisitor),
    pub delete: unsafe fn(*mut CounterDummyVisitor),
    pub VisitRootPointers: unsafe fn(*mut CounterDummyVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut CounterDummyVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut CounterDummyVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut CounterDummyVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut CounterDummyVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const CounterDummyVisitor) -> GarbageCollector,
}

pub static CounterDummyVisitor_VTABLE: rt::Const<(rt::VTable<CounterDummyVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CounterDummyVisitor_vtable {
            destroy: CounterDummyVisitor::dtor,
            delete: |p0| unsafe {
                CounterDummyVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                CounterDummyVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl CounterDummyVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), counter: 0 };
        this.base.vptr = &raw const CounterDummyVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        (*this).counter = (*this).counter.wrapping_add(end.base.op_sub_SlotBase_FullObjectSlot_usize_8_ref(start.base));
    }
}

pub unsafe fn count_handles(isolate: *mut Isolate) -> usize {
    let mut visitor = CounterDummyVisitor::new();
    HandleScopeImplementer::Iterate(Isolate::handle_scope_implementer(isolate), &raw mut visitor as *mut RootVisitor);
    visitor.counter
}

pub unsafe fn count_handles_PersistentHandles_ptr(ph: *mut PersistentHandles) -> usize {
    let mut visitor = CounterDummyVisitor::new();
    PersistentHandles::Iterate(ph, &raw mut visitor as *mut RootVisitor);
    visitor.counter
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_Iterate_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_Iterate_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTest_Iterate_Test),
    pub delete: unsafe fn(*mut PersistentHandlesTest_Iterate_Test),
    pub SetUp: unsafe fn(*mut PersistentHandlesTest_Iterate_Test),
    pub TearDown: unsafe fn(*mut PersistentHandlesTest_Iterate_Test),
    pub TestBody: unsafe fn(*mut PersistentHandlesTest_Iterate_Test),
    pub Setup: unsafe fn(*mut PersistentHandlesTest_Iterate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentHandlesTest_Iterate_Test_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTest_Iterate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PersistentHandlesTest_Iterate_Test_vtable {
        destroy: PersistentHandlesTest_Iterate_Test::dtor,
        delete: |p0| unsafe {
            PersistentHandlesTest_Iterate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PersistentHandlesTest_Iterate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PersistentHandlesTest_Iterate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const PersistentHandlesTest_Iterate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let heap = Isolate::heap(isolate);
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(
            isolate as *mut crate::include::v8_isolate::Isolate,
        ));
        let data = Isolate::handle_scope_data(isolate);
        let handles_in_empty_scope = count_handles(isolate);
        let init = Handle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new(heap).empty_string().base.base.base),
            isolate,
        );
        let old_limit = (*data).limit;
        let _cmp = CmpEQImpl_usize_usize(count_handles(isolate), handles_in_empty_scope.wrapping_add(1));
        rt::check!(_cmp, V8_Fatal, c"count_handles(isolate) == handles_in_empty_scope + 1");
        let mut ph = unique_ptr_PersistentHandles::new_98e8();
        let _ph = rt::guard(&raw mut ph);
        let mut verify_handle = Handle_String_::new();
        {
            let mut persistent_scope = rt::room!(PersistentHandlesScope);
            PersistentHandlesScope::ctor(&raw mut persistent_scope, isolate);
            let _persistent_scope = rt::guard(&raw mut persistent_scope);
            verify_handle = Handle_String_::new_ReadOnly_InternalizedString(handle_ReadOnly_InternalizedString(
                ReadOnlyRoots::new(heap).empty_string(),
                isolate,
            ));
            let _cmp = CmpNEImpl_usize_ptr_usize_ptr(old_limit, (*data).limit);
            rt::check!(_cmp, V8_Fatal, c"old_limit != data->limit");
            let _cmp = CmpEQImpl_usize_usize(count_handles(isolate), handles_in_empty_scope.wrapping_add(2));
            rt::check!(_cmp, V8_Fatal, c"count_handles(isolate) == handles_in_empty_scope + 2");
            unique_ptr_PersistentHandles::op_assign(
                &raw mut ph,
                &mut rt::scoped(PersistentHandlesScope::Detach(&raw mut persistent_scope)).0,
            );
        }
        PersistentHandles::NewHandle_ReadOnly_InternalizedString(
            ph.op_arrow(),
            ReadOnlyRoots::new(heap).empty_string(),
        );
        let _cmp = CmpEQImpl_usize_i32(count_handles_PersistentHandles_ptr(ph.get()), 2);
        rt::check!(_cmp, V8_Fatal, c"count_handles(ph.get()) == 2");
        let _cmp = CmpEQImpl_usize_usize(count_handles(isolate), handles_in_empty_scope.wrapping_add(1));
        rt::check!(_cmp, V8_Fatal, c"count_handles(isolate) == handles_in_empty_scope + 1");
    }
}

pub static PersistentHandlesTest_Iterate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PersistentHandlesTest_Iterate_Test_test_info_() {
    *PersistentHandlesTest_Iterate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_013b);
        string::ctor_0(t_1.p(), c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Iterate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                81,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_013b::release({
                *t_4.p() = __Cr_make_unique_7f51_712_a7f51();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTest_Iterate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

pub const kNumHandles: i32 = kHandleBlockSize * 2 + kHandleBlockSize / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesThread {
    pub base: Thread,
    pub heap_: *mut Heap,
    pub handles_: vector_Handle_HeapNumber,
    pub ph_: unique_ptr_PersistentHandles,
    pub number_: Tagged_HeapNumber,
    pub sema_started_: *mut Semaphore,
    pub sema_gc_finished_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesThread_vtable {
    pub destroy: unsafe fn(*mut PersistentHandlesThread),
    pub delete: unsafe fn(*mut PersistentHandlesThread),
    pub Run: unsafe fn(*mut PersistentHandlesThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut PersistentHandlesThread),
    pub Dispatch: unsafe fn(*mut PersistentHandlesThread),
}

pub static PersistentHandlesThread_VTABLE: rt::Const<(rt::VTable<PersistentHandlesThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentHandlesThread_vtable {
            destroy: PersistentHandlesThread::dtor,
            delete: |p0| unsafe {
                PersistentHandlesThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: PersistentHandlesThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl PersistentHandlesThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::dtor(&raw mut (*this).ph_);
        vector_Handle_HeapNumber::dtor(&raw mut (*this).handles_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        handles: *mut vector_Handle_HeapNumber,
        mut ph: unique_ptr_PersistentHandles,
        number: Tagged_HeapNumber,
        sema_started: *mut Semaphore,
        sema_gc_finished: *mut Semaphore,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = &raw const PersistentHandlesThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).handles_ = vector_Handle_HeapNumber::new_vector_Handle_HeapNumber_ref(handles);
        (*this).ph_ = unique_ptr_PersistentHandles::new(&raw mut ph);
        (*this).number_ = number;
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
            unique_ptr_PersistentHandles::new(&raw mut (*this).ph_),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_heap));
        let mut scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor(&raw mut scope, local_heap);
        let _scope = rt::guard(&raw mut scope);
        for _ in 0..kNumHandles {
            vector_Handle_HeapNumber::__Cr_push_back_Handle_HeapNumber_ref_9bbeb(
                &raw mut (*this).handles_,
                &mut LocalHeap::NewPersistentHandle_HeapNumber(local_heap, (*this).number_),
            );
        }
        Semaphore::Signal((*this).sema_started_);
        LocalHeap::internal_ExecuteWhileParked_Lambda_Lambda_87_1c0a9(
            local_heap,
            PersistentHandlesThread_Run_Lambda { this_: this },
        );
        let mut begin_1 = vector_Handle_HeapNumber::begin(&raw mut (*this).handles_);
        let end_1 = vector_Handle_HeapNumber::end(&raw mut (*this).handles_);
        while !op_eq___wrap_iter_Handle_HeapNumber_ptr_ref(begin_1, end_1) {
            let handle = DirectHandle_HeapNumber::new_HeapNumber(*begin_1.op_deref());
            let _cmp = CmpEQImpl_f64_f64(42.0, HeapNumber::value(handle.op_arrow().op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"42.0 == handle->value()");
            __wrap_iter_Handle_HeapNumber_ptr::op_inc(&raw mut begin_1);
        }
        let _cmp = CmpEQImpl_usize_i32(vector_Handle_HeapNumber::size(&raw const (*this).handles_), kNumHandles * 2);
        rt::check!(_cmp, V8_Fatal, c"handles_.size() == kNumHandles * 2");
        rt::check!(!(*this).ph_.to_bool(), V8_Fatal, c"!ph_");
        unique_ptr_PersistentHandles::op_assign(
            &raw mut (*this).ph_,
            &mut rt::scoped(LocalHeap::DetachPersistentHandles(local_heap)).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesThread_Run_Lambda {
    pub this_: *mut PersistentHandlesThread,
}

impl PersistentHandlesThread_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::Wait((*(*this).this_).sema_gc_finished_); }
}

impl PersistentHandlesThread {
    #[inline]
    pub unsafe fn DetachPersistentHandles(this: *mut Self) -> unique_ptr_PersistentHandles {
        rt::check!((*this).ph_.to_bool(), V8_Fatal, c"ph_");
        unique_ptr_PersistentHandles::new(&raw mut (*this).ph_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_CreatePersistentHandles_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_CreatePersistentHandles_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTest_CreatePersistentHandles_Test),
    pub delete: unsafe fn(*mut PersistentHandlesTest_CreatePersistentHandles_Test),
    pub SetUp: unsafe fn(*mut PersistentHandlesTest_CreatePersistentHandles_Test),
    pub TearDown: unsafe fn(*mut PersistentHandlesTest_CreatePersistentHandles_Test),
    pub TestBody: unsafe fn(*mut PersistentHandlesTest_CreatePersistentHandles_Test),
    pub Setup:
        unsafe fn(*mut PersistentHandlesTest_CreatePersistentHandles_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentHandlesTest_CreatePersistentHandles_Test_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTest_CreatePersistentHandles_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PersistentHandlesTest_CreatePersistentHandles_Test_vtable {
        destroy: PersistentHandlesTest_CreatePersistentHandles_Test::dtor,
        delete: |p0| unsafe {
            PersistentHandlesTest_CreatePersistentHandles_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PersistentHandlesTest_CreatePersistentHandles_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PersistentHandlesTest_CreatePersistentHandles_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const PersistentHandlesTest_CreatePersistentHandles_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ph =
            Isolate::NewPersistentHandles(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let _ph = rt::guard(&raw mut ph);
        let mut handles = vector_Handle_HeapNumber::new();
        let _handles = rt::guard(&raw mut handles);
        let _handle_scope =
            rt::scoped(HandleScope::new(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)));
        let number = FactoryBase_Factory::NewHeapNumber_0(
            Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                as *mut FactoryBase_Factory,
            42.0,
        );
        for _ in 0..kNumHandles {
            vector_Handle_HeapNumber::__Cr_push_back_Handle_HeapNumber_ref_9bbeb(
                &raw mut handles,
                &mut PersistentHandles::NewHandle_HeapNumber(ph.op_arrow(), number),
            );
        }
        rt::large!(sema_started, Semaphore);
        Semaphore::ctor(sema_started, 0);
        let _sema_started = rt::guard(sema_started);
        rt::large!(sema_gc_finished, Semaphore);
        Semaphore::ctor(sema_gc_finished, 0);
        let _sema_gc_finished = rt::guard(sema_gc_finished);
        // pass persistent handles to background thread
        let mut thread: unique_ptr_PersistentHandlesThread = {
            rt::temp!(t_2, vector_Handle_HeapNumber);
            let p_1 = rt::operator_new(size_of::<PersistentHandlesThread>()) as *mut PersistentHandlesThread;
            PersistentHandlesThread::ctor(
                p_1,
                Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
                {
                    *t_2.p() = vector_Handle_HeapNumber::new_vector_Handle_HeapNumber_ref(&raw mut handles);
                    t_2.live()
                },
                unique_ptr_PersistentHandles::new(&raw mut ph),
                number.op_deref(),
                sema_started,
                sema_gc_finished,
            );
            unique_ptr_PersistentHandlesThread::new_ed24(p_1)
        };
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(thread.op_arrow() as *mut Thread), V8_Fatal, c"thread->Start()");
        Semaphore::Wait(sema_started);
        v8_TestWithIsolate::InvokeMajorGC(this as *mut v8_TestWithIsolate, std::ptr::null_mut::<Isolate>());
        Semaphore::Signal(sema_gc_finished);
        Thread::Join(thread.op_arrow() as *mut Thread);
        // get persistent handles back to main thread
        unique_ptr_PersistentHandles::op_assign(
            &raw mut ph,
            &mut rt::scoped(PersistentHandlesThread::DetachPersistentHandles(thread.op_arrow())).0,
        );
        PersistentHandles::NewHandle_HeapNumber(ph.op_arrow(), number);
    }
}

pub static PersistentHandlesTest_CreatePersistentHandles_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PersistentHandlesTest_CreatePersistentHandles_Test_test_info_() {
    *PersistentHandlesTest_CreatePersistentHandles_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc6a);
        string::ctor_0(t_1.p(), c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CreatePersistentHandles".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                169,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_fc6a::release({
                *t_4.p() = make_unique_d7e5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTest_CreatePersistentHandles_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_DereferencePersistentHandle_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_DereferencePersistentHandle_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandle_Test),
    pub delete: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandle_Test),
    pub SetUp: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandle_Test),
    pub TearDown: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandle_Test),
    pub TestBody: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandle_Test),
    pub Setup: unsafe fn(
        *mut PersistentHandlesTest_DereferencePersistentHandle_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentHandlesTest_DereferencePersistentHandle_Test_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTest_DereferencePersistentHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PersistentHandlesTest_DereferencePersistentHandle_Test_vtable {
        destroy: PersistentHandlesTest_DereferencePersistentHandle_Test::dtor,
        delete: |p0| unsafe {
            PersistentHandlesTest_DereferencePersistentHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PersistentHandlesTest_DereferencePersistentHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PersistentHandlesTest_DereferencePersistentHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const PersistentHandlesTest_DereferencePersistentHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut phs =
            Isolate::NewPersistentHandles(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let _phs = rt::guard(&raw mut phs);
        let mut ph = Handle_HeapNumber::new();
        {
            let _handle_scope = rt::scoped(HandleScope::new(internal_TestWithIsolate::isolate(
                this as *const internal_TestWithIsolate,
            )));
            let number = FactoryBase_Factory::NewHeapNumber_0(
                Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                    as *mut FactoryBase_Factory,
                42.0,
            );
            ph = PersistentHandles::NewHandle_HeapNumber(phs.op_arrow(), number);
        }
        {
            rt::large!(local_heap, LocalHeap);
            LocalHeap::ctor(
                local_heap,
                Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
                thread_kind::kBackground,
                unique_ptr_PersistentHandles::new(&raw mut phs),
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _local_heap = rt::guard(local_heap);
            let _scope = rt::scoped(UnparkedScope::new(local_heap));
            let _cmp = CmpEQImpl_i32_f64(42, HeapNumber::value(ph.op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"42 == ph->value()");
        }
    }
}

pub static PersistentHandlesTest_DereferencePersistentHandle_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PersistentHandlesTest_DereferencePersistentHandle_Test_test_info_() {
    *PersistentHandlesTest_DereferencePersistentHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ff11_9ff11);
        string::ctor_0(t_1.p(), c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DereferencePersistentHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                201,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                201,
            ),
            __Cr_unique_ptr_ff11_9ff11::release({
                *t_4.p() = make_unique_6673();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTest_DereferencePersistentHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test),
    pub delete: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test),
    pub SetUp: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test),
    pub TearDown: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test),
    pub TestBody: unsafe fn(*mut PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test),
    pub Setup: unsafe fn(
        *mut PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test_vtable {
        destroy: PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test::dtor,
        delete: |p0| unsafe {
            PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)));
        let mut phs =
            Isolate::NewPersistentHandles(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate));
        let _phs = rt::guard(&raw mut phs);
        let mut ph = Handle_HeapNumber::new();
        {
            let _inner_handle_scope = rt::scoped(HandleScope::new(internal_TestWithIsolate::isolate(
                this as *const internal_TestWithIsolate,
            )));
            let number = FactoryBase_Factory::NewHeapNumber_0(
                Isolate::factory(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate))
                    as *mut FactoryBase_Factory,
                42.0,
            );
            ph = PersistentHandles::NewHandle_HeapNumber(phs.op_arrow(), number);
        }
        {
            rt::large!(local_heap, LocalHeap);
            LocalHeap::ctor(
                local_heap,
                Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
                thread_kind::kBackground,
                unique_ptr_PersistentHandles::new(&raw mut phs),
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _local_heap = rt::guard(local_heap);
            let _scope = rt::scoped(UnparkedScope::new(local_heap));
            let _cmp = CmpEQImpl_i32_f64(42, HeapNumber::value(ph.op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"42 == ph->value()");
        }
    }
}

pub static PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test_test_info_() {
    *PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a535);
        string::ctor_0(t_1.p(), c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DereferencePersistentHandleFailsWhenDisallowed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                217,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                217,
            ),
            unique_ptr_a535::release({
                *t_4.p() = make_unique_e3dd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTest_DereferencePersistentHandleFailsWhenDisallowed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test),
    pub delete: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test),
    pub SetUp: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test),
    pub TearDown: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test),
    pub TestBody: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test),
    pub Setup: unsafe fn(
        *mut PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test_vtable {
        destroy: PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test::dtor,
        delete: |p0| unsafe {
            PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            thread_kind::kBackground,
            unique_ptr_PersistentHandles::new_48cf(std::ptr::null_mut::<rt::c_void>()),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        // Fail here in debug mode: Persistent handles can't be created if local heap
        // is parked
        LocalHeap::NewPersistentHandle_Smi(local_heap, Smi::FromInt(1));
    }
}

pub static PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test_test_info_() {
    *PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1380);
        string::ctor_0(t_1.p(), c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NewPersistentHandleFailsWhenParked".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                235,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                235,
            ),
            unique_ptr_1380::release({
                *t_4.p() = make_unique_2ed2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTest_NewPersistentHandleFailsWhenParked_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test_vtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test),
    pub delete: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test),
    pub SetUp: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test),
    pub TearDown: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test),
    pub TestBody: unsafe fn(*mut PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test),
    pub Setup: unsafe fn(
        *mut PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test_vtable {
        destroy: PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test::dtor,
        delete: |p0| unsafe {
            PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(local_heap, LocalHeap);
        LocalHeap::ctor(
            local_heap,
            Isolate::heap(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            thread_kind::kBackground,
            Isolate::NewPersistentHandles(internal_TestWithIsolate::isolate(this as *const internal_TestWithIsolate)),
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_heap = rt::guard(local_heap);
        // Fail here in debug mode: Persistent handles can't be created if local heap
        // is parked
        LocalHeap::NewPersistentHandle_Smi(local_heap, Smi::FromInt(1));
    }
}

pub static PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test_test_info_() {
    *PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ece8);
        string::ctor_0(t_1.p(), c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NewPersistentHandleFailsWhenParkedExplicit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    242,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                242,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                242,
            ),
            unique_ptr_ece8::release({
                *t_4.p() = make_unique_624d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTest_NewPersistentHandleFailsWhenParkedExplicit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
