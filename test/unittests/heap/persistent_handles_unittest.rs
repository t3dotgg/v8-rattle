// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/persistent-handles-unittest.cc

use crate::include::{v8_isolate, v8_local_handle};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{
    Delete, UniquePtrPersistentHandlesTestCreatePersistentHandlesTest,
    UniquePtrPersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest,
    UniquePtrPersistentHandlesTestDereferencePersistentHandleTest, UniquePtrPersistentHandlesTestIterateTest,
    UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest,
    UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedTest,
    UniquePtrPersistentHandlesTestOrderOfBlocksTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::VectorHeapNumberHandle;
use crate::src::base::logging::{
    check, check_eq_3, cmp_eq_impl_i32_lhs, cmp_eq_impl_ptr_5, cmp_eq_impl_tagged_tagged_2, cmp_ne_impl_ptr, v8_fatal,
};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::common::globals::ThreadKind;
use crate::src::copies::base::logging;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::Call;
use crate::src::handles::handle_scope_implementer::{HANDLE_BLOCK_SIZE, HandleScopeImplementer};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedReadOnly, TaggedSmi};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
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
pub struct PersistentHandlesTestOrderOfBlocksTest {
    pub base: InternalTestWithIsolate,
}

impl PersistentHandlesTestOrderOfBlocksTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let heap = Isolate::heap_mut(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        handle::<TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>, ReadOnly<InternalizedString>>(
            ReadOnlyRoots::from_heap(heap).empty_string(),
            isolate,
        );
        let data = Isolate::handle_scope_data(isolate);
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new());
        let next: *mut usize;
        let limit: *mut usize;
        let first_empty: DirectHandle<String>;
        let last_empty: DirectHandle<String>;
        {
            rt::object!(persistent_scope = PersistentHandlesScope::construct(isolate));
            // fill block
            first_empty =
                DirectHandle::<String>::from_direct_handle_internalized_string_read_only(direct_handle_tagged::<
                    TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
                    ReadOnly<InternalizedString>,
                >(
                    ReadOnlyRoots::from_heap(heap).empty_string(),
                    isolate,
                ));
            while (*data).next < (*data).limit {
                handle::<
                    TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
                    ReadOnly<InternalizedString>,
                >(ReadOnlyRoots::from_heap(heap).empty_string(), isolate);
            }
            // add second block and two more handles on it
            handle::<
                TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
                ReadOnly<InternalizedString>,
            >(ReadOnlyRoots::from_heap(heap).empty_string(), isolate);
            last_empty =
                DirectHandle::<String>::from_direct_handle_internalized_string_read_only(direct_handle_tagged::<
                    TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
                    ReadOnly<InternalizedString>,
                >(
                    ReadOnlyRoots::from_heap(heap).empty_string(),
                    isolate,
                ));
            // remember next and limit in second block
            next = (*data).next;
            limit = (*data).limit;
            unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
                &raw mut ph,
                &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0,
            );
        }
        let _cmp = cmp_eq_impl_ptr_5::<usize>((*ph.arrow()).block_next, next);
        rt::check!(_cmp, v8_fatal, c"ph->block_next_ == next");
        let _cmp = cmp_eq_impl_ptr_5::<usize>((*ph.arrow()).block_limit, limit);
        rt::check!(_cmp, v8_fatal, c"ph->block_limit_ == limit");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(String::length(first_empty.arrow().arrow().arrow()), 0);
        rt::check!(_cmp, v8_fatal, c"first_empty->length() == 0");
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(String::length(last_empty.arrow().arrow().arrow()), 0);
        rt::check!(_cmp, v8_fatal, c"last_empty->length() == 0");
        let _cmp = cmp_eq_impl_tagged_tagged_2::<String, String>(first_empty.deref(), last_empty.deref());
        rt::check!(_cmp, v8_fatal, c"*first_empty == *last_empty");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OrderOfBlocks".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 17)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 17), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 17), UniquePtrPersistentHandlesTestOrderOfBlocksTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PersistentHandlesTestOrderOfBlocksTest>, UniquePtrPersistentHandlesTestOrderOfBlocksTest>(TestFactoryImpl::<PersistentHandlesTestOrderOfBlocksTest>::new_persistent_handles_test_order_of_blocks_test())).0) as *mut TestFactoryBase)
    };
}

impl PersistentHandlesTestOrderOfBlocksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(PERSISTENT_HANDLES_TEST_ORDER_OF_BLOCKS_TEST_VTABLE);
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
    type_info: std::ptr::null(),
    slots: PersistentHandlesTestOrderOfBlocksTestVtable {
        destroy: PersistentHandlesTestOrderOfBlocksTest::destroy,
        delete: |p0| unsafe {
            PersistentHandlesTestOrderOfBlocksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PersistentHandlesTestOrderOfBlocksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CounterDummyVisitor {
    pub base: RootVisitor,
    pub counter: usize,
}

impl CounterDummyVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), counter: 0 };
        this.base.vptr = rt::table!(COUNTER_DUMMY_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        (*this).counter = (*this).counter.wrapping_add(end.base.sub::<{ SLOT_DATA_SIZE_USIZE }>(start.base));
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
        type_info: std::ptr::null(),
        slots: CounterDummyVisitorVtable {
            destroy: CounterDummyVisitor::destroy,
            delete: |p0| unsafe {
                CounterDummyVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                CounterDummyVisitor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

pub unsafe fn count_handles(isolate: *mut Isolate) -> usize {
    let mut visitor = CounterDummyVisitor::new();
    HandleScopeImplementer::iterate(Isolate::handle_scope_implementer(isolate), &raw mut visitor as *mut RootVisitor);
    visitor.counter
}

pub unsafe fn count_handles_persistent_handles(ph: *mut PersistentHandles) -> usize {
    let mut visitor = CounterDummyVisitor::new();
    PersistentHandles::iterate(ph, &raw mut visitor as *mut RootVisitor);
    visitor.counter
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestIterateTest {
    pub base: InternalTestWithIsolate,
}

impl PersistentHandlesTestIterateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let heap = Isolate::heap_mut(isolate);
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate as *mut v8_isolate::Isolate));
        let data = Isolate::handle_scope_data(isolate);
        let handles_in_empty_scope = count_handles(isolate);
        Handle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap(heap).empty_string().base.base.base),
            isolate,
        );
        let old_limit = (*data).limit;
        check_eq_3!(
            count_handles(isolate),
            handles_in_empty_scope.wrapping_add(1),
            c"count_handles(isolate) == handles_in_empty_scope + 1"
        );
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new());
        let verify_handle: Handle<String>;
        {
            rt::object!(persistent_scope = PersistentHandlesScope::construct(isolate));
            verify_handle = Handle::<String>::from_handle::<ReadOnly<InternalizedString>>(handle::<
                TaggedReadOnly<ReadOnly<InternalizedString>, Tagged<InternalizedString>>,
                ReadOnly<InternalizedString>,
            >(
                ReadOnlyRoots::from_heap(heap).empty_string(),
                isolate,
            ));
            let _cmp = cmp_ne_impl_ptr::<usize>(old_limit, (*data).limit);
            rt::check!(_cmp, v8_fatal, c"old_limit != data->limit");
            check_eq_3!(
                count_handles(isolate),
                handles_in_empty_scope.wrapping_add(2),
                c"count_handles(isolate) == handles_in_empty_scope + 2"
            );
            unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
                &raw mut ph,
                &mut rt::scoped(PersistentHandlesScope::detach(persistent_scope)).0,
            );
        }
        PersistentHandles::new_handle_internalized_string(ph.arrow(), ReadOnlyRoots::from_heap(heap).empty_string());
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(count_handles_persistent_handles(ph.get()), 2);
        rt::check!(_cmp, v8_fatal, c"count_handles(ph.get()) == 2");
        check_eq_3!(
            count_handles(isolate),
            handles_in_empty_scope.wrapping_add(1),
            c"count_handles(isolate) == handles_in_empty_scope + 1"
        );
    }
}

pub static PERSISTENT_HANDLES_TEST_ITERATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_iterate_test_test_info() {
    *PERSISTENT_HANDLES_TEST_ITERATE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Iterate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                81,
            ))
            .0,
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrPersistentHandlesTestIterateTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<PersistentHandlesTestIterateTest>,
                    UniquePtrPersistentHandlesTestIterateTest,
                >(
                    TestFactoryImpl::<PersistentHandlesTestIterateTest>::new_persistent_handles_test_iterate_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTestIterateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(PERSISTENT_HANDLES_TEST_ITERATE_TEST_VTABLE);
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
    type_info: std::ptr::null(),
    slots: PersistentHandlesTestIterateTestVtable {
        destroy: PersistentHandlesTestIterateTest::destroy,
        delete: |p0| unsafe {
            PersistentHandlesTestIterateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PersistentHandlesTestIterateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub const NUM_HANDLES: i32 = HANDLE_BLOCK_SIZE * 2 + HANDLE_BLOCK_SIZE / 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesThread {
    pub base: Thread,
    pub heap: *mut Heap,
    pub handles: VectorHeapNumberHandle,
    pub ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub number: Tagged<HeapNumber>,
    pub sema_started: *mut Semaphore,
    pub sema_gc_finished: *mut Semaphore,
}

impl PersistentHandlesThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PersistentHandlesThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(&raw mut (*this).ph);
        VectorHeapNumberHandle::destroy(&raw mut (*this).handles);
        Thread::destroy(this as *mut Thread);
    }
}

rt::forward!(PersistentHandlesThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl PersistentHandlesThread {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        handles: *mut VectorHeapNumberHandle,
        mut ph: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
        number: Tagged<HeapNumber>,
        sema_started: *mut Semaphore,
        sema_gc_finished: *mut Semaphore,
    ) {
        let _ph = rt::guard(&raw mut ph);
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ThreadWithLocalHeap".as_ptr(), 0));
        (*this).base.vptr = rt::table!(PERSISTENT_HANDLES_THREAD_VTABLE);
        (*this).heap = heap;
        (*this).handles = VectorHeapNumberHandle::new_move(handles);
        (*this).ph = unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut ph);
        (*this).number = number;
        (*this).sema_started = sema_started;
        (*this).sema_gc_finished = sema_gc_finished;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut (*this).ph),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        rt::object!(scope = LocalHandleScope::construct_from_local_heap(local_heap));
        for _ in 0..NUM_HANDLES {
            VectorHeapNumberHandle::push_back_move(
                &raw mut (*this).handles,
                LocalHeap::new_persistent_handle::<Tagged<HeapNumber>, HeapNumber>(local_heap, (*this).number),
            );
        }
        Semaphore::signal((*this).sema_started);
        LocalHeap::execute_while_parked::<PersistentHandlesThreadRunClosure>(
            local_heap,
            PersistentHandlesThreadRunClosure { this_: this },
        );
        let mut begin = VectorHeapNumberHandle::begin_mut(&raw mut (*this).handles);
        let end = VectorHeapNumberHandle::end_mut(&raw mut (*this).handles);
        while !eq_wrap_iter::<Handle<HeapNumber>>(begin, end) {
            let handle = DirectHandle::<HeapNumber>::from_handle(*begin.deref());
            let _cmp = cmp_eq_impl_f64(42.0, HeapNumber::value(handle.arrow().arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"42.0 == handle->value()");
            __wrap_iter::<*mut Handle<HeapNumber>>::inc(&raw mut begin);
        }
        let _cmp =
            cmp_eq_impl_i32_lhs::<usize>(VectorHeapNumberHandle::size(&raw const (*this).handles), NUM_HANDLES * 2);
        rt::check!(_cmp, v8_fatal, c"handles_.size() == kNumHandles * 2");
        check!(!(*this).ph.to_bool(), c"!ph_");
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut (*this).ph,
            &mut rt::scoped(LocalHeap::detach_persistent_handles(local_heap)).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesThreadRunClosure {
    pub this_: *mut PersistentHandlesThread,
}

impl PersistentHandlesThreadRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Semaphore::wait((*(*this).this_).sema_gc_finished); }
}

impl PersistentHandlesThread {
    #[inline]
    pub unsafe fn detach_persistent_handles(
        this: *mut Self,
    ) -> unique_ptr<PersistentHandles, default_delete<PersistentHandles>> {
        rt::check!((*this).ph.to_bool(), v8_fatal, c"ph_");
        unique_ptr::new_move(&raw mut (*this).ph)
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
        type_info: std::ptr::null(),
        slots: PersistentHandlesThreadVtable {
            destroy: PersistentHandlesThread::destroy,
            delete: |p0| unsafe {
                PersistentHandlesThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: PersistentHandlesThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

rt::forward!(PersistentHandlesThreadRunClosure as Call: call(this: *const Self) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestCreatePersistentHandlesTest {
    pub base: InternalTestWithIsolate,
}

impl PersistentHandlesTestCreatePersistentHandlesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, ph = Isolate::new_persistent_handles(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)));
        rt::scoped!(VectorHeapNumberHandle, handles = VectorHeapNumberHandle::new());
        let _handle_scope =
            rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)));
        let number = FactoryBase::<Factory>::new_heap_number_young(
            Isolate::factory(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate))
                as *mut FactoryBase<Factory>,
            42.0,
        );
        for _ in 0..NUM_HANDLES {
            VectorHeapNumberHandle::push_back_move(
                &raw mut handles,
                PersistentHandles::new_handle_handle::<HeapNumber>(ph.arrow(), number),
            );
        }
        rt::object!(sema_started = Semaphore::construct(0));
        rt::object!(sema_gc_finished = Semaphore::construct(0));
        // pass persistent handles to background thread
        rt::scoped!(unique_ptr<PersistentHandlesThread, default_delete<PersistentHandlesThread>>, thread = {
            rt::temp!(t, VectorHeapNumberHandle);
            let p = rt::operator_new(size_of::<PersistentHandlesThread>()) as *mut PersistentHandlesThread;
            PersistentHandlesThread::construct(p, Isolate::heap_mut(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)), {
                *t.p() = VectorHeapNumberHandle::new_move(&raw mut handles);
                t.live()
            }, unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut ph), number.deref(), sema_started, sema_gc_finished);
            unique_ptr::<PersistentHandlesThread, default_delete<PersistentHandlesThread>>::with_p(p)
        });
        check!(Thread::start(thread.arrow() as *mut Thread), c"thread->Start()");
        Semaphore::wait(sema_started);
        TestWithIsolate::invoke_major_gc(this as *mut TestWithIsolate, std::ptr::null_mut::<Isolate>());
        Semaphore::signal(sema_gc_finished);
        Thread::join(thread.arrow() as *mut Thread);
        // get persistent handles back to main thread
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::assign_move_unique_ptr(
            &raw mut ph,
            &mut rt::scoped(PersistentHandlesThread::detach_persistent_handles(thread.arrow())).0,
        );
        PersistentHandles::new_handle_handle::<HeapNumber>(ph.arrow(), number);
    }
}

pub static PERSISTENT_HANDLES_TEST_CREATE_PERSISTENT_HANDLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_create_persistent_handles_test_test_info() {
    *PERSISTENT_HANDLES_TEST_CREATE_PERSISTENT_HANDLES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CreatePersistentHandles".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 169)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 169), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 169), UniquePtrPersistentHandlesTestCreatePersistentHandlesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PersistentHandlesTestCreatePersistentHandlesTest>, UniquePtrPersistentHandlesTestCreatePersistentHandlesTest>(TestFactoryImpl::<PersistentHandlesTestCreatePersistentHandlesTest>::new_persistent_handles_test_create_persistent_handles_test())).0) as *mut TestFactoryBase)
    };
}

impl PersistentHandlesTestCreatePersistentHandlesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(PERSISTENT_HANDLES_TEST_CREATE_PERSISTENT_HANDLES_TEST_VTABLE);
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
    type_info: std::ptr::null(),
    slots: PersistentHandlesTestCreatePersistentHandlesTestVtable {
        destroy: PersistentHandlesTestCreatePersistentHandlesTest::destroy,
        delete: |p0| unsafe {
            PersistentHandlesTestCreatePersistentHandlesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PersistentHandlesTestCreatePersistentHandlesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestDereferencePersistentHandleTest {
    pub base: InternalTestWithIsolate,
}

impl PersistentHandlesTestDereferencePersistentHandleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, phs = Isolate::new_persistent_handles(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)));
        let ph: Handle<HeapNumber> = {
            let _handle_scope =
                rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)));
            let number = FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate))
                    as *mut FactoryBase<Factory>,
                42.0,
            );
            PersistentHandles::new_handle_handle::<HeapNumber>(phs.arrow(), number)
        };
        {
            rt::object!(
                local_heap = LocalHeap::construct(
                    Isolate::heap_mut(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)),
                    ThreadKind::Background,
                    unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut phs),
                    Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
                )
            );
            let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
            let _cmp = logging::cmp_eq_impl_f64(42, HeapNumber::value(ph.arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"42 == ph->value()");
        }
    }
}

pub static PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_dereference_persistent_handle_test_test_info() {
    *PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DereferencePersistentHandle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                201,
            ))
            .0,
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrPersistentHandlesTestDereferencePersistentHandleTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<PersistentHandlesTestDereferencePersistentHandleTest>,
                    UniquePtrPersistentHandlesTestDereferencePersistentHandleTest,
                >(TestFactoryImpl::<
                    PersistentHandlesTestDereferencePersistentHandleTest,
                >::new_persistent_handles_test_dereference_persistent_handle_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl PersistentHandlesTestDereferencePersistentHandleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_TEST_VTABLE);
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
    type_info: std::ptr::null(),
    slots: PersistentHandlesTestDereferencePersistentHandleTestVtable {
        destroy: PersistentHandlesTestDereferencePersistentHandleTest::destroy,
        delete: |p0| unsafe {
            PersistentHandlesTestDereferencePersistentHandleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PersistentHandlesTestDereferencePersistentHandleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest {
    pub base: InternalTestWithIsolate,
}

impl PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)));
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, phs = Isolate::new_persistent_handles(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)));
        let ph: Handle<HeapNumber> = {
            let _inner_handle_scope =
                rt::scoped(HandleScope::new(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)));
            let number = FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate))
                    as *mut FactoryBase<Factory>,
                42.0,
            );
            PersistentHandles::new_handle_handle::<HeapNumber>(phs.arrow(), number)
        };
        {
            rt::object!(
                local_heap = LocalHeap::construct(
                    Isolate::heap_mut(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)),
                    ThreadKind::Background,
                    unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::new_move(&raw mut phs),
                    Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
                )
            );
            let _scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
            let _cmp = logging::cmp_eq_impl_f64(42, HeapNumber::value(ph.arrow().arrow()));
            rt::check!(_cmp, v8_fatal, c"42 == ph->value()");
        }
    }
}

pub static PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_FAILS_WHEN_DISALLOWED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_dereference_persistent_handle_fails_when_disallowed_test_test_info() {
    *PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_FAILS_WHEN_DISALLOWED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DereferencePersistentHandleFailsWhenDisallowed".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 217)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 217), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 217), UniquePtrPersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest>, UniquePtrPersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest>(TestFactoryImpl::<PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest>::new_persistent_handles_test_dereference_persistent_handle_fails_when_disallowed_test())).0) as *mut TestFactoryBase)
    };
}

impl PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(PERSISTENT_HANDLES_TEST_DEREFERENCE_PERSISTENT_HANDLE_FAILS_WHEN_DISALLOWED_TEST_VTABLE);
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
    type_info: std::ptr::null(),
    slots: PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTestVtable {
        destroy: PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest::destroy,
        delete: |p0| unsafe {
            PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PersistentHandlesTestDereferencePersistentHandleFailsWhenDisallowedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest {
    pub base: InternalTestWithIsolate,
}

impl PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                Isolate::heap_mut(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)),
                ThreadKind::Background,
                unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>()
                ),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        // Fail here in debug mode: Persistent handles can't be created if local heap
        // is parked
        LocalHeap::new_persistent_handle::<TaggedSmi, Smi>(local_heap, Smi::from_int(1));
    }
}

pub static PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_new_persistent_handle_fails_when_parked_test_test_info() {
    *PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NewPersistentHandleFailsWhenParked".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 235)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 235), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 235), UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest>, UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedTest>(TestFactoryImpl::<PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest>::new_persistent_handles_test_new_persistent_handle_fails_when_parked_test())).0) as *mut TestFactoryBase)
    };
}

impl PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_TEST_VTABLE);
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
    type_info: std::ptr::null(),
    slots: PersistentHandlesTestNewPersistentHandleFailsWhenParkedTestVtable {
        destroy: PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest::destroy,
        delete: |p0| unsafe {
            PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PersistentHandlesTestNewPersistentHandleFailsWhenParkedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest {
    pub base: InternalTestWithIsolate,
}

impl PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                Isolate::heap_mut(InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate)),
                ThreadKind::Background,
                Isolate::new_persistent_handles(InternalTestWithIsolate::isolate(
                    this as *const InternalTestWithIsolate
                )),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        // Fail here in debug mode: Persistent handles can't be created if local heap
        // is parked
        LocalHeap::new_persistent_handle::<TaggedSmi, Smi>(local_heap, Smi::from_int(1));
    }
}

pub static PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_EXPLICIT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_persistent_handles_test_new_persistent_handle_fails_when_parked_explicit_test_test_info() {
    *PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_EXPLICIT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"PersistentHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NewPersistentHandleFailsWhenParkedExplicit".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 242)).0, get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 242), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/persistent-handles-unittest.cc".as_ptr(), 242), UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest>, UniquePtrPersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest>(TestFactoryImpl::<PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest>::new_persistent_handles_test_new_persistent_handle_fails_when_parked_explicit_test())).0) as *mut TestFactoryBase)
    };
}

impl PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(PERSISTENT_HANDLES_TEST_NEW_PERSISTENT_HANDLE_FAILS_WHEN_PARKED_EXPLICIT_TEST_VTABLE);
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
    type_info: std::ptr::null(),
    slots: PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTestVtable {
        destroy: PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest::destroy,
        delete: |p0| unsafe {
            PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PersistentHandlesTestNewPersistentHandleFailsWhenParkedExplicitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
