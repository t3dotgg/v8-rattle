// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.cc, src/heap/base/stack.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::logging::{CmpEQImpl_u32_usize, CmpGEImpl_const_void_ptr_const_void_ptr};
use crate::src::copies::lib::__utility::pair::{
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_2da94,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4a830,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_6233a,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_7d9de,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9cd34,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_afb28,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_c9393,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_d27af,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_da98c,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_ec2da,
    __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_f9c94,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_096f9,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_356df,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_35d56,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_70aa7,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_73be3,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9b702,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_ae87c,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_c1442,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_d9de1,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_e3320,
    __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_eee6c, __Cr_pair_i32_Lambda_ptr_02455,
    __Cr_pair_i32_Lambda_ptr_1ad34, __Cr_pair_i32_Lambda_ptr_54506, __Cr_pair_i32_Lambda_ptr_5e741,
    __Cr_pair_i32_Lambda_ptr_92a7f, __Cr_pair_i32_Lambda_ptr_b09d8, __Cr_pair_i32_Lambda_ptr_b3656,
    __Cr_pair_i32_Lambda_ptr_b7016, __Cr_pair_i32_Lambda_ptr_be2ca, __Cr_pair_i32_Lambda_ptr_da098,
    __Cr_pair_i32_Lambda_ptr_ef97e, get_0_const_i32_Segment, get_1_const_i32_Segment, pair_const_i32_Segment,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_e44f, __map_iterator_cf98, map_i32_Segment, op_ne___map_const_iterator_e44f_ref,
    op_ne___map_iterator_cf98_ref,
};
use crate::src::heap::base::asm::x64::push_registers_asm::PushAllRegistersAndIterateStack;
use crate::src::heap::base::memory_tagging::SuspendTagCheckingScope;
use crate::src::heap::cppgc_internal::heap::Heap_FinalizeGarbageCollection_Lambda;
use crate::src::heap::cppgc_internal::marker::MarkerBase_VisitLocalRoots_Lambda;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap_CollectGarbageForTesting_Lambda;
use crate::src::heap::heap::{Heap_CollectGarbage_Lambda_1511, UnreachableObjectsFilter_MarkReachableObjects_Lambda};
use crate::src::heap::local_heap::{
    LocalHeap_SleepInSafepoint_Lambda, internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_6d262,
    internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_d58a4,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4f1fe,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_62028,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_71b94,
    internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cedb0,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce,
};
use crate::src::profiler::heap_profiler::{
    HeapProfiler_QueryObjects_Lambda, HeapProfiler_TakeSnapshot_Lambda, HeapProfiler_WriteSnapshotToDiskAfterGC_Lambda,
};

impl Stack {
    // static
    pub unsafe fn IsOnStack(slot: *const rt::c_void) -> bool {
        crate::src::base::platform::platform::Stack::GetCurrentStackPosition().to_void_ptr() as *const rt::c_void
            <= slot
            && slot <= crate::src::base::platform::platform::Stack::GetStackStart().to_void_ptr() as *const rt::c_void
    }
}

#[inline(never)]
pub unsafe fn IteratePointersInStack(visitor: *mut StackVisitor, segment: *const Stack_Segment) {
    rt::check!(!(*segment).top.is_null(), V8_Fatal, c"(segment.top) != nullptr");
    rt::check!(!(*segment).start.is_null(), V8_Fatal, c"(segment.start) != nullptr");
    let _cmp = CmpGEImpl_const_void_ptr_const_void_ptr((*segment).start, (*segment).top);
    rt::check!(_cmp, V8_Fatal, c"segment.start >= segment.top");
    // All supported platforms should have their stack aligned to at least
    // sizeof(void*).
    let kMinStackAlignment: usize = size_of::<*mut rt::c_void>();
    let _cmp = CmpEQImpl_u32_usize(0, (*segment).top as usize & kMinStackAlignment.wrapping_sub(1));
    rt::check!(_cmp, V8_Fatal, c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)");
    let _cmp = CmpEQImpl_u32_usize(0, (*segment).start as usize & kMinStackAlignment.wrapping_sub(1));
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
    pub unsafe fn IteratePointersUntilMarker(this: *const Self, visitor: *mut StackVisitor) {
        Self::IteratePointersInSegment(this, visitor, (*this).current_segment_);
    }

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
        let mut s = rt::room!(SuspendTagCheckingScope);
        SuspendTagCheckingScope::ctor(&raw mut s);
        let _s = rt::guard(&raw mut s);
        IteratePointersInStack(visitor, &raw const segment);
        if (*this).scan_simulator_callback_.is_some() {
            rt::known((*this).scan_simulator_callback_)(visitor);
        }
    }

    pub unsafe fn IterateBackgroundStacks(this: *const Self, visitor: *mut StackVisitor) {
        // Temporarily stop checking MTE tags whilst scanning the stack (whilst V8
        // may not be tagging its portion of the stack, higher frames from the OS or
        // libc could be using stack tagging.)
        let mut s = rt::room!(SuspendTagCheckingScope);
        SuspendTagCheckingScope::ctor(&raw mut s);
        let _s = rt::guard(&raw mut s);
        let mut begin_1 = map_i32_Segment::begin(&raw const (*this).background_stacks_);
        let end_1 = map_i32_Segment::end_const(&raw const (*this).background_stacks_);
        while op_ne___map_const_iterator_e44f_ref(begin_1, end_1) {
            let parts: *const pair_const_i32_Segment = __map_const_iterator_e44f::op_deref(&raw const begin_1);
            let unused_: *const i32 = get_0_const_i32_Segment(parts);
            let segment: *const Stack_Segment = get_1_const_i32_Segment(parts);
            // All supported platforms should have their stack aligned to at least
            // sizeof(void*).
            let kMinStackAlignment: usize = size_of::<*mut rt::c_void>();
            let _cmp = CmpEQImpl_u32_usize(0, (*segment).top as usize & kMinStackAlignment.wrapping_sub(1));
            rt::check!(_cmp, V8_Fatal, c"0u == reinterpret_cast<uintptr_t>(segment.top) & (kMinStackAlignment - 1)");
            IteratePointersInStack(visitor, segment);
            __map_const_iterator_e44f::op_inc(&raw mut begin_1);
        }
    }

    #[inline(never)]
    pub unsafe fn TrampolineCallbackHelper(
        this: *mut Self,
        argument: *mut rt::c_void,
        callback: Option<unsafe fn(*mut Self, *mut rt::c_void, *const rt::c_void)>,
    ) {
        PushAllRegistersAndIterateStack(this, argument, callback);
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

// Abstraction over the stack. Supports handling of:
// - native stack;
// - ASAN/MSAN;
// - SafeStack: https://releases.llvm.org/10.0.0/tools/clang/docs/SafeStack.html
//
// Stacks grow down, so throughout this class "start" refers the highest
// address of the stack, and top/marker the lowest.
//
// TODO(chromium:1056170): Consider adding a component that keeps track
// of relevant GC stack regions where interesting pointers can be found.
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
        map_i32_Segment::dtor(&raw mut (*this).background_stacks_);
        Mutex::dtor(&raw mut (*this).lock_);
    }

    // Sets the start of the stack to the provided stack start.
    #[inline]
    pub unsafe fn SetStackStart(this: *mut Self, stack_start: *const rt::c_void, check_for_tls: bool) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).lock_));
        (*this).current_segment_.start = stack_start;
        (*this).check_for_tls_ = check_for_tls;
    }

    #[inline]
    pub unsafe fn stack_start(this: *const Self) -> *const rt::c_void { (*this).current_segment_.start }

    // Push callee-saved registers to the stack, set the stack marker to the
    // current stack top and invoke the callback.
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61,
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785,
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3,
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00,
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f,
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d,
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce,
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0,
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
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cedb0,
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
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_71b94,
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
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4f1fe,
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
        mut callback: internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_62028,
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
        mut callback: internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_d58a4,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_54506::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_6d262,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_be2ca::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_b09d8::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_92a7f::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_da098::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_1ad34::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_b7016::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_02455::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_5e741::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        mut callback: internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0,
    ) {
        let mut info = __Cr_pair_i32_Lambda_ptr_ef97e::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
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
        let mut info = __Cr_pair_i32_Lambda_ptr_b3656::new_i32_ref_Lambda_ptr_0(thread, &raw mut callback);
        Self::TrampolineCallbackHelper(
            this,
            &raw mut info as *mut rt::c_void,
            Some(Self::base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_54f08),
        );
    }

    #[inline]
    pub unsafe fn IsMarkerSet(this: *const Self) -> bool { !(*this).current_segment_.top.is_null() }

    // This method is only safe to use in a safepoint, as it does not take the
    // mutex for background_stacks_.
    #[inline]
    pub unsafe fn HasBackgroundStacks(this: *const Self) -> bool {
        !map_i32_Segment::empty(&raw const (*this).background_stacks_)
    }

    #[inline]
    pub unsafe fn SetScanSimulatorCallback(this: *mut Self, callback: Option<unsafe fn(*mut StackVisitor)>) {
        (*this).scan_simulator_callback_ = callback;
    }
}

// Stack segments that may contain pointers and should be scanned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_Segment {
    // The start and top of the stack. It must be sp <= top <= start.
    // The top pointer is generally a marker that signals the end of the
    // interesting stack region in which on-heap pointers can be found.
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0;
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cedb0;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_cedb0::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_71b94;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_71b94::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4f1fe;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_4f1fe::call(callback);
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
        let callback = argument as *mut internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_62028;
        internal_LocalHeap_ExecuteMainThreadWhileParked_Lambda_Lambda_97_62028::call(callback);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_7d9de(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_6d262 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_eee6c(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_6d262::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_c9393(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_d58a4 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9b702(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteBackgroundThreadWhileParked_Lambda_Lambda_108_d58a4::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_f9c94(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_e3320(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2fc61::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_afb28(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_ae87c(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_2c785::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_2da94(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_70aa7(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_0a9b0::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9cd34(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_096f9(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_312a3::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4a830(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_35d56(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_7941f::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_d27af(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_d9de1(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d8bce::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_6233a(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00 =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_73be3(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_02e00::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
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
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_da98c(&raw mut parts);
        let callback: *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_356df(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_d330d::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
            }
        }
    }

    #[inline]
    pub unsafe fn base_SetMarkerForBackgroundThreadAndCallbackImpl_Lambda_Stack_ptr_void_ptr_void_ptr_192_54f08(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let mut parts = *(argument as *mut __Cr_pair_i32_Lambda_ptr_b3656);
        let thread: *mut i32 = __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_ec2da(&raw mut parts);
        let callback: *mut *mut LocalHeap_SleepInSafepoint_Lambda =
            __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_c1442(&raw mut parts);
        let background_stacks: *mut map_i32_Segment = &raw mut (*stack).background_stacks_;
        let mut previous_segment = Stack_Segment::new();
        {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            let it = map_i32_Segment::find(background_stacks, thread);
            if op_ne___map_iterator_cf98_ref(it, map_i32_Segment::end(background_stacks)) {
                previous_segment = (*__map_iterator_cf98::op_arrow(&raw const it)).second;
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
            *map_i32_Segment::op_index(background_stacks, thread) = segment;
        }
        LocalHeap_SleepInSafepoint_Lambda::call(*callback);
        {
            let _guard_2 = rt::scoped(MutexGuard::new(&raw mut (*stack).lock_));
            if !previous_segment.top.is_null() {
                *map_i32_Segment::op_index(background_stacks, thread) = previous_segment;
            } else {
                map_i32_Segment::erase(background_stacks, thread);
            }
        }
    }
}
