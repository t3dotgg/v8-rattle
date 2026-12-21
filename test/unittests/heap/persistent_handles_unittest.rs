// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/persistent-handles-unittest.cc

use std::ptr;
use crate::include::v8_local_handle;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{
    UniquePtrPersistentHandlesTestCreatePersistentHandlesTest,
    UniquePtrPersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest,
    UniquePtrPersistentHandlesTestDereferencePersistentHandleTest, UniquePtrPersistentHandlesTestIterateTest,
    UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest,
    UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedTest,
    UniquePtrPersistentHandlesTestOrderOfBlocksTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorHeapNumberHandle;
use crate::src::base::logging::{check, check_5, check_eq, check_eq_3, check_ne, cmp_eq_impl_tagged_tagged, v8_fatal};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::ThreadKind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handle_scope_implementer::HANDLE_BLOCK_SIZE;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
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
pub struct PersistentHandlesTestOrderOfBlocksTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(PersistentHandlesTestOrderOfBlocksTest, base: InternalTestWithIsolate);

impl PersistentHandlesTestOrderOfBlocksTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let heap = isolate.heap_mut();
        let _scope = rt::scoped(HandleScope::new(isolate));
        handle::<_, Handle<ReadOnly<InternalizedString>>>(ReadOnlyRoots::from_heap(heap).empty_string(), isolate);
        let data = isolate.handle_scope_data();
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new());
        let next: Ptr<usize>;
        let limit: Ptr<usize>;
        let first_empty: DirectHandle<String>;
        let last_empty: DirectHandle<String>;
        {
            rt::object!(persistent_scope = PersistentHandlesScope::construct(isolate));
            // fill block
            first_empty = <DirectHandle<String>>::from_direct_handle_internalized_string_read_only(
                direct_handle_tagged(ReadOnlyRoots::from_heap(heap).empty_string(), isolate),
            );
            while data.next < data.limit {
                handle::<_, Handle<ReadOnly<InternalizedString>>>(
                    ReadOnlyRoots::from_heap(heap).empty_string(),
                    isolate,
                );
            }
            // add second block and two more handles on it
            handle::<_, Handle<ReadOnly<InternalizedString>>>(ReadOnlyRoots::from_heap(heap).empty_string(), isolate);
            last_empty = <DirectHandle<String>>::from_direct_handle_internalized_string_read_only(
                direct_handle_tagged(ReadOnlyRoots::from_heap(heap).empty_string(), isolate),
            );
            // remember next and limit in second block
            next = data.next;
            limit = data.limit;
            ph.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(persistent_scope.detach()).0));
        }
        check_eq!(ph.block_next, next, c"ph->block_next_ == next");
        check_eq!(ph.block_limit, limit, c"ph->block_limit_ == limit");
        check_eq_3!(first_empty.length(), 0, c"first_empty->length() == 0");
        check_eq_3!(last_empty.length(), 0, c"last_empty->length() == 0");
        let _cmp = cmp_eq_impl_tagged_tagged(first_empty.deref(), last_empty.deref());
        rt::check!(_cmp, v8_fatal, c"*first_empty == *last_empty");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderOfBlocks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 17)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 17), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 17), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentHandlesTestOrderOfBlocksTest>(TestFactoryImpl::<PersistentHandlesTestOrderOfBlocksTest>::new_persistent_handles_test_order_of_blocks_test())).0).release().cast())
    };
}

impl PersistentHandlesTestOrderOfBlocksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_HANDLES_TEST_ORDER_OF_BLOCKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestOrderOfBlocksTestVtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTestOrderOfBlocksTest),
    pub delete: unsafe fn(*mut PersistentHandlesTestOrderOfBlocksTest),
    pub set_up: unsafe fn(*mut PersistentHandlesTestOrderOfBlocksTest),
    pub tear_down: unsafe fn(*mut PersistentHandlesTestOrderOfBlocksTest),
    pub test_body: unsafe fn(*mut PersistentHandlesTestOrderOfBlocksTest),
    pub setup: unsafe fn(*mut PersistentHandlesTestOrderOfBlocksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_HANDLES_TEST_ORDER_OF_BLOCKS_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTestOrderOfBlocksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentHandlesTestOrderOfBlocksTestVtable {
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
pub struct CounterDummyVisitor {
    pub base: RootVisitor,
    pub counter: usize,
}

rt::derives!(CounterDummyVisitor, base: RootVisitor);

impl CounterDummyVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), counter: 0 };
        this.vptr = Ptr::new(rt::table!(COUNTER_DUMMY_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }

    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        self.m().counter = self.counter.wrapping_add(end.sub(start.base));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CounterDummyVisitorVtable {
    pub destroy: unsafe fn(*mut CounterDummyVisitor),
    pub delete: unsafe fn(*mut CounterDummyVisitor),
    pub visit_root_pointers: unsafe fn(*mut CounterDummyVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut CounterDummyVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut CounterDummyVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut CounterDummyVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut CounterDummyVisitor, u32),
    pub collector: unsafe fn(*const CounterDummyVisitor) -> i32,
}

pub static COUNTER_DUMMY_VISITOR_VTABLE: rt::Const<(rt::VTable<CounterDummyVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CounterDummyVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

pub unsafe fn count_handles(isolate: Ptr<Isolate>) -> usize {
    let mut visitor = CounterDummyVisitor::new();
    isolate.handle_scope_implementer().iterate(visitor.p().cast());
    visitor.counter
}

pub unsafe fn count_handles_persistent_handles(ph: Ptr<PersistentHandles>) -> usize {
    let mut visitor = CounterDummyVisitor::new();
    ph.iterate(visitor.p().cast());
    visitor.counter
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestIterateTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(PersistentHandlesTestIterateTest, base: InternalTestWithIsolate);

impl PersistentHandlesTestIterateTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let heap = isolate.heap_mut();
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate.cast()));
        let data = isolate.handle_scope_data();
        let handles_in_empty_scope = count_handles(isolate);
        Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(heap).empty_string().base.base.base),
            isolate,
        );
        let old_limit = data.limit;
        check_eq!(
            count_handles(isolate),
            handles_in_empty_scope.wrapping_add(1),
            c"count_handles(isolate) == handles_in_empty_scope + 1"
        );
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new());
        let verify_handle: Handle_2<String>;
        {
            rt::object!(persistent_scope = PersistentHandlesScope::construct(isolate));
            verify_handle = Handle_2::<String>::from_handle_internalized_string(handle(
                ReadOnlyRoots::from_heap(heap).empty_string(),
                isolate,
            ));
            check_ne!(old_limit, data.limit, c"old_limit != data->limit");
            check_eq!(
                count_handles(isolate),
                handles_in_empty_scope.wrapping_add(2),
                c"count_handles(isolate) == handles_in_empty_scope + 2"
            );
            ph.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(persistent_scope.detach()).0));
        }
        ph.new_handle_internalized_string(ReadOnlyRoots::from_heap(heap).empty_string());
        check_eq_3!(count_handles_persistent_handles(ph.get()), 2, c"count_handles(ph.get()) == 2");
        check_eq!(
            count_handles(isolate),
            handles_in_empty_scope.wrapping_add(1),
            c"count_handles(isolate) == handles_in_empty_scope + 1"
        );
    }
}

pub static PERSISTENT_HANDLES_TEST_ITERATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_iterate_test_test_info() {
    *PERSISTENT_HANDLES_TEST_ITERATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PersistentHandlesTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Iterate".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/persistent-handles-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    81,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".p(),
                81,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".p(),
                81,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPersistentHandlesTestIterateTest>(
                    TestFactoryImpl::<PersistentHandlesTestIterateTest>::new_persistent_handles_test_iterate_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PersistentHandlesTestIterateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PERSISTENT_HANDLES_TEST_ITERATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestIterateTestVtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTestIterateTest),
    pub delete: unsafe fn(*mut PersistentHandlesTestIterateTest),
    pub set_up: unsafe fn(*mut PersistentHandlesTestIterateTest),
    pub tear_down: unsafe fn(*mut PersistentHandlesTestIterateTest),
    pub test_body: unsafe fn(*mut PersistentHandlesTestIterateTest),
    pub setup: unsafe fn(*mut PersistentHandlesTestIterateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_HANDLES_TEST_ITERATE_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTestIterateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentHandlesTestIterateTestVtable {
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

pub const NUM_HANDLES: i32 = HANDLE_BLOCK_SIZE * 2 + HANDLE_BLOCK_SIZE / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
    pub handles: VectorHeapNumberHandle,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub number: Tagged<HeapNumber>,
    pub sema_started: Ptr<Semaphore>,
    pub sema_gc_finished: Ptr<Semaphore>,
}

rt::derives!(PersistentHandlesThread, base: Thread);

impl PersistentHandlesThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PersistentHandlesThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.ph.destroy::<(), (), (), ()>();
        self.handles.destroy();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        handles: Ptr<VectorHeapNumberHandle>,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        number: Tagged<HeapNumber>,
        sema_started: Ptr<Semaphore>,
        sema_gc_finished: Ptr<Semaphore>,
    ) {
        let _ph = rt::guard(ph.p());
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ThreadWithLocalHeap".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(PERSISTENT_HANDLES_THREAD_VTABLE));
        self.m().heap = heap;
        self.m().handles = VectorHeapNumberHandle::new_move(handles);
        self.m().ph = unique_ptr::new_move(ph.p());
        self.m().number = number;
        self.m().sema_started = sema_started;
        self.m().sema_gc_finished = sema_gc_finished;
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
        for _ in 0..NUM_HANDLES {
            self.handles
                .push_back_move(local_heap.new_persistent_handle::<HeapNumber, _, Handle_2<HeapNumber>>(self.number));
        }
        self.sema_started.signal();
        local_heap.execute_while_parked(PersistentHandlesThreadRunClosure { this_: self.p() });
        let begin = self.handles.begin_mut();
        let end = self.handles.end_mut();
        while !eq_wrap_iter(begin, end) {
            let handle = <DirectHandle<HeapNumber>>::from_handle(*begin.deref());
            check_eq!(42.0, handle.value(), c"42.0 == handle->value()");
            begin.inc();
        }
        check_eq_3!(self.handles.size(), NUM_HANDLES * 2, c"handles_.size() == kNumHandles * 2");
        check!(!self.ph.to_bool(), c"!ph_");
        self.ph.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(local_heap.detach_persistent_handles()).0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesThreadRunClosure {
    pub this_: Ptr<PersistentHandlesThread>,
}

impl PersistentHandlesThreadRunClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.sema_gc_finished.wait(); }
}

impl PersistentHandlesThread {
    #[inline]
    pub unsafe fn detach_persistent_handles(&self) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        check_5!(self.ph, c"ph_");
        unique_ptr::new_move(self.ph.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesThreadVtable {
    pub destroy: unsafe fn(*mut PersistentHandlesThread),
    pub delete: unsafe fn(*mut PersistentHandlesThread),
    pub run: unsafe fn(*mut PersistentHandlesThread),
    pub notify_started_and_dispatch: unsafe fn(*mut PersistentHandlesThread),
    pub dispatch: unsafe fn(*mut PersistentHandlesThread),
}

pub static PERSISTENT_HANDLES_THREAD_VTABLE: rt::Const<(rt::VTable<PersistentHandlesThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PersistentHandlesThreadVtable {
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
pub struct PersistentHandlesTestCreatePersistentHandlesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(PersistentHandlesTestCreatePersistentHandlesTest, base: InternalTestWithIsolate);

impl PersistentHandlesTestCreatePersistentHandlesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = self.isolate().new_persistent_handles());
        rt::scoped!(VectorHeapNumberHandle, handles = VectorHeapNumberHandle::new());
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let number = self.isolate().factory().new_heap_number_young(42.0);
        for _ in 0..NUM_HANDLES {
            handles.push_back_move(ph.new_handle_handle(number));
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::object!(sema_gc_finished = Semaphore::construct(0));
        // pass persistent handles to background thread
        rt::scoped!(unique_ptr<PersistentHandlesThread, default_delete<PersistentHandlesThread>>, thread = {
            let p = rt::operator_new(size_of::<PersistentHandlesThread>()).cast::<PersistentHandlesThread>();
            let a = self.isolate().heap_mut();
            rt::scoped!(VectorHeapNumberHandle, t = VectorHeapNumberHandle::new_move(handles.p()));
            p.construct(a, t.p(), unique_ptr::new_move(ph.p()), number.deref(), sema_started, sema_gc_finished);
            unique_ptr::<PersistentHandlesThread, default_delete<PersistentHandlesThread>>::with_ptr(p)
        });
        check!(thread.start(), c"thread->Start()");
        sema_started.wait();
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        sema_gc_finished.signal();
        thread.join();
        // get persistent handles back to main thread
        ph.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(thread.detach_persistent_handles()).0));
        ph.new_handle_handle(number);
    }
}

pub static PERSISTENT_HANDLES_TEST_CREATE_PERSISTENT_HANDLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_create_persistent_handles_test_test_info() {
    *PERSISTENT_HANDLES_TEST_CREATE_PERSISTENT_HANDLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"CreatePersistentHandles".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 169), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentHandlesTestCreatePersistentHandlesTest>(TestFactoryImpl::<PersistentHandlesTestCreatePersistentHandlesTest>::new_persistent_handles_test_create_persistent_handles_test())).0).release().cast())
    };
}

impl PersistentHandlesTestCreatePersistentHandlesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_HANDLES_TEST_CREATE_PERSISTENT_HANDLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestCreatePersistentHandlesTestVtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTestCreatePersistentHandlesTest),
    pub delete: unsafe fn(*mut PersistentHandlesTestCreatePersistentHandlesTest),
    pub set_up: unsafe fn(*mut PersistentHandlesTestCreatePersistentHandlesTest),
    pub tear_down: unsafe fn(*mut PersistentHandlesTestCreatePersistentHandlesTest),
    pub test_body: unsafe fn(*mut PersistentHandlesTestCreatePersistentHandlesTest),
    pub setup: unsafe fn(*mut PersistentHandlesTestCreatePersistentHandlesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_HANDLES_TEST_CREATE_PERSISTENT_HANDLES_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTestCreatePersistentHandlesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentHandlesTestCreatePersistentHandlesTestVtable {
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
pub struct PersistentHandlesTestDereferencePersistentHandleTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(PersistentHandlesTestDereferencePersistentHandleTest, base: InternalTestWithIsolate);

impl PersistentHandlesTestDereferencePersistentHandleTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, phs = self.isolate().new_persistent_handles());
        let ph: Handle_2<HeapNumber> = {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let number = self.isolate().factory().new_heap_number_young(42.0);
            phs.new_handle_handle(number)
        };
        rt::object!(
            local_heap = LocalHeap::construct(
                self.isolate().heap_mut(),
                ThreadKind::Background,
                unique_ptr::new_move(phs.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let _cmp = 42.0 == ph.value();
        rt::check!(_cmp, v8_fatal, c"42 == ph->value()");
    }
}

pub static PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_dereference_persistent_handle_test_test_info() {
    *PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"DereferencePersistentHandle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 201), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentHandlesTestDereferencePersistentHandleTest>(TestFactoryImpl::<PersistentHandlesTestDereferencePersistentHandleTest>::new_persistent_handles_test_dereference_persistent_handle_test())).0).release().cast())
    };
}

impl PersistentHandlesTestDereferencePersistentHandleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestDereferencePersistentHandleTestVtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleTest),
    pub delete: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleTest),
    pub set_up: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleTest),
    pub tear_down: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleTest),
    pub test_body: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleTest),
    pub setup:
        unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTestDereferencePersistentHandleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentHandlesTestDereferencePersistentHandleTestVtable {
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
pub struct PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest, base: InternalTestWithIsolate);

impl PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, phs = self.isolate().new_persistent_handles());
        let ph: Handle_2<HeapNumber> = {
            let _inner_handle_scope = rt::scoped(HandleScope::new(self.isolate()));
            let number = self.isolate().factory().new_heap_number_young(42.0);
            phs.new_handle_handle(number)
        };
        rt::object!(
            local_heap = LocalHeap::construct(
                self.isolate().heap_mut(),
                ThreadKind::Background,
                unique_ptr::new_move(phs.p()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let _cmp = 42.0 == ph.value();
        rt::check!(_cmp, v8_fatal, c"42 == ph->value()");
    }
}

pub static PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_FAILS_WHEN_DISALLOWED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_dereference_persistent_handle_fails_when_disallowed_test_test_info() {
    *PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_FAILS_WHEN_DISALLOWED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"DereferencePersistentHandleFailsWhenDisallowed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 217), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest>(TestFactoryImpl::<PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest>::new_persistent_handles_test_dereference_persistent_handle_fails_when_disallowed_test())).0).release().cast())
    };
}

impl PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_FAILS_WHEN_DISALLOWED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTestVtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest),
    pub delete: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest),
    pub set_up: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest),
    pub tear_down: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest),
    pub test_body: unsafe fn(*mut PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest),
    pub setup: unsafe fn(
        *mut PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_FAILS_WHEN_DISALLOWED_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTestVtable {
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
pub struct PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest, base: InternalTestWithIsolate);

impl PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.isolate().heap_mut(),
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        // Fail here in debug mode: Persistent handles can't be created if local heap
        // is parked
        local_heap.new_persistent_handle(Smi::from_int(1));
    }
}

pub static PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_new_persistent_handle_fails_when_parked_test_test_info() {
    *PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"NewPersistentHandleFailsWhenParked".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 235)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 235), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 235), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedTest>(TestFactoryImpl::<PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest>::new_persistent_handles_test_new_persistent_handle_fails_when_parked_test())).0).release().cast())
    };
}

impl PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestNewPersistentHandleFailsWhenParkedTestVtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest),
    pub delete: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest),
    pub set_up: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest),
    pub tear_down: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest),
    pub test_body: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest),
    pub setup: unsafe fn(
        *mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTestNewPersistentHandleFailsWhenParkedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentHandlesTestNewPersistentHandleFailsWhenParkedTestVtable {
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
pub struct PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest, base: InternalTestWithIsolate);

impl PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.isolate().heap_mut(),
                ThreadKind::Background,
                self.isolate().new_persistent_handles(),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        // Fail here in debug mode: Persistent handles can't be created if local heap
        // is parked
        local_heap.new_persistent_handle(Smi::from_int(1));
    }
}

pub static PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_EXPLICIT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_new_persistent_handle_fails_when_parked_explicit_test_test_info() {
    *PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_EXPLICIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PersistentHandlesTest".p(), rt::zeroed!(allocator<i8>))).0), c"NewPersistentHandleFailsWhenParkedExplicit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 242)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 242), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".p(), 242), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest>(TestFactoryImpl::<PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest>::new_persistent_handles_test_new_persistent_handle_fails_when_parked_explicit_test())).0).release().cast())
    };
}

impl PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_EXPLICIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTestVtable {
    pub destroy: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest),
    pub delete: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest),
    pub set_up: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest),
    pub tear_down: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest),
    pub test_body: unsafe fn(*mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest),
    pub setup: unsafe fn(
        *mut PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_EXPLICIT_TEST_VTABLE: rt::Const<(
    rt::VTable<PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTestVtable {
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
