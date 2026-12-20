// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/stacks.cc, src/wasm/stacks.h

use crate::include::v8_internal::{KB, MB, kHeapObjectTag, kHeapObjectTagMask, kNullAddress};
use crate::include::v8_platform::{PageAllocator, PageAllocator_vtable};
use crate::lib::__algorithm::clamp::clamp_usize;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __atomic_base_i32_0, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__atomic::support::__cxx_atomic_impl_i32;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;
use crate::lib::__memory::unique_ptr::unique_ptr_StackMemory;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_unique_ptr_StackMemory;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_5e21f;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::globals::{GarbageCollector, kSystemPointerSize};
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::execution::frames::{
    StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFrameIterator_FirstStackOnly, StackFrame_vtable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::SimulatorStack;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::objects::slots::{FullObjectSlot, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_e5c4a};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitor_vtable, VisitorSynchronization_SyncTag, root};
use crate::src::sandbox::external_pointer_table::ExternalPointerTable_ManagedResource;
use crate::src::utils::allocation::{GetPlatformPageAllocator, Malloced, SetPermissions_void_ptr};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, TypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_constants::kInvalidCanonicalIndex;
use crate::src::wasm::wasm_objects::{WasmContinuationObject, WasmFuncRef, WasmStackObject};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPointerTrackingVisitor {
    pub base: RootVisitor,
    pub found_young_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPointerTrackingVisitor_vtable {
    pub destroy: unsafe fn(*mut YoungPointerTrackingVisitor),
    pub delete: unsafe fn(*mut YoungPointerTrackingVisitor),
    pub VisitRootPointers: unsafe fn(*mut YoungPointerTrackingVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut YoungPointerTrackingVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut YoungPointerTrackingVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut YoungPointerTrackingVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut YoungPointerTrackingVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const YoungPointerTrackingVisitor) -> GarbageCollector,
}

pub static YoungPointerTrackingVisitor_VTABLE: rt::Const<(rt::VTable<YoungPointerTrackingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungPointerTrackingVisitor_vtable {
            destroy: YoungPointerTrackingVisitor::dtor,
            delete: |p0| unsafe {
                YoungPointerTrackingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                YoungPointerTrackingVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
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

impl YoungPointerTrackingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), found_young_: false };
        this.base.vptr = &raw const YoungPointerTrackingVisitor_VTABLE.0.0.slots as *const rt::Table;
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
        if (*this).found_young_ {
            return;
        }
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            let obj = slot.op_deref();
            // Stack slots only hold strong references or Smis; weak references
            // cannot appear on the execution stack.
            if (obj.base.ptr() as u32 as isize & kHeapObjectTagMask) == kHeapObjectTag as isize
                && HeapLayout::InYoungGeneration(obj)
            {
                (*this).found_young_ = true;
                return;
            }
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut slot.base);
        }
    }

    #[inline]
    pub unsafe fn found_young(this: *const Self) -> bool { (*this).found_young_ }
}

impl StackMemory {
    /// Returns a non-owning view of the central stack. This may be
    /// the simulator's stack when running on the simulator.
    pub unsafe fn GetCentralStackView(isolate: *mut Isolate) -> *mut Self {
        let view = SimulatorStack::GetCentralStackView(isolate);
        let p_1 = Malloced::op_new(size_of::<Self>()) as *mut Self;
        Self::ctor_u8_ptr(p_1, view.begin(), view.size());
        p_1
    }

    pub unsafe fn UpdateCentralStackLimit(this: *mut Self, isolate: *mut Isolate) {
        let view = SimulatorStack::GetCentralStackView(isolate);
        (*this).limit_ = view.begin();
        (*this).size_ = view.size();
    }

    pub unsafe fn dtor(this: *mut Self) {
        if FlagValues::trace_wasm_stack_switching.to_bool() {
            PrintF(c"Delete stack #%d\n".as_ptr(), rt::va!((*this).id_));
        }
        let mut segment = (*this).first_segment_;
        while !segment.is_null() {
            let next_segment = (*segment).next_segment_;
            if !segment.is_null() {
                StackMemory_StackSegment::dtor(segment);
                rt::operator_delete(segment as *mut rt::c_void);
            }
            segment = next_segment;
        }
    }

    pub unsafe fn limit(this: *const Self) -> usize {
        (if !(*this).active_segment_.is_null() { (*(*this).active_segment_).limit_ } else { (*this).limit_ }) as usize
    }

    pub unsafe fn jslimit(this: *const Self) -> *mut rt::c_void {
        (if !(*this).active_segment_.is_null() { (*(*this).active_segment_).limit_ } else { (*this).limit_ }).offset(
            if (*this).owned_ { Self::JSGrowableStackLimitMarginKB().wrapping_mul(KB) } else { 40 * KB } as isize,
        ) as *mut rt::c_void
    }

    /// This constructor allocates a new stack segment.
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ExternalPointerTable_ManagedResource) = ExternalPointerTable_ManagedResource::new();
        (*this).owned_ = true;
        (*this).jmpbuf_ = JumpBuffer::new();
        (*this).central_stack_sp_ = kNullAddress;
        (*this).stack_switch_info_ = StackMemory_StackSwitchInfo::new();
        (*this).first_segment_ = std::ptr::null_mut::<StackMemory_StackSegment>();
        (*this).active_segment_ = std::ptr::null_mut::<StackMemory_StackSegment>();
        (*this).current_cont_ = internal_Tagged_c3d49::<WasmContinuationObject, Tagged_HeapObject>::new();
        (*this).func_ref_ = internal_Tagged_c3d49::<WasmFuncRef, Tagged_HeapObject>::new();
        (*this).stack_obj_ = internal_Tagged_c3d49::<WasmStackObject, Tagged_HeapObject>::new();
        (*this).param_types_ = base_Vector_d161b::<CanonicalValueType>::new();
        (*this).arg_buffer_ = kNullAddress;
        (*this).num_bound_args_ = 0;
        (*this).signature_id_ = CanonicalTypeIndex { base: TypeIndex { index: kInvalidCanonicalIndex } };
        (*this).wasm_code_ = std::ptr::null_mut::<WasmCode>();
        (*this).contains_only_old_pointers_ = false;
        (*this).id_ = __Cr___atomic_base_b8bb1::<i32>::fetch_add(
            StackMemory_ctor_next_id.p() as *mut __Cr___atomic_base_b8bb1<i32>,
            1,
            memory_order_seq_cst,
        );
        let kJsStackSizeKB = (*v8_flags.p()).wasm_stack_switching_stack_size.to_i32() as usize;
        // v8_flags.stack_size is a size of the central stack and maximum
        // size of a secondary stack to grow.
        let size_limit = (*v8_flags.p()).stack_size.to_i32() as usize;
        let allocator = GetPlatformPageAllocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(allocator);
        let initial_size = size_limit
            .min(kJsStackSizeKB.wrapping_add(Self::JSGrowableStackLimitMarginKB() as usize))
            .wrapping_mul(KB as usize);
        let p_1 = rt::operator_new(size_of::<StackMemory_StackSegment>()) as *mut StackMemory_StackSegment;
        StackMemory_StackSegment::ctor(p_1, rt::div(RoundUp_usize(initial_size, page_size as isize), page_size));
        (*this).first_segment_ = p_1;
        (*this).active_segment_ = (*this).first_segment_;
        (*this).size_ = (*(*this).first_segment_).size_;
        (*this).limit_ = (*(*this).first_segment_).limit_;
        if FlagValues::trace_wasm_stack_switching.to_bool() {
            PrintF(
                c"Allocate stack #%d (limit: %p, base: %p, size: %zu)\n".as_ptr(),
                rt::va!((*this).id_, (*this).limit_, (*this).limit_.add((*this).size_), (*this).size_),
            );
        }
    }
}

pub static StackMemory_ctor_next_id: rt::Global<atomic_i32> = rt::Global::new(atomic_i32 {
    base: __Cr___atomic_base_b8bb1::<i32> {
        base: __atomic_base_i32_0 {
            __a_: __cxx_atomic_impl_i32 {
                base: __Cr___cxx_atomic_base_impl_4cd1b::<i32> { __a_value: 1 },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    _of: std::marker::PhantomData,
});

impl StackMemory {
    /// Overload to represent a view of the libc stack.
    pub unsafe fn ctor_u8_ptr(this: *mut Self, limit: *mut u8, size: usize) {
        *(this as *mut ExternalPointerTable_ManagedResource) = ExternalPointerTable_ManagedResource::new();
        (*this).limit_ = limit;
        (*this).size_ = size;
        (*this).owned_ = false;
        (*this).jmpbuf_ = JumpBuffer::new();
        (*this).central_stack_sp_ = kNullAddress;
        (*this).stack_switch_info_ = StackMemory_StackSwitchInfo::new();
        (*this).first_segment_ = std::ptr::null_mut::<StackMemory_StackSegment>();
        (*this).active_segment_ = std::ptr::null_mut::<StackMemory_StackSegment>();
        (*this).current_cont_ = internal_Tagged_c3d49::<WasmContinuationObject, Tagged_HeapObject>::new();
        (*this).func_ref_ = internal_Tagged_c3d49::<WasmFuncRef, Tagged_HeapObject>::new();
        (*this).stack_obj_ = internal_Tagged_c3d49::<WasmStackObject, Tagged_HeapObject>::new();
        (*this).param_types_ = base_Vector_d161b::<CanonicalValueType>::new();
        (*this).arg_buffer_ = kNullAddress;
        (*this).num_bound_args_ = 0;
        (*this).signature_id_ = CanonicalTypeIndex { base: TypeIndex { index: kInvalidCanonicalIndex } };
        (*this).wasm_code_ = std::ptr::null_mut::<WasmCode>();
        (*this).contains_only_old_pointers_ = false;
        (*this).id_ = 0;
    }
}

impl StackMemory_StackSegment {
    pub unsafe fn ctor(this: *mut Self, pages: usize) {
        (*this).next_segment_ = std::ptr::null_mut::<Self>();
        (*this).prev_segment_ = std::ptr::null_mut::<Self>();
        (*this).parent_frame_fp = 0;
        let allocator = GetPlatformPageAllocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(allocator);
        (*this).size_ = pages.wrapping_mul(page_size);
        // Reserve one guard page before and after the stack memory.
        (*this).limit_ = ((**(allocator as *const *const PageAllocator_vtable)).AllocatePages)(
            allocator,
            std::ptr::null_mut::<rt::c_void>(),
            (*this).size_.wrapping_add(2usize.wrapping_mul(page_size)),
            ((**(allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(allocator),
            PageAllocator::kNoAccess,
        ) as *mut u8;
        if (*this).limit_.is_null()
            || !SetPermissions_void_ptr(
                allocator,
                (*this).limit_.add(page_size) as *mut rt::c_void,
                (*this).size_,
                PageAllocator::kReadWrite,
            )
        {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"StackMemory::StackSegment::StackSegment".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
        (*this).limit_ = (*this).limit_.add(page_size);
    }

    pub unsafe fn dtor(this: *mut Self) {
        let allocator = GetPlatformPageAllocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(allocator);
        if !((**(allocator as *const *const PageAllocator_vtable)).DecommitPages)(
            allocator,
            (*this).limit_.offset((page_size as isize).wrapping_neg()) as *mut rt::c_void,
            (*this).size_.wrapping_add(2usize.wrapping_mul(page_size)),
        ) {
            V8::FatalProcessOutOfMemory(
                std::ptr::null_mut::<Isolate>(),
                c"Decommit stack memory".as_ptr(),
                V8_kNoOOMDetails.p(),
            );
        }
    }
}

impl StackMemory {
    pub unsafe fn IterateWasmFXRoots(this: *mut Self, v: *mut RootVisitor) {
        if !(*v8_flags.p()).wasm_wasmfx.to_bool() {
            return;
        }
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_usize(&raw mut (*this).current_cont_ as usize)),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_usize(&raw mut (*this).func_ref_ as usize)),
        );
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kStackRoots,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::new_usize(&raw mut (*this).stack_obj_ as usize)),
        );
        IterateWasmFXArgBuffer_CanonicalValueType(
            (*this).param_types_,
            base_FunctionRef_fn_5e21f::base_new_Lambda_Lambda_ref_102_a2c3e(&StackMemory_IterateWasmFXRoots_Lambda {
                this_: this,
                v,
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackMemory_IterateWasmFXRoots_Lambda {
    pub this_: *mut StackMemory,
    pub v: *mut RootVisitor,
}

impl StackMemory_IterateWasmFXRoots_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        if (index as i32) < (*(*this).this_).num_bound_args_
            && (*(*(*this).this_).param_types_.op_index(index)).base.is_ref()
        {
            ((**((*this).v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                (*this).v,
                root::kStackRoots,
                c"wasm cont ref bound argument".as_ptr(),
                rt::same_bytes(FullObjectSlot::new_usize((*(*this).this_).arg_buffer_.wrapping_add(offset as usize))),
            );
        }
    }
}

impl StackMemory {
    pub unsafe fn Iterate(this: *mut Self, v: *mut RootVisitor, isolate: *mut Isolate, thread: *mut ThreadLocalTop) {
        if Self::IsActive(this) {
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr_FirstStackOnly(
                it,
                isolate,
                thread,
                StackFrameIterator_FirstStackOnly { _empty: 0 },
            );
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let this_1 = StackFrameIterator::frame(it) as *const StackFrame;
                ((**(this_1 as *const *const StackFrame_vtable)).Iterate)(this_1, v);
                StackFrameIterator::Advance(it);
            }
            Self::IterateWasmFXRoots(this, v);
        } else if Heap::IsYoungGenerationCollector(((**(v as *const *const RootVisitor_vtable)).collector)(v)) {
            if (*this).contains_only_old_pointers_ {
                return;
            }
            let mut tracking_visitor = YoungPointerTrackingVisitor::new();
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor_StackMemory_ptr(it, isolate, this);
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let this_2 = StackFrameIterator::frame(it) as *const StackFrame;
                ((**(this_2 as *const *const StackFrame_vtable)).Iterate)(this_2, v);
                let this_3 = StackFrameIterator::frame(it) as *const StackFrame;
                ((**(this_3 as *const *const StackFrame_vtable)).Iterate)(
                    this_3,
                    &raw mut tracking_visitor as *mut RootVisitor,
                );
                StackFrameIterator::Advance(it);
            }
            Self::IterateWasmFXRoots(this, v);
            Self::IterateWasmFXRoots(this, &raw mut tracking_visitor as *mut RootVisitor);
            (*this).contains_only_old_pointers_ =
                !YoungPointerTrackingVisitor::found_young(&raw const tracking_visitor);
        } else {
            rt::local!(it, StackFrameIterator);
            StackFrameIterator::ctor_StackMemory_ptr(it, isolate, this);
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let this_4 = StackFrameIterator::frame(it) as *const StackFrame;
                ((**(this_4 as *const *const StackFrame_vtable)).Iterate)(this_4, v);
                StackFrameIterator::Advance(it);
            }
            Self::IterateWasmFXRoots(this, v);
            // Non-GC passes (e.g. Heap::Verify under --verify-heap) also use
            // non-young-generation visitors. Only set contains_only_old_pointers_ to
            // true during an actual Major GC (Mark-Compact), after which the young
            // generation is guaranteed to be empty.
            if Heap::gc_state(Isolate::heap(isolate)) == Heap::MARK_COMPACT {
                (*this).contains_only_old_pointers_ = true;
            }
        }
    }

    pub unsafe fn Grow(this: *mut Self, parent_frame_fp: usize, mut min_size: usize) -> bool {
        while !(*(*this).active_segment_).next_segment_.is_null()
            && (*(*(*this).active_segment_).next_segment_).size_ < min_size
        {
            // If the next segment is too small to fit the evicted frame, remove it.
            let to_delete = (*(*this).active_segment_).next_segment_;
            (*(*this).active_segment_).next_segment_ = (*(*(*this).active_segment_).next_segment_).next_segment_;
            if !(*(*this).active_segment_).next_segment_.is_null() {
                (*(*(*this).active_segment_).next_segment_).prev_segment_ = (*this).active_segment_;
            }
            if !to_delete.is_null() {
                StackMemory_StackSegment::dtor(to_delete);
                rt::operator_delete(to_delete as *mut rt::c_void);
            }
        }
        if !(*(*this).active_segment_).next_segment_.is_null() {
            (*this).active_segment_ = (*(*this).active_segment_).next_segment_;
        } else {
            let allocator = GetPlatformPageAllocator();
            let page_size: usize = ((**(allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(allocator);
            let size_limit =
                RoundUp_i32((*v8_flags.p()).stack_size.to_i32().wrapping_mul(KB), page_size as isize) as usize;
            let room_to_grow = RoundDown_usize(size_limit.wrapping_sub((*this).size_), page_size as isize);
            min_size = RoundUp_usize(min_size, page_size as isize);
            if room_to_grow < min_size {
                if FlagValues::trace_wasm_stack_switching.to_bool() {
                    PrintF(c"Stack #%d reached the grow limit %zu bytes\n".as_ptr(), rt::va!((*this).id_, size_limit));
                }
                return false;
            }
            let new_size = *clamp_usize(
                &2usize.wrapping_mul((*(*this).active_segment_).size_),
                &raw const min_size,
                &raw const room_to_grow,
            );
            let new_segment = rt::operator_new(size_of::<StackMemory_StackSegment>()) as *mut StackMemory_StackSegment;
            StackMemory_StackSegment::ctor(new_segment, rt::div(new_size, page_size));
            (*new_segment).prev_segment_ = (*this).active_segment_;
            (*(*this).active_segment_).next_segment_ = new_segment;
            (*this).active_segment_ = new_segment;
        }
        (*(*this).active_segment_).parent_frame_fp = parent_frame_fp;
        (*this).size_ = (*this).size_.wrapping_add((*(*this).active_segment_).size_);
        if FlagValues::trace_wasm_stack_switching.to_bool() {
            PrintF(
                c"Grow stack #%d by %zu bytes (limit: %p, base: %p)\n".as_ptr(),
                rt::va!(
                    (*this).id_,
                    (*(*this).active_segment_).size_,
                    (*(*this).active_segment_).limit_,
                    (*(*this).active_segment_).limit_.add((*(*this).active_segment_).size_)
                ),
            );
        }
        true
    }

    pub unsafe fn Shrink(this: *mut Self) -> usize {
        let parent_frame_fp = (*(*this).active_segment_).parent_frame_fp;
        (*this).size_ = (*this).size_.wrapping_sub((*(*this).active_segment_).size_);
        (*(*this).active_segment_).parent_frame_fp = 0;
        (*this).active_segment_ = (*(*this).active_segment_).prev_segment_;
        if FlagValues::trace_wasm_stack_switching.to_bool() {
            PrintF(
                c"Shrink stack #%d (limit: %p, base: %p)\n".as_ptr(),
                rt::va!(
                    (*this).id_,
                    (*(*this).active_segment_).limit_,
                    (*(*this).active_segment_).limit_.add((*(*this).active_segment_).size_)
                ),
            );
        }
        parent_frame_fp
    }

    pub unsafe fn ShrinkTo(this: *mut Self, stack_address: usize) {
        while !(*this).active_segment_.is_null() {
            if stack_address <= StackMemory_StackSegment::base((*this).active_segment_)
                && stack_address >= (*(*this).active_segment_).limit_ as usize
            {
                return;
            }
            Self::Shrink(this);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Reset(this: *mut Self) {
        (*this).active_segment_ = (*this).first_segment_;
        (*this).size_ = (*(*this).active_segment_).size_;
        Self::clear_stack_switch_info(this);
        (*this).current_cont_ = internal_Tagged_c3d49::<WasmContinuationObject, Tagged_HeapObject>::new();
        (*this).stack_obj_ = internal_Tagged_c3d49::<WasmStackObject, Tagged_HeapObject>::new();
        (*this).func_ref_ = internal_Tagged_c3d49::<WasmFuncRef, Tagged_HeapObject>::new();
        (*this).arg_buffer_ = kNullAddress;
        (*this).num_bound_args_ = 0;
        (*this).param_types_ = base_Vector_d161b::<CanonicalValueType>::new();
        (*this).signature_id_ = CanonicalTypeIndex { base: TypeIndex { index: kInvalidCanonicalIndex } };
        (*this).wasm_code_ = std::ptr::null_mut::<WasmCode>();
        (*this).contains_only_old_pointers_ = false;
    }

    pub unsafe fn IsValidContinuation(
        this: *mut Self,
        cont: internal_Tagged_c3d49<WasmContinuationObject, Tagged_HeapObject>,
    ) -> bool {
        (*this).current_cont_.base.base.op_eq::<1>(cont.base.base)
    }
}

impl StackPool {
    /// Gets a stack from the free list if one exists, else allocates it.
    pub unsafe fn GetOrAllocate(this: *mut Self) -> unique_ptr_StackMemory {
        while (*v8_flags.p()).wasm_stack_pool_capacity_mb.to_i32() >= 0
            && (*this).size_ > ((*v8_flags.p()).wasm_stack_pool_capacity_mb.to_i32() as usize).wrapping_mul(MB as usize)
        {
            (*this).size_ = (*this).size_.wrapping_sub(StackMemory::allocated_size(
                (*vector_unique_ptr_StackMemory::back(&raw mut (*this).freelist_)).op_arrow(),
            ));
            vector_unique_ptr_StackMemory::__Cr_pop_back_40ba4(&raw mut (*this).freelist_);
        }
        let mut stack = unique_ptr_StackMemory::new_157();
        let _stack = rt::guard(&raw mut stack);
        if vector_unique_ptr_StackMemory::empty(&raw const (*this).freelist_) {
            unique_ptr_StackMemory::op_assign_unique_ptr_StackMemory_ref(
                &raw mut stack,
                &mut rt::scoped(StackMemory::New()).0,
            );
        } else {
            unique_ptr_StackMemory::op_assign_unique_ptr_StackMemory_ref(
                &raw mut stack,
                vector_unique_ptr_StackMemory::back(&raw mut (*this).freelist_),
            );
            vector_unique_ptr_StackMemory::__Cr_pop_back_40ba4(&raw mut (*this).freelist_);
            (*this).size_ = (*this).size_.wrapping_sub(StackMemory::allocated_size(stack.op_arrow()));
        }
        core::mem::forget(_stack);
        stack
    }

    /// Adds a finished stack to the free list.
    pub unsafe fn Add(this: *mut Self, mut stack: unique_ptr_StackMemory) {
        let _stack = rt::guard(&raw mut stack);
        // Add the stack to the pool regardless of kMaxSize, because the stack might
        // still be in use by the unwinder.
        // Shrink the freelist lazily when we get the next stack instead.
        (*this).size_ = (*this).size_.wrapping_add(StackMemory::allocated_size(stack.op_arrow()));
        StackMemory::Reset(stack.op_arrow());
        vector_unique_ptr_StackMemory::__Cr_push_back_T_73067(&raw mut (*this).freelist_, &raw mut stack);
    }

    /// Decommit the stack memories and empty the freelist.
    pub unsafe fn ReleaseFinishedStacks(this: *mut Self) {
        (*this).size_ = 0;
        vector_unique_ptr_StackMemory::__Cr_clear_a2482(&raw mut (*this).freelist_);
    }

    pub unsafe fn Size(this: *const Self) -> usize {
        vector_unique_ptr_StackMemory::size(&raw const (*this).freelist_)
            .wrapping_mul(size_of::<unique_ptr_StackMemory>())
            .wrapping_add((*this).size_)
    }
}

impl StackMemory {
    pub unsafe fn GetParentSegmentOldFP(this: *const Self, child_fp: usize) -> usize {
        let mut segment = (*this).active_segment_;
        while !segment.is_null() {
            if (*segment).limit_ as usize <= child_fp && child_fp <= StackMemory_StackSegment::base(segment) {
                return (*segment).parent_frame_fp;
            }
            segment = (*segment).prev_segment_;
        }
        0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpBuffer {
    pub sp: usize,
    pub fp: usize,
    pub pc: usize,
    pub stack_limit: *mut rt::c_void,
    pub parent: *mut StackMemory,
    pub is_on_central_stack: bool,
    pub state: JumpBuffer_StackState,
}

impl JumpBuffer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sp: 0,
            fp: 0,
            pc: 0,
            stack_limit: std::ptr::null_mut::<rt::c_void>(),
            parent: std::ptr::null_mut::<StackMemory>(),
            is_on_central_stack: false,
            state: 0,
        }
    }
}

/// We track the state below to prevent stack corruptions under the sandbox
/// security model.
/// Assuming that the external pointer to the jump buffer has been corrupted
/// and replaced with a different jump buffer, we check its state before
/// resuming it to verify that it is not Active or Retired.
/// The distinction between Suspended and Inactive may not be strictly
/// necessary since we currently always pass a single JS value in the return
/// register across stacks (either the Promise, the result of the Promise, or
/// the result of the export). However adding a state does not cost anything
/// and is more robust against potential changes in the calling conventions.
pub type JumpBuffer_StackState = i32;
impl JumpBuffer {
    /// The (unique) active stack. The jump buffer is invalid in that
    /// state.
    pub const Active: JumpBuffer_StackState = 0;
    /// A stack suspended by WasmSuspend.
    pub const Suspended: JumpBuffer_StackState = 1;
    /// A parent/ancestor of the active stack. In other words, a
    /// stack that either called or resumed a suspendable stack.
    pub const Inactive: JumpBuffer_StackState = 2;
    /// A finished stack. The jump buffer is invalid in that state.
    pub const Retired: JumpBuffer_StackState = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackMemory {
    pub base: ExternalPointerTable_ManagedResource,
    pub limit_: *mut u8,
    pub size_: usize,
    pub owned_: bool,
    pub jmpbuf_: JumpBuffer,
    /// Stable ID.
    pub id_: i32,
    /// Index of this stack in the global Isolate::wasm_stacks() vector. This
    /// allows us to add and remove from the vector in constant time (see
    /// return_switch()).
    pub index_: usize,
    /// Top of the central stack when this stack becomes inactive.
    pub central_stack_sp_: usize,
    pub stack_switch_info_: StackMemory_StackSwitchInfo,
    pub first_segment_: *mut StackMemory_StackSegment,
    pub active_segment_: *mut StackMemory_StackSegment,
    /// WasmFX specific fields below.
    /// Last continuation object created from this stack. The code traps if we
    /// attempt to resume it with any other continuation object.
    pub current_cont_: internal_Tagged_c3d49<WasmContinuationObject, Tagged_HeapObject>,
    pub func_ref_: internal_Tagged_c3d49<WasmFuncRef, Tagged_HeapObject>,
    pub stack_obj_: internal_Tagged_c3d49<WasmStackObject, Tagged_HeapObject>,
    /// Param type vector, to know which bound arguments are references and need to
    /// be visited by the GC. The memory is owned by the type canonicalizer.
    pub param_types_: base_Vector_d161b<CanonicalValueType>,
    pub arg_buffer_: usize,
    pub num_bound_args_: i32,
    /// Signature of {current_cont_}. This field is set when the stack is suspended
    /// or switched out of, and compared to the continuation type immediate when
    /// the continuation is consumed, in order to enforce type safety if
    /// continuation objects are corrupted inside the sandbox. Continuations are
    /// not castable so the canonical signature index must match exactly.
    pub signature_id_: CanonicalTypeIndex,
    /// Pointer to the WasmCode that executed the resume instruction that switched
    /// out of this stack. Used to quickly find the effect handler table during
    /// suspend.
    /// The GC keeps this code alive via the stack's top Wasm frame, so we don't
    /// need to track it explicitly here.
    /// The pointer is cleared when we return/suspend back to this stack to avoid
    /// keeping a dangling pointer if the frame is popped.
    pub wasm_code_: *mut WasmCode,
    /// Generational state for optimizing minor GC root iteration on suspended
    /// stacks.
    pub contains_only_old_pointers_: bool,
}

impl StackMemory {
    #[inline]
    pub unsafe fn New() -> unique_ptr_StackMemory {
        let p_1 = Malloced::op_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1);
        unique_ptr_StackMemory::new_165(p_1)
    }

    #[inline]
    pub unsafe fn base(this: *const Self) -> usize {
        let memory_limit: usize = if !(*this).active_segment_.is_null() {
            StackMemory_StackSegment::base((*this).active_segment_)
        } else {
            (*this).limit_.add((*this).size_) as usize
        };
        let kStackBaseSafetyOffset: i32 = 0;
        memory_limit.wrapping_sub(kStackBaseSafetyOffset as usize)
    }

    #[inline]
    pub unsafe fn set_current_continuation(
        this: *mut Self,
        cont: internal_Tagged_c3d49<WasmContinuationObject, Tagged_HeapObject>,
    ) {
        (*this).current_cont_ = cont;
        (*this).contains_only_old_pointers_ = false;
    }

    #[inline]
    pub unsafe fn set_stack_obj(this: *mut Self, stack: internal_Tagged_c3d49<WasmStackObject, Tagged_HeapObject>) {
        (*this).stack_obj_ = stack;
    }

    #[inline]
    pub unsafe fn stack_obj(this: *mut Self) -> internal_Tagged_c3d49<WasmStackObject, Tagged_HeapObject> {
        (*this).stack_obj_
    }

    #[inline]
    pub unsafe fn jmpbuf(this: *mut Self) -> *mut JumpBuffer { &raw mut (*this).jmpbuf_ }

    #[inline]
    pub unsafe fn Contains(this: *const Self, addr: usize) -> bool {
        if !(*this).owned_ {
            return (*this).limit_ as usize <= addr && addr <= Self::base(this);
        }
        let mut segment = (*this).first_segment_;
        while !segment.is_null() {
            if (*segment).limit_ as usize <= addr && addr <= StackMemory_StackSegment::base(segment) {
                return true;
            }
            if segment == (*this).active_segment_ {
                break;
            }
            segment = (*segment).next_segment_;
        }
        false
    }

    #[inline]
    pub unsafe fn id(this: *mut Self) -> i32 { (*this).id_ }

    #[inline]
    pub unsafe fn IsActive(this: *mut Self) -> bool { (*this).jmpbuf_.state == JumpBuffer::Active }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, index: usize) { (*this).index_ = index; }

    #[inline]
    pub unsafe fn index(this: *mut Self) -> usize { (*this).index_ }

    #[inline]
    pub unsafe fn allocated_size(this: *mut Self) -> usize {
        let mut size: usize = 0;
        let mut segment = (*this).first_segment_;
        while !segment.is_null() {
            size = size.wrapping_add((*segment).size_);
            segment = (*segment).next_segment_;
        }
        size
    }

    /// We record the fp of the segment's parent frame (relocated to just below the
    /// return slots) to facilitate shrinking the current segment on return.
    #[inline]
    pub unsafe fn parent_frame_fp(this: *const Self) -> usize { (*(*this).active_segment_).parent_frame_fp }

    #[inline]
    pub unsafe fn set_contains_only_old_pointers(this: *mut Self, value: bool) {
        (*this).contains_only_old_pointers_ = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackMemory_StackSegment {
    pub limit_: *mut u8,
    pub size_: usize,
    /// References to segments of segmented stack
    pub next_segment_: *mut StackMemory_StackSegment,
    pub prev_segment_: *mut StackMemory_StackSegment,
    pub parent_frame_fp: usize,
}

impl StackMemory_StackSegment {
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).limit_.add((*this).size_) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackMemory_StackSwitchInfo {
    /// Source FP and target SP of the frame that switched to the central stack.
    /// The source FP is in the secondary stack, the target SP is in the central
    /// stack.
    /// The stack cannot be suspended while it is on the central stack, so there
    /// can be at most one switch for a given stack.
    pub source_fp: usize,
    pub target_sp: usize,
}

impl StackMemory_StackSwitchInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { source_fp: kNullAddress, target_sp: kNullAddress } }

    #[inline]
    pub unsafe fn has_value(self) -> bool { self.source_fp != kNullAddress }
}

impl StackMemory {
    #[inline]
    pub unsafe fn stack_switch_info(this: *const Self) -> *const StackMemory_StackSwitchInfo {
        &raw const (*this).stack_switch_info_
    }

    #[inline]
    pub unsafe fn set_stack_switch_info(this: *mut Self, fp: usize, sp: usize) {
        (*this).stack_switch_info_ = StackMemory_StackSwitchInfo { source_fp: fp, target_sp: sp };
    }

    #[inline]
    pub unsafe fn clear_stack_switch_info(this: *mut Self) { (*this).stack_switch_info_.source_fp = kNullAddress; }

    #[inline]
    pub unsafe fn set_func_ref(this: *mut Self, func_ref: internal_Tagged_c3d49<WasmFuncRef, Tagged_HeapObject>) {
        (*this).func_ref_ = func_ref;
    }

    #[inline]
    pub unsafe fn func_ref_offset() -> i32 { offset_of!(Self, func_ref_) as i32 }

    #[inline]
    pub unsafe fn JSGrowableStackLimitMarginKB() -> i32 {
        if !(*v8_flags.p()).wasm_growable_stacks.to_bool() {
            return 40;
        }
        // The limiting factor for this margin is the stack space used by outgoing
        // stack parameters in wasm. They can take up to 16KB (1000 simd
        // parameters, minus register parameters) and are not taken into account
        // by stack checks.
        // TODO(42204615): look into changing the stack check to take outgoing
        // stack parameters into account.
        20
    }

    #[inline]
    pub unsafe fn stack_switch_source_fp_offset() -> u32 {
        (offset_of!(Self, stack_switch_info_) + offset_of!(StackMemory_StackSwitchInfo, source_fp)) as u32
    }

    #[inline]
    pub unsafe fn stack_switch_target_sp_offset() -> u32 {
        (offset_of!(Self, stack_switch_info_) + offset_of!(StackMemory_StackSwitchInfo, target_sp)) as u32
    }

    #[inline]
    pub unsafe fn current_continuation_offset() -> u32 { offset_of!(Self, current_cont_) as u32 }

    #[inline]
    pub unsafe fn signature_id_offset() -> u32 { offset_of!(Self, signature_id_) as u32 }

    #[inline]
    pub unsafe fn set_signature_id(this: *mut Self, id: CanonicalTypeIndex) { (*this).signature_id_ = id; }

    #[inline]
    pub unsafe fn wasm_code_offset() -> u32 { offset_of!(Self, wasm_code_) as u32 }

    #[inline]
    pub unsafe fn wasm_code(this: *const Self) -> *mut WasmCode { (*this).wasm_code_ }

    #[inline]
    pub unsafe fn set_wasm_code(this: *mut Self, code: *mut WasmCode) { (*this).wasm_code_ = code; }

    #[inline]
    pub unsafe fn arg_buffer_offset() -> u32 { offset_of!(Self, arg_buffer_) as u32 }

    #[inline]
    pub unsafe fn set_arg_buffer(this: *mut Self, addr: usize) { (*this).arg_buffer_ = addr; }

    #[inline]
    pub unsafe fn set_param_types(this: *mut Self, types: base_Vector_d161b<CanonicalValueType>) {
        (*this).param_types_ = types;
    }

    #[inline]
    pub unsafe fn bind_arguments(this: *mut Self, count: i32) {
        (*this).num_bound_args_ = (*this).num_bound_args_.wrapping_add(count);
    }

    #[inline]
    pub unsafe fn clear_bound_args(this: *mut Self) {
        (*this).param_types_ = base_Vector_d161b::<CanonicalValueType>::new();
        (*this).arg_buffer_ = kNullAddress;
        (*this).num_bound_args_ = 0;
    }

    #[inline]
    pub unsafe fn central_stack_sp(this: *const Self) -> usize { (*this).central_stack_sp_ }

    #[inline]
    pub unsafe fn set_central_stack_sp(this: *mut Self, sp: usize) { (*this).central_stack_sp_ = sp; }

    #[inline]
    pub unsafe fn has_frames(this: *const Self) -> bool {
        !(((*this).jmpbuf_.state == JumpBuffer::Suspended && (*this).jmpbuf_.fp == kNullAddress)
            || (*this).jmpbuf_.state == JumpBuffer::Retired)
    }
}

pub const kStackSpOffset: i32 = 40;

pub const kStackFpOffset: i32 = 48;

pub const kStackPcOffset: i32 = 56;

pub const kStackParentOffset: i32 = 72;

/// A pool of "finished" stacks, i.e. stacks whose last frame have returned and
/// whose memory can be reused for new suspendable computations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackPool {
    pub freelist_: vector_unique_ptr_StackMemory,
    pub size_: usize,
}

impl StackPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { freelist_: vector_unique_ptr_StackMemory::new(), size_: 0 } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_StackMemory::__Cr_dtor_f2926(&raw mut (*this).freelist_); }
}

pub unsafe fn IterateWasmFXArgBuffer_CanonicalValueType(
    types: base_Vector_d161b<CanonicalValueType>,
    callback: base_FunctionRef_fn_5e21f,
) -> i32 {
    let mut offset: i32 = 0;
    // There can be an unknown number of bound arguments for a given cont target.
    // So we place the arguments from right to left in the buffer so that their
    // offsets only depend on the remaining unbound arguments.
    let mut i = (types.size() as i32).wrapping_sub(1);
    while i >= 0 {
        let param_size = (*types.op_index(i as usize)).base.value_kind_full_size();
        offset = RoundUp_i32(offset, param_size as isize);
        callback.call_usize(i as usize, offset);
        offset = offset.wrapping_add(param_size);
        i = i.wrapping_sub(1);
    }
    offset
}

pub unsafe fn IterateWasmFXArgBuffer_ValueType(
    types: base_Vector_d161b<ValueType>,
    callback: base_FunctionRef_fn_5e21f,
) -> i32 {
    let mut offset: i32 = 0;
    // There can be an unknown number of bound arguments for a given cont target.
    // So we place the arguments from right to left in the buffer so that their
    // offsets only depend on the remaining unbound arguments.
    let mut i = (types.size() as i32).wrapping_sub(1);
    while i >= 0 {
        let param_size = (*types.op_index(i as usize)).base.value_kind_full_size();
        offset = RoundUp_i32(offset, param_size as isize);
        callback.call_usize(i as usize, offset);
        offset = offset.wrapping_add(param_size);
        i = i.wrapping_sub(1);
    }
    offset
}

pub unsafe fn GetBufferSizeAndAlignmentFor_CanonicalValueType(
    mut types: base_Vector_d161b<CanonicalValueType>,
) -> pair<i32, i32> {
    let mut alignment = kSystemPointerSize;
    let size = IterateWasmFXArgBuffer_CanonicalValueType(
        types,
        base_FunctionRef_fn_5e21f::base_new_Lambda_Lambda_ref_102_7c594(&GetBufferSizeAndAlignmentFor_Lambda::<
            CanonicalValueType,
        > {
            alignment: &raw mut alignment,
            types: &raw mut types,
        }),
    );
    pair::<i32, i32>::__Cr_new_T_T_155_a811d(size, alignment)
}

pub unsafe fn GetBufferSizeAndAlignmentFor_ValueType(mut types: base_Vector_d161b<ValueType>) -> pair<i32, i32> {
    let mut alignment = kSystemPointerSize;
    let size = IterateWasmFXArgBuffer_ValueType(
        types,
        base_FunctionRef_fn_5e21f::base_new_Lambda_Lambda_ref_102_cc54a(&GetBufferSizeAndAlignmentFor_Lambda::<
            ValueType,
        > {
            alignment: &raw mut alignment,
            types: &raw mut types,
        }),
    );
    pair::<i32, i32>::__Cr_new_T_T_155_a811d(size, alignment)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetBufferSizeAndAlignmentFor_Lambda<T> {
    pub alignment: *mut i32,
    pub types: *mut base_Vector_d161b<T>,
}

impl GetBufferSizeAndAlignmentFor_Lambda<CanonicalValueType> {
    #[inline]
    pub unsafe fn wasm_call_usize_i32_const_ba1a3(this: *const Self, index: usize, offset: i32) {
        *(*this).alignment = (*(*this).alignment).max((*(*(*this).types).op_index(index)).base.value_kind_full_size());
    }
}

impl GetBufferSizeAndAlignmentFor_Lambda<ValueType> {
    #[inline]
    pub unsafe fn wasm_call_usize_i32_const_9713c(this: *const Self, index: usize, offset: i32) {
        *(*this).alignment = (*(*this).alignment).max((*(*(*this).types).op_index(index)).base.value_kind_full_size());
    }
}
