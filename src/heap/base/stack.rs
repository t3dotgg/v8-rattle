// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.cc, src/heap/base/stack.h

use crate::lib::__tree::{__tree_const_iterator_593e, __tree_iterator_50e4, __tree_node_cc8f};
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_pair_i32_Lambda_ptr_02455,
    __Cr_pair_i32_Lambda_ptr_1ad34, __Cr_pair_i32_Lambda_ptr_54506, __Cr_pair_i32_Lambda_ptr_5e741,
    __Cr_pair_i32_Lambda_ptr_92a7f, __Cr_pair_i32_Lambda_ptr_b09d8, __Cr_pair_i32_Lambda_ptr_b7016,
    __Cr_pair_i32_Lambda_ptr_be2ca, __Cr_pair_i32_Lambda_ptr_da098, __Cr_pair_i32_Lambda_ptr_ef97e, pair,
};
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator, map_i32_Segment};
use crate::src::base::logging::{CmpEQImpl_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda;
use crate::src::copies::base::logging::CmpGEImpl_const_void_ptr_const_void_ptr;
use crate::src::execution::isolate::Isolate_Deinit_Lambda;
use crate::src::heap::base::asm::x64::push_registers_asm::PushAllRegistersAndIterateStack;
use crate::src::heap::base::memory_tagging::SuspendTagCheckingScope;
use crate::src::heap::collection_barrier::CollectionBarrier_AwaitCollectionBackground_Lambda;
use crate::src::heap::cppgc_internal::heap::Heap_FinalizeGarbageCollection_Lambda;
use crate::src::heap::cppgc_internal::marker::MarkerBase_VisitLocalRoots_Lambda;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap_CollectGarbageForTesting_Lambda;
use crate::src::heap::heap::{Heap_CollectGarbage_Lambda_1511, UnreachableObjectsFilter_MarkReachableObjects_Lambda};
use crate::src::heap::local_heap::{
    LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda, LocalHeap_ExecuteMainThreadWhileParked_Lambda,
    LocalHeap_ExecuteWhileParked_Lambda, LocalHeap_SleepInSafepoint_Lambda,
};
use crate::src::heap::parked_scope::{
    ParkedMutexGuardIf_ctor_Lambda, ParkedMutexGuard_ctor_Lambda, ParkingSemaphore_ParkedWait_Lambda,
    ParkingThread_ParkedJoin_Lambda,
};
use crate::src::heap::safepoint::{GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392, IsolateSafepoint_LockMutex_Lambda};
use crate::src::interpreter::interpreter::InterpreterCompilationJob_ExecuteJobImpl_Lambda;
use crate::src::maglev::maglev_concurrent_dispatcher::MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda;
use crate::src::parsing::parser::Parser_ParseOnBackground_Lambda;
use crate::src::profiler::heap_profiler::{
    HeapProfiler_QueryObjects_Lambda, HeapProfiler_TakeSnapshot_Lambda, HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda,
};
use crate::src::runtime::runtime_test::__RT_impl_Runtime_WaitUntilBlocked_Lambda;
use crate::src::snapshot::snapshot::Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda;

impl Stack {
    /// Returns true if |slot| is part of the stack and false otherwise.
    /// It is a static method, ignoring the set stack start and marker, but it
    /// considers the ASAN stack and SafeStack.
    pub unsafe fn IsOnStack(slot: *const rt::c_void) -> bool {
        crate::src::base::platform::platform::Stack::GetCurrentStackPosition().to_void_ptr() as *const rt::c_void
            <= slot
            && slot <= crate::src::base::platform::platform::Stack::GetStackStart().to_void_ptr() as *const rt::c_void
    }
}

/// This method should never be inlined to ensure that a possible redzone cannot
/// contain any data that needs to be scanned.
#[inline(never)]
pub unsafe fn IteratePointersInStack(visitor: *mut StackVisitor, segment: *const Stack_Segment) {
    rt::check!(!(*segment).top.is_null(), V8_Fatal, c"(segment.top) != nullptr");
    rt::check!(!(*segment).start.is_null(), V8_Fatal, c"(segment.start) != nullptr");
    let _cmp = CmpGEImpl_const_void_ptr_const_void_ptr((*segment).start, (*segment).top);
    rt::check!(_cmp, V8_Fatal, c"segment.start >= segment.top");
    // All supported platforms should have their stack aligned to at least
    // sizeof(void*).
    let _cmp = CmpEQImpl_usize(0, (*segment).top as usize & (size_of::<*mut rt::c_void>() - 1));
    rt::check!(_cmp, V8_Fatal, c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)");
    let _cmp = CmpEQImpl_usize(0, (*segment).start as usize & (size_of::<*mut rt::c_void>() - 1));
    rt::check!(_cmp, V8_Fatal, c"0u == reinterpret_cast<uintptr_t>(segment.start) & (kMinStackAlignment - 1)");
    let mut current = (*segment).top as *const *const rt::c_void;
    while (current as *const rt::c_void) < (*segment).start {
        'next: {
            // MSAN: Instead of unpoisoning the whole stack, the slot's value is copied
            // into a local which is unpoisoned.
            let address = *current;
            if address.is_null() {
                break 'next;
            }
            ((**(visitor as *const *const StackVisitor_vtable)).VisitPointer)(visitor, address);
        }
        current = current.add(1);
    }
}

impl Stack {
    /// This method combines SetMarkerAndCallback with pointer iteration, including
    /// background stacks. Callee-saved registers are pushed to the stack and then
    /// a word-aligned iteration of the stack is performed. Slot values are passed
    /// on to `visitor`. To be used for testing.
    pub unsafe fn IteratePointersForTesting(this: *mut Self, visitor: *mut StackVisitor) {
        Self::base_SetMarkerAndCallback_Lambda_Lambda_72_12877(
            this,
            Stack_IteratePointersForTesting_Lambda { this_: this, visitor },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_IteratePointersForTesting_Lambda {
    pub this_: *mut Stack,
    pub visitor: *mut StackVisitor,
}

impl Stack_IteratePointersForTesting_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        Stack::IteratePointersUntilMarker((*this).this_, (*this).visitor);
        Stack::IterateBackgroundStacks((*this).this_, (*this).visitor);
    }
}

impl Stack {
    /// Word-aligned iteration of the stack, starting at the `stack_marker_`
    /// and going to the stack start. Slot values are passed on to `visitor`.
    pub unsafe fn IteratePointersUntilMarker(this: *const Self, visitor: *mut StackVisitor) {
        Self::IteratePointersInSegment(this, visitor, (*this).current_segment_);
    }

    /// Word-aligned iteration of the stack, starting at the `stack_marker_`
    /// and going to the given address. Slot values are passed on to `visitor`.
    pub unsafe fn IteratePointersFromAddressUntilMarker(
        this: *const Self,
        visitor: *mut StackVisitor,
        address: *const rt::c_void,
    ) {
        let segment = Stack_Segment::new_void_ptr(address, (*this).current_segment_.top);
        Self::IteratePointersInSegment(this, visitor, segment);
    }

    pub unsafe fn IteratePointersInSegment(this: *const Self, visitor: *mut StackVisitor, segment: Stack_Segment) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        rt::local!(s, SuspendTagCheckingScope);
        SuspendTagCheckingScope::ctor(s);
        let _s = rt::guard(s);
        IteratePointersInStack(visitor, &raw const segment);
        if (*this).scan_simulator_callback_.is_some() {
            rt::known((*this).scan_simulator_callback_)(visitor);
        }
    }

    /// Iterate just the background stacks, if any.
    pub unsafe fn IterateBackgroundStacks(this: *const Self, visitor: *mut StackVisitor) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        rt::local!(s, SuspendTagCheckingScope);
        SuspendTagCheckingScope::ctor(s);
        let _s = rt::guard(s);
        let mut begin_1 = map_i32_Segment::begin_const::<__tree_node_cc8f>(&raw const (*this).background_stacks_);
        let end_1 = map_i32_Segment::end_const::<__tree_node_cc8f>(&raw const (*this).background_stacks_);
        while __Cr_op_ne_T_T_02a41::<i32, Stack_Segment, __tree_node_cc8f>(begin_1, end_1) {
            let parts =
                __map_const_iterator::<__tree_const_iterator_593e>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let segment = __Cr_get_T_604_94f2d::<i32, Stack_Segment>(parts);
            // All supported platforms should have their stack aligned to at least
            // sizeof(void*).
            let _cmp = CmpEQImpl_usize(0, (*segment).top as usize & (size_of::<*mut rt::c_void>() - 1));
            rt::check!(_cmp, V8_Fatal, c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)");
            IteratePointersInStack(visitor, segment);
            __map_const_iterator::<__tree_const_iterator_593e>::op_inc(&raw mut begin_1);
        }
    }

    #[inline(never)]
    pub unsafe fn TrampolineCallbackHelper(
        this: *mut Self,
        argument: *mut rt::c_void,
        callback: Option<unsafe fn(*mut Self, *mut rt::c_void, *const rt::c_void)>,
    ) {
        PushAllRegistersAndIterateStack(this, argument, callback);
        // TODO(chromium:1056170): Add support for SIMD and/or filtering.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackVisitor_vtable {
    pub destroy: unsafe fn(*mut StackVisitor),
    pub delete: unsafe fn(*mut StackVisitor),
    pub VisitPointer: unsafe fn(*mut StackVisitor, *const rt::c_void),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackVisitor {
    pub vptr: *const rt::Table,
}

pub static StackVisitor_VTABLE: rt::Const<(rt::VTable<StackVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackVisitor_vtable {
        destroy: StackVisitor::dtor,
        delete: |p0| unsafe {
            StackVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointer: |p0, p1| rt::pure_virtual(),
    },
},));

impl StackVisitor {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const StackVisitor_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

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
    pub current_segment_: Stack_Segment,
    pub check_for_tls_: bool,
    pub lock_: Mutex,
    pub background_stacks_: map_i32_Segment,
    pub scan_simulator_callback_: Option<unsafe fn(*mut StackVisitor)>,
}

impl Stack {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).current_segment_ = Stack_Segment::new();
        (*this).check_for_tls_ = false;
        Mutex::ctor(&raw mut (*this).lock_);
        map_i32_Segment::ctor(&raw mut (*this).background_stacks_);
        (*this).scan_simulator_callback_ = None;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_i32_Segment::__Cr_dtor_d75ed(&raw mut (*this).background_stacks_);
        Mutex::dtor(&raw mut (*this).lock_);
    }

    /// Sets the start of the stack to the provided stack start.
    #[inline]
    pub unsafe fn SetStackStart(this: *mut Self, stack_start: *const rt::c_void, check_for_tls: bool) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).lock_));
        (*this).current_segment_.start = stack_start;
        (*this).check_for_tls_ = check_for_tls;
    }

    #[inline]
    pub unsafe fn stack_start(this: *const Self) -> *const rt::c_void { (*this).current_segment_.start }

    /// Push callee-saved registers to the stack, set the stack marker to the
    /// current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_12877(
        this: *mut Self,
        mut callback: Stack_IteratePointersForTesting_Lambda,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_6394b),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_17746(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<IsolateSafepoint_LockMutex_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_2f7ba),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_bde33(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoin_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_f2a1c),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_e145c(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuardIf_ctor_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_a4e0e),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_b0f1b(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<CollectionBarrier_AwaitCollectionBackground_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_bf6e8),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_508dd(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingSemaphore_ParkedWait_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_079b5),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_2ad11(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_b6155),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_27b87(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuard_ctor_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_1411a),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_151ff(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<__RT_impl_Runtime_WaitUntilBlocked_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_7f872),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_a17a2(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<Isolate_Deinit_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3c6ea),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_fc6ec(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_a02bd),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_f2582(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<
            Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda,
        >,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_4a9ce),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_2e86b(
        this: *mut Self,
        mut callback: LocalHeap_ExecuteMainThreadWhileParked_Lambda<MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda>,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_8b98f),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerAndCallback_Lambda_Lambda_72_58a4e(
        this: *mut Self,
        mut callback: LocalHeap_SleepInSafepoint_Lambda,
    ) {
        Self::TrampolineCallbackHelper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_39063),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_11ada(
        this: *mut Self,
        mut callback: Heap_FinalizeGarbageCollection_Lambda,
    ) {
        if !Self::IsMarkerSet(this) {
            Self::TrampolineCallbackHelper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_60ce3),
            );
        } else {
            Heap_FinalizeGarbageCollection_Lambda::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_a9e46(
        this: *mut Self,
        mut callback: MarkerBase_VisitLocalRoots_Lambda,
    ) {
        if !Self::IsMarkerSet(this) {
            Self::TrampolineCallbackHelper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_af522),
            );
        } else {
            MarkerBase_VisitLocalRoots_Lambda::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_bdb6a(
        this: *mut Self,
        mut callback: CppHeap_CollectGarbageForTesting_Lambda,
    ) {
        if !Self::IsMarkerSet(this) {
            Self::TrampolineCallbackHelper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_537d9),
            );
        } else {
            CppHeap_CollectGarbageForTesting_Lambda::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_62c8c(
        this: *mut Self,
        mut callback: Heap_CollectGarbage_Lambda_1511,
    ) {
        if !Self::IsMarkerSet(this) {
            Self::TrampolineCallbackHelper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3c18c),
            );
        } else {
            Heap_CollectGarbage_Lambda_1511::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_0de86(
        this: *mut Self,
        mut callback: UnreachableObjectsFilter_MarkReachableObjects_Lambda,
    ) {
        if !Self::IsMarkerSet(this) {
            Self::TrampolineCallbackHelper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ccca5),
            );
        } else {
            UnreachableObjectsFilter_MarkReachableObjects_Lambda::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_9aa69(
        this: *mut Self,
        mut callback: HeapProfiler_TakeSnapshot_Lambda,
    ) {
        if !Self::IsMarkerSet(this) {
            Self::TrampolineCallbackHelper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_e0e03),
            );
        } else {
            HeapProfiler_TakeSnapshot_Lambda::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_18b75(
        this: *mut Self,
        mut callback: HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda,
    ) {
        if !Self::IsMarkerSet(this) {
            Self::TrampolineCallbackHelper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_478e8),
            );
        } else {
            HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerIfNeededAndCallback_Lambda_Lambda_78_9a6dd(
        this: *mut Self,
        mut callback: HeapProfiler_QueryObjects_Lambda,
    ) {
        if !Self::IsMarkerSet(this) {
            Self::TrampolineCallbackHelper(
                this,
                &raw mut callback as *mut rt::c_void,
                Some(Self::base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_8bf6e),
            );
        } else {
            HeapProfiler_QueryObjects_Lambda::call(&raw const callback);
        }
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_f5b19(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<Parser_ParseOnBackground_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_54506::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f9981),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_03b11(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<
            InterpreterCompilationJob_ExecuteJobImpl_Lambda,
        >,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_be2ca::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_dfca5),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_fac16(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<IsolateSafepoint_LockMutex_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_b09d8::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f7f5f),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_14d1f(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoin_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_92a7f::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_abf01),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_ca8a4(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuardIf_ctor_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_da098::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_63393),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_7f70b(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<CollectionBarrier_AwaitCollectionBackground_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_1ad34::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_71dfe),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_eeb88(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkingSemaphore_ParkedWait_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_b7016::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1f3a2),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_3d9ee(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_02455::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_27595),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_2e722(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuard_ctor_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_5e741::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_6d7b0),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_98b4a(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_ExecuteWhileParked_Lambda<__RT_impl_Runtime_WaitUntilBlocked_Lambda>,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_ef97e::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_82242),
        );
    }

    #[inline(always)]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallback_Lambda_i32_Lambda_91_2123c(
        this: *mut Self,
        thread: i32,
        mut callback: LocalHeap_SleepInSafepoint_Lambda,
    ) {
        let mut info =
            pair::<i32, *mut LocalHeap_SleepInSafepoint_Lambda>::__Cr_new_T_T_155_a811d(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_54f08),
        );
    }

    #[inline]
    pub unsafe fn IsMarkerSet(this: *const Self) -> bool { !(*this).current_segment_.top.is_null() }

    /// This method is only safe to use in a safepoint, as it does not take the
    /// mutex for background_stacks_.
    #[inline]
    pub unsafe fn HasBackgroundStacks(this: *const Self) -> bool {
        !map_i32_Segment::empty(&raw const (*this).background_stacks_)
    }

    #[inline]
    pub unsafe fn SetScanSimulatorCallback(this: *mut Self, callback: Option<unsafe fn(*mut StackVisitor)>) {
        (*this).scan_simulator_callback_ = callback;
    }
}

/// Stack segments that may contain pointers and should be scanned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_Segment {
    /// The start and top of the stack. It must be sp <= top <= start.
    /// The top pointer is generally a marker that signals the end of the
    /// interesting stack region in which on-heap pointers can be found.
    pub start: *const rt::c_void,
    pub top: *const rt::c_void,
}

impl Stack_Segment {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: std::ptr::null::<rt::c_void>(), top: std::ptr::null::<rt::c_void>() } }

    #[inline]
    pub unsafe fn new_void_ptr(stack_start: *const rt::c_void, stack_top: *const rt::c_void) -> Self {
        Self { start: stack_start, top: stack_top }
    }
}

impl Stack {
    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_6394b(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut Stack_IteratePointersForTesting_Lambda;
        Stack_IteratePointersForTesting_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_60ce3(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut Heap_FinalizeGarbageCollection_Lambda;
        Heap_FinalizeGarbageCollection_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_af522(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut MarkerBase_VisitLocalRoots_Lambda;
        MarkerBase_VisitLocalRoots_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_537d9(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut CppHeap_CollectGarbageForTesting_Lambda;
        CppHeap_CollectGarbageForTesting_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3c18c(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut Heap_CollectGarbage_Lambda_1511;
        Heap_CollectGarbage_Lambda_1511::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_ccca5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut UnreachableObjectsFilter_MarkReachableObjects_Lambda;
        UnreachableObjectsFilter_MarkReachableObjects_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_2f7ba(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<IsolateSafepoint_LockMutex_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<IsolateSafepoint_LockMutex_Lambda>::internal_call_dd494(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_f2a1c(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoin_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoin_Lambda>::internal_call_b6727(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_a4e0e(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuardIf_ctor_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<ParkedMutexGuardIf_ctor_Lambda>::internal_call_698ad(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_bf6e8(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback =
            argument as *mut LocalHeap_ExecuteWhileParked_Lambda<CollectionBarrier_AwaitCollectionBackground_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<CollectionBarrier_AwaitCollectionBackground_Lambda>::internal_call_3c189(
            callback,
        );
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_079b5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingSemaphore_ParkedWait_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingSemaphore_ParkedWait_Lambda>::internal_call_251ce(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_b6155(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback =
            argument as *mut LocalHeap_ExecuteWhileParked_Lambda<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>;
        LocalHeap_ExecuteWhileParked_Lambda::<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>::internal_call_956ca(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_1411a(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuard_ctor_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<ParkedMutexGuard_ctor_Lambda>::internal_call_9a88a(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_7f872(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteWhileParked_Lambda<__RT_impl_Runtime_WaitUntilBlocked_Lambda>;
        LocalHeap_ExecuteWhileParked_Lambda::<__RT_impl_Runtime_WaitUntilBlocked_Lambda>::internal_call_96a47(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_3c6ea(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<Isolate_Deinit_Lambda>;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<Isolate_Deinit_Lambda>::internal_call_86ba9(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_a02bd(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<OptimizingCompileDispatcher_WaitUntilCompilationJobsDone_Lambda>::internal_call_5d9ee(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_4a9ce(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<
                Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda,
            >;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda>::internal_call_bb849(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_8b98f(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument
            as *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda>;
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<MaglevConcurrentDispatcher_AwaitCompileJobs_Lambda>::internal_call_63ec6(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_39063(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut LocalHeap_SleepInSafepoint_Lambda;
        LocalHeap_SleepInSafepoint_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_e0e03(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut HeapProfiler_TakeSnapshot_Lambda;
        HeapProfiler_TakeSnapshot_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_478e8(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda;
        HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_175_8bf6e(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment_;
        (*stack).current_segment_.top = stack_end;
        crate::src::base::platform::platform::Stack::ValidateStackSegment(
            (*stack).current_segment_.start,
            (*stack).current_segment_.top,
            (*stack).check_for_tls_,
        );
        let callback = argument as *mut HeapProfiler_QueryObjects_Lambda;
        HeapProfiler_QueryObjects_Lambda::call(callback);
        (*stack).current_segment_ = previous_segment;
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_dfca5(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_be2ca);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<InterpreterCompilationJob_ExecuteJobImpl_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<InterpreterCompilationJob_ExecuteJobImpl_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda::<InterpreterCompilationJob_ExecuteJobImpl_Lambda>::internal_call_4d0c5(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f9981(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_54506);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<Parser_ParseOnBackground_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda<Parser_ParseOnBackground_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda::<Parser_ParseOnBackground_Lambda>::internal_call_30719(
            *callback,
        );
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_f7f5f(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_b09d8);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<IsolateSafepoint_LockMutex_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<IsolateSafepoint_LockMutex_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<IsolateSafepoint_LockMutex_Lambda>::internal_call_dd494(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_abf01(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_92a7f);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoin_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingThread_ParkedJoin_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingThread_ParkedJoin_Lambda>::internal_call_b6727(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_82242(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_ef97e);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<__RT_impl_Runtime_WaitUntilBlocked_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<__RT_impl_Runtime_WaitUntilBlocked_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<__RT_impl_Runtime_WaitUntilBlocked_Lambda>::internal_call_96a47(
            *callback,
        );
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_63393(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_da098);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuardIf_ctor_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuardIf_ctor_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<ParkedMutexGuardIf_ctor_Lambda>::internal_call_698ad(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_1f3a2(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_b7016);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingSemaphore_ParkedWait_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkingSemaphore_ParkedWait_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<ParkingSemaphore_ParkedWait_Lambda>::internal_call_251ce(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_6d7b0(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_5e741);
        let thread = __Cr_get_T_610_8d36b::<i32, *mut LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuard_ctor_Lambda>>(
            &raw mut parts,
        );
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<ParkedMutexGuard_ctor_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<ParkedMutexGuard_ctor_Lambda>::internal_call_9a88a(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_71dfe(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_1ad34);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<CollectionBarrier_AwaitCollectionBackground_Lambda>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<CollectionBarrier_AwaitCollectionBackground_Lambda>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<CollectionBarrier_AwaitCollectionBackground_Lambda>::internal_call_3c189(
            *callback,
        );
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_27595(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_02455);
        let thread = __Cr_get_T_610_8d36b::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>,
        >(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<
            i32,
            *mut LocalHeap_ExecuteWhileParked_Lambda<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>,
        >(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_ExecuteWhileParked_Lambda::<GlobalSafepoint_EnterGlobalSafepointScope_Lambda_392>::internal_call_956ca(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_54f08(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut pair<i32, *mut LocalHeap_SleepInSafepoint_Lambda>);
        let thread = __Cr_get_T_610_8d36b::<i32, *mut LocalHeap_SleepInSafepoint_Lambda>(&raw mut parts);
        let callback = __Cr_get_T_610_04e97::<i32, *mut LocalHeap_SleepInSafepoint_Lambda>(&raw mut parts);
        let background_stacks = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::__Cr_find_i32_ref_11059(background_stacks, thread);
            if __Cr_op_ne_T_T_c0603::<i32, Stack_Segment, __tree_node_cc8f>(
                it,
                map_i32_Segment::end::<__tree_node_cc8f>(background_stacks),
            ) {
                previous_segment =
                    (*__map_iterator::<__tree_iterator_50e4>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            }
            // This implicitly uses the current values (if applicable) for:
            // - asan_fake_start
            // - unsafe stack start
            // - unsafe stack top
            let segment = Stack_Segment::new_void_ptr(
                crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr(),
                stack_end,
            );
            crate::src::base::platform::platform::Stack::ValidateStackSegment(
                segment.start,
                segment.top,
                (*stack).check_for_tls_,
            );
            *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = segment;
        }
        LocalHeap_SleepInSafepoint_Lambda::call(*callback);
        {
            let _guard_2 = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::__Cr_op_index_i32_ref_a3c7a(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::__Cr_erase_i32_ref_3a83e(background_stacks, thread);
            }
        }
    }
}
