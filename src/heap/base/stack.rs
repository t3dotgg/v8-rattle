// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.cc, src/heap/base/stack.h

use crate::experimental::fuzztests::modules_fuzztest::{Construct, Destroy};
use crate::experimental::redline::fast::scope::New;
use crate::lib::map::{MapStackSegment, __map_const_iterator, __map_iterator, ne, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::tree::{TreeConstIteratorI32ValueTypeStackSegment, TreeIteratorStackSegment, TreeNodeStackSegment};
use crate::lib::utility::{
    PairI32ExecuteBackgroundThreadWhileParkedClosure, PairI32ExecuteBackgroundThreadWhileParkedClosure_2,
    PairI32ExecuteWhileParkedClosure_10, PairI32ExecuteWhileParkedClosure_11, PairI32ExecuteWhileParkedClosure_12,
    PairI32ExecuteWhileParkedClosure_13, PairI32ExecuteWhileParkedClosure_15, PairI32ExecuteWhileParkedClosure_16,
    PairI32ExecuteWhileParkedClosure_2, PairI32ExecuteWhileParkedClosure_8, pair,
};
use crate::src::base::logging::{check_not_null, cmp_eq_impl_usize, v8_fatal};
use crate::src::base::platform::platform;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::WaitUntilCompilationJobsDoneClosure;
use crate::src::copies::base::logging::cmp_ge_impl_void;
use crate::src::d8::d8::{
    JoinAllWorkerAndIsolateThreadsClosure, MainClosure, QuitOnceClosure, WaitForAllWorkerAndIsolateThreadsClosure,
};
use crate::src::execution::isolate::DeinitClosure;
use crate::src::heap::base::asm::x64::push_registers_asm::push_all_registers_and_iterate_stack;
use crate::src::heap::base::memory_tagging::SuspendTagCheckingScope;
use crate::src::heap::collection_barrier::AwaitCollectionBackgroundClosure;
use crate::src::heap::cppgc_internal::heap::FinalizeGarbageCollectionClosure;
use crate::src::heap::cppgc_internal::marker::VisitLocalRootsClosure;
use crate::src::heap::cppgc_js::cpp_heap::CollectGarbageForTestingClosure;
use crate::src::heap::heap::{HeapCollectGarbageClosure_3, MarkReachableObjectsClosure};
use crate::src::heap::local_heap::{
    ExecuteBackgroundThreadWhileParkedClosure, ExecuteMainThreadWhileParkedClosure, ExecuteWhileParkedClosure,
    SleepInSafepointClosure,
};
use crate::src::heap::parked_scope::{
    ParkedJoinAllClosure, ParkedJoinClosure, ParkedMutexGuardClosure, ParkedMutexGuardIfClosure, ParkedWaitClosure,
};
use crate::src::heap::safepoint::{GlobalSafepointEnterGlobalSafepointScopeClosure, LockMutexClosure};
use crate::src::interpreter::interpreter::InterpreterCompilationJobExecuteJobImplClosure;
use crate::src::maglev::maglev_concurrent_dispatcher::AwaitCompileJobsClosure;
use crate::src::parsing::parser::ParseOnBackgroundClosure;
use crate::src::profiler::heap_profiler::{QueryObjectsClosure, TakeSnapshotClosure, WriteSnapshotToDiskAfterGCClosure};
use crate::src::runtime::runtime_test::RuntimeWaitUntilBlockedImplClosure;
use crate::src::snapshot::snapshot::SerializeDeserializeAndVerifyForTestingClosure;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::StartThreadForTaskAndJoinClosure;
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::GetNextClosure;
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorIdentityMapOnClientThread, VectorInfiniteLooperThread, VectorTrustedToSharedTrustedPointerOnClient,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::api::isolate_unittest::IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::concurrent_allocation_unittest::{
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2,
    ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure,
    ConcurrentBlackAllocationThreadRunClosure,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_allocator_unittest::HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::heap_unittest::TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::local_handles_unittest::LocalHandlesThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::persistent_handles_unittest::PersistentHandlesThreadRunClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::shared_heap_unittest::{
    ConcurrentThreadRunClosure, SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
    SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
    SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure, StateWithHandle, StateWithRawPointer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::strings::shared_strings_unittest::{
    IsolateParkOnDisposeWrapperClosure, SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackVisitor {
    pub vptr: *const rt::Table,
}

impl StackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const STACK_VISITOR_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackVisitorVtable {
    pub destroy: unsafe fn(*mut StackVisitor),
    pub delete: unsafe fn(*mut StackVisitor),
    pub visit_pointer: unsafe fn(*mut StackVisitor, *const rt::c_void),
}

pub static STACK_VISITOR_VTABLE: rt::Const<(rt::VTable<StackVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackVisitorVtable {
        destroy: StackVisitor::destroy,
        delete: |p0| unsafe {
            StackVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointer: |p0, p1| rt::pure_virtual(),
    },
},));

/// Abstraction over the stack. Supports handling of:
/// - native stack;
/// - ASAN/MSAN;
/// - SafeStack: https://releases.llvm.org/10.0.0/tools/clang/docs/SafeStack.html
///
/// Stacks grow down, so throughout this class "start" refers the highest
/// address of the stack, and top/marker the lowest.
///
/// TODO(chromium:1056170): Consider adding a component that keeps track
/// of relevant GC stack regions where interesting pointers can be found.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack {
    pub current_segment: StackSegment,
    pub check_for_tls: bool,
    pub lock: Mutex,
    pub background_stacks: MapStackSegment,
    pub scan_simulator_callback: Option<unsafe fn(*mut StackVisitor)>,
}

impl Stack {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).current_segment = StackSegment::new();
        (*this).check_for_tls = false;
        Mutex::construct(&raw mut (*this).lock);
        MapStackSegment::construct(&raw mut (*this).background_stacks);
        (*this).scan_simulator_callback = None;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapStackSegment::destroy_4::<allocator<TreeNodeStackSegment>>(&raw mut (*this).background_stacks);
        Mutex::destroy(&raw mut (*this).lock);
    }
}

impl Construct for Stack {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Stack::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for Stack {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Stack::destroy(this) }
}

/// Stack segments that may contain pointers and should be scanned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSegment {
    /// The start and top of the stack. It must be sp <= top <= start.
    /// The top pointer is generally a marker that signals the end of the
    /// interesting stack region in which on-heap pointers can be found.
    pub start: *const rt::c_void,
    pub top: *const rt::c_void,
}

impl StackSegment {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: std::ptr::null::<rt::c_void>(), top: std::ptr::null::<rt::c_void>() } }

    #[inline]
    pub unsafe fn with_stack_start(stack_start: *const rt::c_void, stack_top: *const rt::c_void) -> Self {
        Self { start: stack_start, top: stack_top }
    }
}

impl Stack {
    /// Sets the start of the stack to the provided stack start.
    #[inline]
    pub unsafe fn set_stack_start(this: *mut Self, stack_start: *const rt::c_void, check_for_tls: bool) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock));
        (*this).current_segment.start = stack_start;
        (*this).check_for_tls = check_for_tls;
    }

    #[inline]
    pub unsafe fn stack_start(this: *const Self) -> *const rt::c_void { (*this).current_segment.start }

    /// Push callee-saved registers to the stack, set the stack marker to the
    /// current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn set_marker_and_callback_iterate_pointers_for_testing_closure(
        this: *mut Self,
        mut callback: IteratePointersForTestingClosure,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_iterate_pointers_for_testing_closure),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_3(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<LockMutexClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_3),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_7(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<ParkedJoinClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_7),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_6(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_6),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_12(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_12),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_9(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<ParkedWaitClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_9),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_10(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<GlobalSafepointEnterGlobalSafepointScopeClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_10),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_5(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<ParkedMutexGuardClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_5),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_while_parked_closure_13(
        this: *mut Self,
        mut callback: ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_while_parked_closure_13),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_2(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<DeinitClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_2),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_8(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_8),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_22(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_22),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_3(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_3),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_sleep_in_safepoint_closure(
        this: *mut Self,
        mut callback: SleepInSafepointClosure,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_sleep_in_safepoint_closure),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback_finalize_garbage_collection_closure(
        this: *mut Self,
        mut callback: FinalizeGarbageCollectionClosure,
    ) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl_finalize_garbage_collection_closure),
            );
        } else {
            FinalizeGarbageCollectionClosure::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback_visit_local_roots_closure(
        this: *mut Self,
        mut callback: VisitLocalRootsClosure,
    ) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl_visit_local_roots_closure),
            );
        } else {
            VisitLocalRootsClosure::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback_collect_garbage_for_testing_closure(
        this: *mut Self,
        mut callback: CollectGarbageForTestingClosure,
    ) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl_collect_garbage_for_testing_closure),
            );
        } else {
            CollectGarbageForTestingClosure::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback_collect_garbage_closure(
        this: *mut Self,
        mut callback: HeapCollectGarbageClosure_3,
    ) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl_collect_garbage_closure),
            );
        } else {
            HeapCollectGarbageClosure_3::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback_mark_reachable_objects_closure(
        this: *mut Self,
        mut callback: MarkReachableObjectsClosure,
    ) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl_mark_reachable_objects_closure),
            );
        } else {
            MarkReachableObjectsClosure::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback_take_snapshot_closure(
        this: *mut Self,
        mut callback: TakeSnapshotClosure,
    ) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl_take_snapshot_closure),
            );
        } else {
            TakeSnapshotClosure::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback_write_snapshot_to_disk_after_gc_closure(
        this: *mut Self,
        mut callback: WriteSnapshotToDiskAfterGCClosure,
    ) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl_write_snapshot_to_disk_after_gc_closure),
            );
        } else {
            WriteSnapshotToDiskAfterGCClosure::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn set_marker_if_needed_and_callback_query_objects_closure(
        this: *mut Self,
        mut callback: QueryObjectsClosure,
    ) {
        if !Self::is_marker_set(this) {
            Self::trampoline_callback_helper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::set_marker_and_callback_impl_query_objects_closure),
            );
        } else {
            QueryObjectsClosure::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_background_thread_while_parked_closure_2(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>,
    ) {
        let mut info = PairI32ExecuteBackgroundThreadWhileParkedClosure_2::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(this, &raw mut info as *mut rt::c_void, Some(Self::set_marker_for_background_thread_and_callback_impl_execute_background_thread_while_parked_closure_2));
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_background_thread_while_parked_closure(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteBackgroundThreadWhileParkedClosure<InterpreterCompilationJobExecuteJobImplClosure>,
    ) {
        let mut info = PairI32ExecuteBackgroundThreadWhileParkedClosure::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(
                Self::set_marker_for_background_thread_and_callback_impl_execute_background_thread_while_parked_closure,
            ),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_3(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<LockMutexClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_2::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_3),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_7(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<ParkedJoinClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_8::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_7),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_6(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_11::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_6),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_12(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_15::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_12),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_9(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<ParkedWaitClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_12::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_9),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_10(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<GlobalSafepointEnterGlobalSafepointScopeClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_16::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_10),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_5(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<ParkedMutexGuardClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_13::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_5),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_execute_while_parked_closure_13(
        this: *mut Self,
        thread: i32,
        mut callback: ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>,
    ) {
        let mut info = PairI32ExecuteWhileParkedClosure_10::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_13),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_for_background_thread_and_callback_sleep_in_safepoint_closure(
        this: *mut Self,
        thread: i32,
        mut callback: SleepInSafepointClosure,
    ) {
        let mut info = pair::<i32, *mut SleepInSafepointClosure>::with_u1(thread, &raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::set_marker_for_background_thread_and_callback_impl_sleep_in_safepoint_closure),
        );
    }

    #[inline]
    pub unsafe fn is_marker_set(this: *const Self) -> bool { !(*this).current_segment.top.is_null() }

    /// This method is only safe to use in a safepoint, as it does not take the
    /// mutex for background_stacks.
    #[inline]
    pub unsafe fn has_background_stacks(this: *const Self) -> bool {
        !MapStackSegment::empty(&raw const (*this).background_stacks)
    }

    #[inline]
    pub unsafe fn set_scan_simulator_callback(this: *mut Self, callback: Option<unsafe fn(*mut StackVisitor)>) {
        (*this).scan_simulator_callback = callback;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_iterate_pointers_for_testing_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut IteratePointersForTestingClosure;
        IteratePointersForTestingClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_finalize_garbage_collection_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut FinalizeGarbageCollectionClosure;
        FinalizeGarbageCollectionClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_visit_local_roots_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut VisitLocalRootsClosure;
        VisitLocalRootsClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_collect_garbage_for_testing_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut CollectGarbageForTestingClosure;
        CollectGarbageForTestingClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_collect_garbage_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut HeapCollectGarbageClosure_3;
        HeapCollectGarbageClosure_3::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_mark_reachable_objects_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut MarkReachableObjectsClosure;
        MarkReachableObjectsClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_3(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<LockMutexClosure>;
        ExecuteWhileParkedClosure::<LockMutexClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_7(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<ParkedJoinClosure>;
        ExecuteWhileParkedClosure::<ParkedJoinClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_6(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>;
        ExecuteWhileParkedClosure::<ParkedMutexGuardIfClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_12(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>;
        ExecuteWhileParkedClosure::<AwaitCollectionBackgroundClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_9(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<ParkedWaitClosure>;
        ExecuteWhileParkedClosure::<ParkedWaitClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_10(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<GlobalSafepointEnterGlobalSafepointScopeClosure>;
        ExecuteWhileParkedClosure::<GlobalSafepointEnterGlobalSafepointScopeClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<ParkedMutexGuardClosure>;
        ExecuteWhileParkedClosure::<ParkedMutexGuardClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_while_parked_closure_13(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>;
        ExecuteWhileParkedClosure::<RuntimeWaitUntilBlockedImplClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_2(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<DeinitClosure>;
        ExecuteMainThreadWhileParkedClosure::<DeinitClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_8(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>;
        ExecuteMainThreadWhileParkedClosure::<WaitUntilCompilationJobsDoneClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_22(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback =
            argument as *mut ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>;
        ExecuteMainThreadWhileParkedClosure::<SerializeDeserializeAndVerifyForTestingClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_3(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>;
        ExecuteMainThreadWhileParkedClosure::<AwaitCompileJobsClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_sleep_in_safepoint_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut SleepInSafepointClosure;
        SleepInSafepointClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_take_snapshot_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut TakeSnapshotClosure;
        TakeSnapshotClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_write_snapshot_to_disk_after_gc_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut WriteSnapshotToDiskAfterGCClosure;
        WriteSnapshotToDiskAfterGCClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_query_objects_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut QueryObjectsClosure;
        QueryObjectsClosure::call(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_background_thread_while_parked_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteBackgroundThreadWhileParkedClosure { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteBackgroundThreadWhileParkedClosure);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteBackgroundThreadWhileParkedClosure::<InterpreterCompilationJobExecuteJobImplClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_background_thread_while_parked_closure_2(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteBackgroundThreadWhileParkedClosure_2 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteBackgroundThreadWhileParkedClosure_2);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteBackgroundThreadWhileParkedClosure::<ParseOnBackgroundClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_3(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_2 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_2);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<LockMutexClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_7(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_8 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_8);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<ParkedJoinClosure>::call_2(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_13(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_10 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_10);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<RuntimeWaitUntilBlockedImplClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_6(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_11 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_11);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<ParkedMutexGuardIfClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_9(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_12 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_12);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<ParkedWaitClosure>::call_2(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_13 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_13);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<ParkedMutexGuardClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_12(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_15 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_15);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<AwaitCollectionBackgroundClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_execute_while_parked_closure_10(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let PairI32ExecuteWhileParkedClosure_16 { first: thread, second: callback } =
            *(argument as *mut PairI32ExecuteWhileParkedClosure_16);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        ExecuteWhileParkedClosure::<GlobalSafepointEnterGlobalSafepointScopeClosure>::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }

    #[inline]
    pub unsafe fn set_marker_for_background_thread_and_callback_impl_sleep_in_safepoint_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let pair { first: thread, second: callback } = *(argument as *mut pair<i32, *mut SleepInSafepointClosure>);
        let background_stacks = &raw mut (*stack).background_stacks;
        let mut previous_segment = StackSegment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            let it = MapStackSegment::find(background_stacks, &raw const thread);
            if ne::<i32, StackSegment, TreeNodeStackSegment>(it, MapStackSegment::end(background_stacks)) {
                previous_segment = (*__map_iterator::<TreeIteratorStackSegment>::arrow(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment =
                StackSegment::with_stack_start(platform::Stack::get_effective_stack_start().to_void_ptr(), stack_end);
            platform::Stack::validate_stack_segment(segment.start, segment.top, (*stack).check_for_tls);
            *MapStackSegment::index_4(background_stacks, &raw const thread) = segment;
        }
        SleepInSafepointClosure::call(callback);
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock));
            if !previous_segment.top.is_null() {
                *MapStackSegment::index_4(background_stacks, &raw const thread) = previous_segment;
            } else {
                MapStackSegment::erase_k(background_stacks, &raw const thread);
            }
        }
    }
}

pub trait SetMarkerAndCallback_2<Callback>: Sized {
    unsafe fn set_marker_and_callback(this: *mut Stack, callback: Callback);
}

pub trait SetMarkerAndCallback<T, Callback>: Sized {
    unsafe fn set_marker_and_callback(this: *mut Stack, callback: Callback);
}

#[cfg(feature = "unittests")]
impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_2(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback_2<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>>
    for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_17(this, callback)
    }
}

#[cfg(feature = "cctest")]
impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_14(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>>
    for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_16(this, callback)
    }
}

impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<LockMutexClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteWhileParkedClosure<LockMutexClosure>) {
        Stack::set_marker_and_callback_execute_while_parked_closure_3(this, callback)
    }
}

impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<ParkedJoinClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteWhileParkedClosure<ParkedJoinClosure>) {
        Stack::set_marker_and_callback_execute_while_parked_closure_7(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_15(this, callback)
    }
}

impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>) {
        Stack::set_marker_and_callback_execute_while_parked_closure_6(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback_2<
        ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_11(this, callback)
    }
}

#[cfg(feature = "testing")]
impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<GetNextClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteWhileParkedClosure<GetNextClosure>) {
        Stack::set_marker_and_callback_execute_while_parked_closure(this, callback)
    }
}

impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_12(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_8(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_4(this, callback)
    }
}

impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<ParkedWaitClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteWhileParkedClosure<ParkedWaitClosure>) {
        Stack::set_marker_and_callback_execute_while_parked_closure_9(this, callback)
    }
}

impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<GlobalSafepointEnterGlobalSafepointScopeClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<GlobalSafepointEnterGlobalSafepointScopeClosure>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_10(this, callback)
    }
}

impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<ParkedMutexGuardClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteWhileParkedClosure<ParkedMutexGuardClosure>) {
        Stack::set_marker_and_callback_execute_while_parked_closure_5(this, callback)
    }
}

impl SetMarkerAndCallback_2<ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>,
    ) {
        Stack::set_marker_and_callback_execute_while_parked_closure_13(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
        >,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_24(this, callback)
    }
}

impl SetMarkerAndCallback<DeinitClosure, ExecuteMainThreadWhileParkedClosure<DeinitClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteMainThreadWhileParkedClosure<DeinitClosure>) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_2(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        ConcurrentThreadRunClosure<StateWithRawPointer>,
        ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithRawPointer>>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_12(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestSharedCollectionWithMultipleClientsTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_14(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<SharedHeapTestSharedCollectionWithOneClientTestTestBodyClosure>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_9(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<IsolateTestCrashKeyCallbacksWorkerThreadTestTestBodyClosure>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_5(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_13(this, callback)
    }
}

#[cfg(feature = "shell")]
impl
    SetMarkerAndCallback<
        WaitForAllWorkerAndIsolateThreadsClosure,
        ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_11(this, callback)
    }
}

#[cfg(feature = "shell")]
impl SetMarkerAndCallback<QuitOnceClosure, ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_4(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedOldSpaceTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_16(this, callback)
    }
}

impl
    SetMarkerAndCallback<
        WaitUntilCompilationJobsDoneClosure,
        ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<WaitUntilCompilationJobsDoneClosure>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_8(this, callback)
    }
}

#[cfg(feature = "shell")]
impl
    SetMarkerAndCallback<
        JoinAllWorkerAndIsolateThreadsClosure,
        ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_7(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
        >,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedTrustedLargeObjectSpaceTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_20(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        IsolateParkOnDisposeWrapperClosure,
        ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<IsolateParkOnDisposeWrapperClosure>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_6(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        ConcurrentThreadRunClosure<StateWithHandle>,
        ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<ConcurrentThreadRunClosure<StateWithHandle>>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_10(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedMapSpaceTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_15(this, callback)
    }
}

impl
    SetMarkerAndCallback<
        SerializeDeserializeAndVerifyForTestingClosure,
        ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<SerializeDeserializeAndVerifyForTestingClosure>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_22(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
        >,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            SharedStringsTestInternalizeSharedWithoutSharedStringTableTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_23(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
        >,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadIsParkedTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_21(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedTrustedSpaceTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_18(this, callback)
    }
}

#[cfg(feature = "shell")]
impl SetMarkerAndCallback<MainClosure, ExecuteMainThreadWhileParkedClosure<MainClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteMainThreadWhileParkedClosure<MainClosure>) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerAndCallback<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadRunsWithSafepointsTestTestBodyClosure>) { Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_26(this, callback) }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerAndCallback<
        SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
        ExecuteMainThreadWhileParkedClosure<SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<
            SharedHeapTestConcurrentAllocationInSharedLargeOldSpaceTestTestBodyClosure,
        >,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_19(this, callback)
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerAndCallback<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2, ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: ExecuteMainThreadWhileParkedClosure<ConcurrentAllocationUninitializedTestConcurrentAllocationWhileMainThreadParksAndUnparksTestTestBodyClosure_2>) { Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_25(this, callback) }
}

impl SetMarkerAndCallback<AwaitCompileJobsClosure, ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>>
    for Stack
{
    #[inline(always)]
    unsafe fn set_marker_and_callback(
        this: *mut Self,
        callback: ExecuteMainThreadWhileParkedClosure<AwaitCompileJobsClosure>,
    ) {
        Stack::set_marker_and_callback_execute_main_thread_while_parked_closure_3(this, callback)
    }
}

impl SetMarkerAndCallback_2<SleepInSafepointClosure> for Stack {
    #[inline(always)]
    unsafe fn set_marker_and_callback(this: *mut Self, callback: SleepInSafepointClosure) {
        Stack::set_marker_and_callback_sleep_in_safepoint_closure(this, callback)
    }
}

pub trait SetMarkerForBackgroundThreadAndCallback_2<T, Callback>: Sized {
    unsafe fn set_marker_for_background_thread_and_callback(this: *mut Stack, thread: i32, callback: Callback);
}

pub trait SetMarkerForBackgroundThreadAndCallback<Callback>: Sized {
    unsafe fn set_marker_for_background_thread_and_callback(this: *mut Stack, thread: i32, callback: Callback);
}

impl
    SetMarkerForBackgroundThreadAndCallback_2<
        ParseOnBackgroundClosure,
        ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteBackgroundThreadWhileParkedClosure<ParseOnBackgroundClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_background_thread_while_parked_closure_2(
            this, thread, callback,
        )
    }
}

impl
    SetMarkerForBackgroundThreadAndCallback_2<
        InterpreterCompilationJobExecuteJobImplClosure,
        ExecuteBackgroundThreadWhileParkedClosure<InterpreterCompilationJobExecuteJobImplClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteBackgroundThreadWhileParkedClosure<InterpreterCompilationJobExecuteJobImplClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_background_thread_while_parked_closure(
            this, thread, callback,
        )
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<PersistentHandlesThreadRunClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_2(this, thread, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerForBackgroundThreadAndCallback<
        ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorTrustedToSharedTrustedPointerOnClient>>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_17(this, thread, callback)
    }
}

#[cfg(feature = "cctest")]
impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<StartThreadForTaskAndJoinClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_14(this, thread, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerForBackgroundThreadAndCallback<
        ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorIdentityMapOnClientThread>>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_16(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<LockMutexClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<LockMutexClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_3(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<ParkedJoinClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<ParkedJoinClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_7(this, thread, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>>
    for Stack
{
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<ParkedJoinAllClosure<VectorInfiniteLooperThread>>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_15(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<ParkedMutexGuardIfClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_6(this, thread, callback)
    }
}

#[cfg(feature = "unittests")]
impl
    SetMarkerForBackgroundThreadAndCallback<
        ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
    > for Stack
{
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<TestWithHeapInternalsGarbageCollectionWithLocalHeapTestTestBodyClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_11(this, thread, callback)
    }
}

#[cfg(feature = "testing")]
impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<GetNextClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<GetNextClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<AwaitCollectionBackgroundClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_12(this, thread, callback)
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>>
    for Stack
{
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<ConcurrentBlackAllocationThreadRunClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_8(this, thread, callback)
    }
}

#[cfg(feature = "unittests")]
impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<LocalHandlesThreadRunClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_4(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<ParkedWaitClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<ParkedWaitClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_9(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<GlobalSafepointEnterGlobalSafepointScopeClosure>>
    for Stack
{
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<GlobalSafepointEnterGlobalSafepointScopeClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_10(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<ParkedMutexGuardClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<ParkedMutexGuardClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_5(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: ExecuteWhileParkedClosure<RuntimeWaitUntilBlockedImplClosure>,
    ) {
        Stack::set_marker_for_background_thread_and_callback_execute_while_parked_closure_13(this, thread, callback)
    }
}

impl SetMarkerForBackgroundThreadAndCallback<SleepInSafepointClosure> for Stack {
    #[inline(always)]
    unsafe fn set_marker_for_background_thread_and_callback(
        this: *mut Self,
        thread: i32,
        callback: SleepInSafepointClosure,
    ) {
        Stack::set_marker_for_background_thread_and_callback_sleep_in_safepoint_closure(this, thread, callback)
    }
}

impl New for StackSegment {
    #[inline(always)]
    unsafe fn new() -> Self { StackSegment::new() }
}

impl Stack {
    /// Returns true if |slot| is part of the stack and false otherwise.
    /// It is a static method, ignoring the set stack start and marker, but it
    /// considers the ASAN stack and SafeStack.
    pub unsafe fn is_on_stack(slot: *const rt::c_void) -> bool {
        platform::Stack::get_current_stack_position().to_void_ptr() as *const rt::c_void <= slot
            && slot <= platform::Stack::get_stack_start().to_void_ptr() as *const rt::c_void
    }
}

/// This method should never be inlined to ensure that a possible redzone cannot
/// contain any data that needs to be scanned.
#[inline(never)]
pub unsafe fn iterate_pointers_in_stack(visitor: *mut StackVisitor, segment: *const StackSegment) {
    check_not_null!((*segment).top, c"(segment.top) != nullptr");
    check_not_null!((*segment).start, c"(segment.start) != nullptr");
    let _cmp = cmp_ge_impl_void((*segment).start, (*segment).top);
    rt::check!(_cmp, v8_fatal, c"segment.start >= segment.top");
    // All supported platforms should have their stack aligned to at least
    // sizeof(void*).
    let _cmp = cmp_eq_impl_usize(0, (*segment).top as usize & (size_of::<*mut rt::c_void>() - 1));
    rt::check!(_cmp, v8_fatal, c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)");
    let _cmp = cmp_eq_impl_usize(0, (*segment).start as usize & (size_of::<*mut rt::c_void>() - 1));
    rt::check!(_cmp, v8_fatal, c"0u == reinterpret_cast<uintptr_t>(segment.start) & (kMinStackAlignment - 1)");
    let mut current = (*segment).top as *const *const rt::c_void;
    while (current as *const rt::c_void) < (*segment).start {
        'next: {
            // MSAN: Instead of unpoisoning the whole stack, the slot's value is copied
            // into a local which is unpoisoned.
            let address = *current;
            if address.is_null() {
                break 'next;
            }
            ((**(visitor as *const *const StackVisitorVtable)).visit_pointer)(visitor, address);
        }
        current = current.add(1);
    }
}

impl Stack {
    /// This method combines SetMarkerAndCallback with pointer iteration, including
    /// background stacks. Callee-saved registers are pushed to the stack and then
    /// a word-aligned iteration of the stack is performed. Slot values are passed
    /// on to `visitor`. To be used for testing.
    pub unsafe fn iterate_pointers_for_testing(this: *mut Self, visitor: *mut StackVisitor) {
        Self::set_marker_and_callback_iterate_pointers_for_testing_closure(
            this,
            IteratePointersForTestingClosure { this_: this, visitor },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratePointersForTestingClosure {
    pub this_: *mut Stack,
    pub visitor: *mut StackVisitor,
}

impl IteratePointersForTestingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Stack::iterate_pointers_until_marker((*this).this_, (*this).visitor);
        Stack::iterate_background_stacks((*this).this_, (*this).visitor);
    }
}

impl Stack {
    /// Word-aligned iteration of the stack, starting at the `stack_marker`
    /// and going to the stack start. Slot values are passed on to `visitor`.
    pub unsafe fn iterate_pointers_until_marker(this: *const Self, visitor: *mut StackVisitor) {
        Self::iterate_pointers_in_segment(this, visitor, (*this).current_segment);
    }

    /// Word-aligned iteration of the stack, starting at the `stack_marker`
    /// and going to the given address. Slot values are passed on to `visitor`.
    pub unsafe fn iterate_pointers_from_address_until_marker(
        this: *const Self,
        visitor: *mut StackVisitor,
        address: *const rt::c_void,
    ) {
        let segment = StackSegment::with_stack_start(address, (*this).current_segment.top);
        Self::iterate_pointers_in_segment(this, visitor, segment);
    }

    pub unsafe fn iterate_pointers_in_segment(this: *const Self, visitor: *mut StackVisitor, segment: StackSegment) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        rt::object!(s = SuspendTagCheckingScope::construct());
        iterate_pointers_in_stack(visitor, &raw const segment);
        if (*this).scan_simulator_callback.is_some() {
            rt::known((*this).scan_simulator_callback)(visitor);
        }
    }

    /// Iterate just the background stacks, if any.
    pub unsafe fn iterate_background_stacks(this: *const Self, visitor: *mut StackVisitor) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        rt::object!(s = SuspendTagCheckingScope::construct());
        let mut begin = MapStackSegment::begin_const(&raw const (*this).background_stacks);
        let end = MapStackSegment::end_const(&raw const (*this).background_stacks);
        while ne_tree_const_iterator::<i32, StackSegment, TreeNodeStackSegment>(begin, end) {
            let parts = __map_const_iterator::<TreeConstIteratorI32ValueTypeStackSegment>::deref(&raw const begin);
            let segment = &raw const (*parts).second;
            // All supported platforms should have their stack aligned to at least
            // sizeof(void*).
            let _cmp = cmp_eq_impl_usize(0, (*segment).top as usize & (size_of::<*mut rt::c_void>() - 1));
            rt::check!(_cmp, v8_fatal, c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)");
            iterate_pointers_in_stack(visitor, segment);
            __map_const_iterator::<TreeConstIteratorI32ValueTypeStackSegment>::inc(&raw mut begin);
        }
    }

    #[inline(never)]
    pub unsafe fn trampoline_callback_helper(
        this: *mut Self,
        argument: *mut rt::c_void,
        callback: Option<unsafe fn(*mut Self, *mut rt::c_void, *const rt::c_void)>,
    ) {
        push_all_registers_and_iterate_stack(this, argument, callback);
        // TODO(chromium:1056170): Add support for SIMD and/or filtering.
    }
}
