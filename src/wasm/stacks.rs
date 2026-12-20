// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/stacks.cc, src/wasm/stacks.h

use crate::include::v8_internal::{HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, KB, MB, NULL_ADDRESS};
use crate::include::v8_platform::{PageAllocatorPermission, PageAllocatorVtable};
use crate::lib::absl::functional::function_ref::{FunctionRef_19, New};
use crate::lib::algorithm::clamp;
use crate::lib::atomic::{
    AtomicBaseI32, AtomicBaseTrue, AtomicI32, CxxAtomicImplI32, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl,
};
use crate::lib::memory::UniquePtrStackMemory;
use crate::lib::utility::pair;
use crate::lib::vector::VectorStackMemory;
use crate::src::api::api::Destroy;
use crate::src::base::functional::function_ref::FunctionRef_10;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::{GarbageCollector, SYSTEM_POINTER_SIZE};
use crate::src::compiler::turboshaft::wasm_wrappers::Call;
use crate::src::copies::base::macros::round_up_x_i32;
use crate::src::execution::frames::{
    FirstStackOnly, StackFrame, StackFrameIterator, StackFrameIteratorBase, StackFrameVtable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::SimulatorStack;
use crate::src::execution::thread_local_top::ThreadLocalTop;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::heap::{Heap, HeapState};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::objects::slots::{FullObjectSlot, SlotBaseFullObjectSlot};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitorVtable, SyncTag};
use crate::src::sandbox::external_pointer_table::ManagedResource;
use crate::src::utils::allocation::{Malloced, get_platform_page_allocator, set_permissions_void};
use crate::src::utils::utils::print_f;
use crate::src::wasm::value_type::{CanonicalTypeIndex, CanonicalValueType, TypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_constants::INVALID_CANONICAL_INDEX;
use crate::src::wasm::wasm_limits::V8_MAX_WASM_FUNCTION_PARAMS;
use crate::src::wasm::wasm_objects::{WasmContinuationObject, WasmFuncRef, WasmStackObject};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpBuffer {
    pub sp: usize,
    pub fp: usize,
    pub pc: usize,
    pub stack_limit: *mut rt::c_void,
    pub parent: *mut StackMemory,
    pub is_on_central_stack: bool,
    pub state: StackState,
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
            state: StackState::Active,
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
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StackState {
    /// The (unique) active stack. The jump buffer is invalid in that
    /// state.
    Active,
    /// A stack suspended by WasmSuspend.
    Suspended,
    /// A parent/ancestor of the active stack. In other words, a
    /// stack that either called or resumed a suspendable stack.
    Inactive,
    /// A finished stack. The jump buffer is invalid in that state.
    Retired,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackMemory {
    pub base: ManagedResource,
    pub limit: *mut u8,
    pub size: usize,
    pub owned: bool,
    pub jmpbuf: JumpBuffer,
    /// Stable ID.
    pub id: i32,
    /// Index of this stack in the global Isolate::wasm_stacks() vector. This
    /// allows us to add and remove from the vector in constant time (see
    /// return_switch()).
    pub index: usize,
    /// Top of the central stack when this stack becomes inactive.
    pub central_stack_sp: usize,
    pub stack_switch_info: StackSwitchInfo,
    pub first_segment: *mut StackMemoryStackSegment,
    pub active_segment: *mut StackMemoryStackSegment,
    /// WasmFX specific fields below.
    /// Last continuation object created from this stack. The code traps if we
    /// attempt to resume it with any other continuation object.
    pub current_cont: Tagged<WasmContinuationObject>,
    pub func_ref: Tagged<WasmFuncRef>,
    pub stack_obj: Tagged<WasmStackObject>,
    /// Param type vector, to know which bound arguments are references and need to
    /// be visited by the GC. The memory is owned by the type canonicalizer.
    pub param_types: ConstVector<CanonicalValueType>,
    pub arg_buffer: usize,
    pub num_bound_args: i32,
    /// Signature of {current_cont}. This field is set when the stack is suspended
    /// or switched out of, and compared to the continuation type immediate when
    /// the continuation is consumed, in order to enforce type safety if
    /// continuation objects are corrupted inside the sandbox. Continuations are
    /// not castable so the canonical signature index must match exactly.
    pub signature_id: CanonicalTypeIndex,
    /// Pointer to the WasmCode that executed the resume instruction that switched
    /// out of this stack. Used to quickly find the effect handler table during
    /// suspend.
    /// The GC keeps this code alive via the stack's top Wasm frame, so we don't
    /// need to track it explicitly here.
    /// The pointer is cleared when we return/suspend back to this stack to avoid
    /// keeping a dangling pointer if the frame is popped.
    pub wasm_code: *mut WasmCode,
    /// Generational state for optimizing minor GC root iteration on suspended
    /// stacks.
    pub contains_only_old_pointers: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackMemoryStackSegment {
    pub limit: *mut u8,
    pub size: usize,
    /// References to segments of segmented stack
    pub next_segment: *mut StackMemoryStackSegment,
    pub prev_segment: *mut StackMemoryStackSegment,
    pub parent_frame_fp: usize,
}

impl StackMemoryStackSegment {
    #[inline]
    pub unsafe fn base(this: *const Self) -> usize { (*this).limit.add((*this).size) as usize }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackSwitchInfo {
    /// Source FP and target SP of the frame that switched to the central stack.
    /// The source FP is in the secondary stack, the target SP is in the central
    /// stack.
    /// The stack cannot be suspended while it is on the central stack, so there
    /// can be at most one switch for a given stack.
    pub source_fp: usize,
    pub target_sp: usize,
}

impl StackSwitchInfo {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.source_fp != NULL_ADDRESS }
}

impl StackMemory {
    #[inline]
    pub unsafe fn make() -> UniquePtrStackMemory {
        let p = Malloced::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        UniquePtrStackMemory::with_p(p)
    }

    #[inline]
    pub unsafe fn base(this: *const Self) -> usize {
        let memory_limit: usize = if !(*this).active_segment.is_null() {
            StackMemoryStackSegment::base((*this).active_segment)
        } else {
            (*this).limit.add((*this).size) as usize
        };
        let stack_base_safety_offset: i32 = 0;
        memory_limit - stack_base_safety_offset as usize
    }

    #[inline]
    pub unsafe fn set_current_continuation(this: *mut Self, cont: Tagged<WasmContinuationObject>) {
        (*this).current_cont = cont;
        (*this).contains_only_old_pointers = false;
    }

    #[inline]
    pub unsafe fn set_stack_obj(this: *mut Self, stack: Tagged<WasmStackObject>) { (*this).stack_obj = stack; }

    #[inline]
    pub unsafe fn stack_obj(this: *mut Self) -> Tagged<WasmStackObject> { (*this).stack_obj }

    #[inline]
    pub unsafe fn jmpbuf(this: *mut Self) -> *mut JumpBuffer { &raw mut (*this).jmpbuf }

    #[inline]
    pub unsafe fn contains(this: *const Self, addr: usize) -> bool {
        if !(*this).owned {
            return (*this).limit as usize <= addr && addr <= Self::base(this);
        }
        let mut segment = (*this).first_segment;
        while !segment.is_null() {
            if (*segment).limit as usize <= addr && addr <= StackMemoryStackSegment::base(segment) {
                return true;
            }
            if segment == (*this).active_segment {
                break;
            }
            segment = (*segment).next_segment;
        }
        false
    }

    #[inline]
    pub unsafe fn id(this: *mut Self) -> i32 { (*this).id }

    #[inline]
    pub unsafe fn is_active(this: *mut Self) -> bool { matches!((*this).jmpbuf.state, StackState::Active) }

    #[inline]
    pub unsafe fn set_index(this: *mut Self, index: usize) { (*this).index = index; }

    #[inline]
    pub unsafe fn index(this: *mut Self) -> usize { (*this).index }

    #[inline]
    pub unsafe fn allocated_size(this: *mut Self) -> usize {
        let mut size: usize = 0;
        let mut segment = (*this).first_segment;
        while !segment.is_null() {
            size = size.wrapping_add((*segment).size);
            segment = (*segment).next_segment;
        }
        size
    }

    /// We record the fp of the segment's parent frame (relocated to just below the
    /// return slots) to facilitate shrinking the current segment on return.
    #[inline]
    pub unsafe fn parent_frame_fp(this: *const Self) -> usize { (*(*this).active_segment).parent_frame_fp }

    #[inline]
    pub unsafe fn set_contains_only_old_pointers(this: *mut Self, value: bool) {
        (*this).contains_only_old_pointers = value;
    }
}

impl StackSwitchInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { source_fp: NULL_ADDRESS, target_sp: NULL_ADDRESS } }
}

impl StackMemory {
    #[inline]
    pub unsafe fn stack_switch_info(this: *const Self) -> *const StackSwitchInfo {
        &raw const (*this).stack_switch_info
    }

    #[inline]
    pub unsafe fn set_stack_switch_info(this: *mut Self, fp: usize, sp: usize) {
        (*this).stack_switch_info = StackSwitchInfo { source_fp: fp, target_sp: sp };
    }

    #[inline]
    pub unsafe fn clear_stack_switch_info(this: *mut Self) { (*this).stack_switch_info.source_fp = NULL_ADDRESS; }

    #[inline]
    pub unsafe fn set_func_ref(this: *mut Self, func_ref: Tagged<WasmFuncRef>) { (*this).func_ref = func_ref; }

    #[inline]
    pub unsafe fn func_ref_offset() -> i32 { offset_of!(Self, func_ref) as i32 }

    #[inline]
    pub unsafe fn js_growable_stack_limit_margin_kb() -> i32 {
        if !(*V8_FLAGS.p()).wasm_growable_stacks.to_bool() {
            return 40;
        }
        // The limiting factor for this margin is the stack space used by outgoing
        // stack parameters in wasm. They can take up to 16KB (1000 simd
        // parameters, minus register parameters) and are not taken into account
        // by stack checks.
        // TODO(42204615): look into changing the stack check to take outgoing
        // stack parameters into account.
        const { assert!(V8_MAX_WASM_FUNCTION_PARAMS == 1000) };
        20
    }

    #[inline]
    pub unsafe fn stack_switch_source_fp_offset() -> u32 {
        (offset_of!(Self, stack_switch_info) + offset_of!(StackSwitchInfo, source_fp)) as u32
    }

    #[inline]
    pub unsafe fn stack_switch_target_sp_offset() -> u32 {
        (offset_of!(Self, stack_switch_info) + offset_of!(StackSwitchInfo, target_sp)) as u32
    }

    #[inline]
    pub unsafe fn current_continuation_offset() -> u32 { offset_of!(Self, current_cont) as u32 }

    #[inline]
    pub unsafe fn signature_id_offset() -> u32 { offset_of!(Self, signature_id) as u32 }

    #[inline]
    pub unsafe fn set_signature_id(this: *mut Self, id: CanonicalTypeIndex) { (*this).signature_id = id; }

    #[inline]
    pub unsafe fn wasm_code_offset() -> u32 { offset_of!(Self, wasm_code) as u32 }

    #[inline]
    pub unsafe fn wasm_code(this: *const Self) -> *mut WasmCode { (*this).wasm_code }

    #[inline]
    pub unsafe fn set_wasm_code(this: *mut Self, code: *mut WasmCode) { (*this).wasm_code = code; }

    #[inline]
    pub unsafe fn arg_buffer_offset() -> u32 { offset_of!(Self, arg_buffer) as u32 }

    #[inline]
    pub unsafe fn set_arg_buffer(this: *mut Self, addr: usize) { (*this).arg_buffer = addr; }

    #[inline]
    pub unsafe fn set_param_types(this: *mut Self, types: ConstVector<CanonicalValueType>) {
        (*this).param_types = types;
    }

    #[inline]
    pub unsafe fn bind_arguments(this: *mut Self, count: i32) {
        (*this).num_bound_args = (*this).num_bound_args.wrapping_add(count);
    }

    #[inline]
    pub unsafe fn clear_bound_args(this: *mut Self) {
        (*this).param_types = ConstVector::<CanonicalValueType>::new();
        (*this).arg_buffer = NULL_ADDRESS;
        (*this).num_bound_args = 0;
    }

    #[inline]
    pub unsafe fn central_stack_sp(this: *const Self) -> usize { (*this).central_stack_sp }

    #[inline]
    pub unsafe fn set_central_stack_sp(this: *mut Self, sp: usize) { (*this).central_stack_sp = sp; }

    #[inline]
    pub unsafe fn has_frames(this: *const Self) -> bool {
        !((matches!((*this).jmpbuf.state, StackState::Suspended) && (*this).jmpbuf.fp == NULL_ADDRESS)
            || matches!((*this).jmpbuf.state, StackState::Retired))
    }
}

pub const STACK_SP_OFFSET: i32 = 40;

pub const STACK_FP_OFFSET: i32 = 48;

pub const STACK_PC_OFFSET: i32 = 56;

pub const STACK_PARENT_OFFSET: i32 = 72;

/// A pool of "finished" stacks, i.e. stacks whose last frame have returned and
/// whose memory can be reused for new suspendable computations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackPool {
    pub freelist: VectorStackMemory,
    pub size: usize,
}

impl StackPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { freelist: VectorStackMemory::new(), size: 0 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStackMemory::destroy_14(&raw mut (*this).freelist); }
}

pub trait IterateWasmFxArgBuffer: Sized {
    unsafe fn iterate_wasm_fx_arg_buffer(types: Self, callback: FunctionRef_10) -> i32;
}

pub unsafe fn iterate_wasm_fx_arg_buffer_canonical_value_type(
    types: ConstVector<CanonicalValueType>,
    callback: FunctionRef_10,
) -> i32 {
    let mut offset: i32 = 0;
    // There can be an unknown number of bound arguments for a given cont target.
    // So we place the arguments from right to left in the buffer so that their
    // offsets only depend on the remaining unbound arguments.
    let mut i = (types.size() as i32).wrapping_sub(1);
    while i >= 0 {
        let param_size = (*types.index(i as usize)).base.value_kind_full_size();
        offset = round_up_x_i32(offset, param_size as isize);
        callback.call_usize(i as usize, offset);
        offset = offset.wrapping_add(param_size);
        i -= 1;
    }
    offset
}

pub unsafe fn iterate_wasm_fx_arg_buffer_value_type(types: ConstVector<ValueType>, callback: FunctionRef_10) -> i32 {
    let mut offset: i32 = 0;
    // There can be an unknown number of bound arguments for a given cont target.
    // So we place the arguments from right to left in the buffer so that their
    // offsets only depend on the remaining unbound arguments.
    let mut i = (types.size() as i32).wrapping_sub(1);
    while i >= 0 {
        let param_size = (*types.index(i as usize)).base.value_kind_full_size();
        offset = round_up_x_i32(offset, param_size as isize);
        callback.call_usize(i as usize, offset);
        offset = offset.wrapping_add(param_size);
        i -= 1;
    }
    offset
}

impl IterateWasmFxArgBuffer for ConstVector<CanonicalValueType> {
    #[inline(always)]
    unsafe fn iterate_wasm_fx_arg_buffer(types: Self, callback: FunctionRef_10) -> i32 {
        iterate_wasm_fx_arg_buffer_canonical_value_type(types, callback)
    }
}

impl IterateWasmFxArgBuffer for ConstVector<ValueType> {
    #[inline(always)]
    unsafe fn iterate_wasm_fx_arg_buffer(types: Self, callback: FunctionRef_10) -> i32 {
        iterate_wasm_fx_arg_buffer_value_type(types, callback)
    }
}

pub unsafe fn get_buffer_size_and_alignment_for<T: Copy>(mut types: ConstVector<T>) -> pair<i32, i32>
where
    ConstVector<T>: IterateWasmFxArgBuffer,
    FunctionRef_19: New<*const GetBufferSizeAndAlignmentForClosure<T>, *const GetBufferSizeAndAlignmentForClosure<T>>,
{
    let mut alignment = SYSTEM_POINTER_SIZE;
    let size = <ConstVector<T> as IterateWasmFxArgBuffer>::iterate_wasm_fx_arg_buffer(
        types,
        FunctionRef_10::new::<GetBufferSizeAndAlignmentForClosure<T>>(&GetBufferSizeAndAlignmentForClosure::<T> {
            alignment: &raw mut alignment,
            types: &raw mut types,
        }),
    );
    pair::with_u1(size, alignment)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetBufferSizeAndAlignmentForClosure<T> {
    pub alignment: *mut i32,
    pub types: *mut ConstVector<T>,
}

impl GetBufferSizeAndAlignmentForClosure<CanonicalValueType> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        *(*this).alignment = (*(*this).alignment).max((*(*(*this).types).index(index)).base.value_kind_full_size());
    }
}

impl GetBufferSizeAndAlignmentForClosure<ValueType> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        *(*this).alignment = (*(*this).alignment).max((*(*(*this).types).index(index)).base.value_kind_full_size());
    }
}

impl Call<usize, i32> for GetBufferSizeAndAlignmentForClosure<CanonicalValueType> {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: usize, offset: i32) {
        GetBufferSizeAndAlignmentForClosure::<CanonicalValueType>::call(this, index, offset)
    }
}

impl Call<usize, i32> for GetBufferSizeAndAlignmentForClosure<ValueType> {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: usize, offset: i32) {
        GetBufferSizeAndAlignmentForClosure::<ValueType>::call(this, index, offset)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPointerTrackingVisitor {
    pub base: RootVisitor,
    pub found_young: bool,
}

impl YoungPointerTrackingVisitor {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(), found_young: false };
        this.base.vptr = &raw const YOUNG_POINTER_TRACKING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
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
        if (*this).found_young {
            return;
        }
        let mut slot = start;
        while slot.base.lt(end.base) {
            let obj = slot.deref();
            // Stack slots only hold strong references or Smis; weak references
            // cannot appear on the execution stack.
            if (obj.base.ptr() as u32 as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize
                && HeapLayout::in_young_generation(obj)
            {
                (*this).found_young = true;
                return;
            }
            SlotBaseFullObjectSlot::inc_2(&raw mut slot.base);
        }
    }

    #[inline]
    pub unsafe fn found_young(this: *const Self) -> bool { (*this).found_young }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPointerTrackingVisitorVtable {
    pub destroy: unsafe fn(*mut YoungPointerTrackingVisitor),
    pub delete: unsafe fn(*mut YoungPointerTrackingVisitor),
    pub visit_root_pointers: unsafe fn(*mut YoungPointerTrackingVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut YoungPointerTrackingVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut YoungPointerTrackingVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut YoungPointerTrackingVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut YoungPointerTrackingVisitor, u32),
    pub collector: unsafe fn(*const YoungPointerTrackingVisitor) -> i32,
}

pub static YOUNG_POINTER_TRACKING_VISITOR_VTABLE: rt::Const<(rt::VTable<YoungPointerTrackingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: YoungPointerTrackingVisitorVtable {
            destroy: YoungPointerTrackingVisitor::destroy,
            delete: |p0| unsafe {
                YoungPointerTrackingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                YoungPointerTrackingVisitor::visit_root_pointers(
                    p0,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::root(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::root(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::sync_tag(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

impl StackMemory {
    /// Returns a non-owning view of the central stack. This may be
    /// the simulator's stack when running on the simulator.
    pub unsafe fn get_central_stack_view(isolate: *mut Isolate) -> *mut Self {
        let view = SimulatorStack::get_central_stack_view(isolate);
        let p = Malloced::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct_with_limit(p, view.begin(), view.size());
        p
    }

    pub unsafe fn update_central_stack_limit(this: *mut Self, isolate: *mut Isolate) {
        let view = SimulatorStack::get_central_stack_view(isolate);
        (*this).limit = view.begin();
        (*this).size = view.size();
    }

    pub unsafe fn destroy(this: *mut Self) {
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
            print_f(c"Delete stack #%d\n".as_ptr(), rt::va!((*this).id));
        }
        let mut segment = (*this).first_segment;
        while !segment.is_null() {
            let next_segment = (*segment).next_segment;
            if !segment.is_null() {
                StackMemoryStackSegment::destroy(segment);
                rt::operator_delete(segment as *mut rt::c_void);
            }
            segment = next_segment;
        }
    }
}

impl Destroy for StackMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StackMemory::destroy(this) }
}

impl StackMemory {
    pub unsafe fn limit(this: *const Self) -> usize {
        (if !(*this).active_segment.is_null() { (*(*this).active_segment).limit } else { (*this).limit }) as usize
    }

    pub unsafe fn jslimit(this: *const Self) -> *mut rt::c_void {
        (if !(*this).active_segment.is_null() { (*(*this).active_segment).limit } else { (*this).limit })
            .offset(if (*this).owned { Self::js_growable_stack_limit_margin_kb().wrapping_mul(KB) } else { 40 * KB }
                as isize) as *mut rt::c_void
    }

    /// This constructor allocates a new stack segment.
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ManagedResource) = ManagedResource::new();
        (*this).owned = true;
        (*this).jmpbuf = JumpBuffer::new();
        (*this).central_stack_sp = NULL_ADDRESS;
        (*this).stack_switch_info = StackSwitchInfo::new();
        (*this).first_segment = std::ptr::null_mut::<StackMemoryStackSegment>();
        (*this).active_segment = std::ptr::null_mut::<StackMemoryStackSegment>();
        (*this).current_cont = <Tagged<WasmContinuationObject>>::new();
        (*this).func_ref = <Tagged<WasmFuncRef>>::new();
        (*this).stack_obj = <Tagged<WasmStackObject>>::new();
        (*this).param_types = ConstVector::<CanonicalValueType>::new();
        (*this).arg_buffer = NULL_ADDRESS;
        (*this).num_bound_args = 0;
        (*this).signature_id = CanonicalTypeIndex { base: TypeIndex { index: INVALID_CANONICAL_INDEX } };
        (*this).wasm_code = std::ptr::null_mut::<WasmCode>();
        (*this).contains_only_old_pointers = false;
        (*this).id = AtomicBaseTrue::<i32>::fetch_add(NEXT_ID.p() as *mut AtomicBaseTrue<i32>, 1, MEMORY_ORDER_SEQ_CST);
        let js_stack_size_kb = (*V8_FLAGS.p()).wasm_stack_switching_stack_size.to_i32() as usize;
        // v8_flags.stack_size is a size of the central stack and maximum
        // size of a secondary stack to grow.
        let size_limit = (*V8_FLAGS.p()).stack_size.to_i32() as usize;
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
        let initial_size = size_limit
            .min(js_stack_size_kb.wrapping_add(Self::js_growable_stack_limit_margin_kb() as usize))
            .wrapping_mul(KB as usize);
        let p = rt::operator_new(size_of::<StackMemoryStackSegment>()) as *mut StackMemoryStackSegment;
        StackMemoryStackSegment::construct(p, rt::div(round_up_usize(initial_size, page_size as isize), page_size));
        (*this).first_segment = p;
        (*this).active_segment = (*this).first_segment;
        (*this).size = (*(*this).first_segment).size;
        (*this).limit = (*(*this).first_segment).limit;
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
            print_f(
                c"Allocate stack #%d (limit: %p, base: %p, size: %zu)\n".as_ptr(),
                rt::va!((*this).id, (*this).limit, (*this).limit.add((*this).size), (*this).size),
            );
        }
    }
}

pub static NEXT_ID: rt::Global<AtomicI32> = rt::Global::new(AtomicI32 {
    base: AtomicBaseTrue::<i32> {
        base: AtomicBaseI32 {
            __a: CxxAtomicImplI32 {
                base: __cxx_atomic_base_impl::<i32> { __a_value: 1 },
                _of: std::marker::PhantomData,
            },
            _of: std::marker::PhantomData,
        },
    },
    _of: std::marker::PhantomData,
});

impl StackMemory {
    /// Overload to represent a view of the libc stack.
    pub unsafe fn construct_with_limit(this: *mut Self, limit: *mut u8, size: usize) {
        *(this as *mut ManagedResource) = ManagedResource::new();
        (*this).limit = limit;
        (*this).size = size;
        (*this).owned = false;
        (*this).jmpbuf = JumpBuffer::new();
        (*this).central_stack_sp = NULL_ADDRESS;
        (*this).stack_switch_info = StackSwitchInfo::new();
        (*this).first_segment = std::ptr::null_mut::<StackMemoryStackSegment>();
        (*this).active_segment = std::ptr::null_mut::<StackMemoryStackSegment>();
        (*this).current_cont = <Tagged<WasmContinuationObject>>::new();
        (*this).func_ref = <Tagged<WasmFuncRef>>::new();
        (*this).stack_obj = <Tagged<WasmStackObject>>::new();
        (*this).param_types = ConstVector::<CanonicalValueType>::new();
        (*this).arg_buffer = NULL_ADDRESS;
        (*this).num_bound_args = 0;
        (*this).signature_id = CanonicalTypeIndex { base: TypeIndex { index: INVALID_CANONICAL_INDEX } };
        (*this).wasm_code = std::ptr::null_mut::<WasmCode>();
        (*this).contains_only_old_pointers = false;
        (*this).id = 0;
    }
}

impl StackMemoryStackSegment {
    pub unsafe fn construct(this: *mut Self, pages: usize) {
        (*this).next_segment = std::ptr::null_mut::<Self>();
        (*this).prev_segment = std::ptr::null_mut::<Self>();
        (*this).parent_frame_fp = 0;
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
        (*this).size = pages.wrapping_mul(page_size);
        // Reserve one guard page before and after the stack memory.
        (*this).limit = ((**(allocator as *const *const PageAllocatorVtable)).allocate_pages)(
            allocator,
            std::ptr::null_mut::<rt::c_void>(),
            (*this).size.wrapping_add(2usize.wrapping_mul(page_size)),
            ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator),
            PageAllocatorPermission::NoAccess as u32,
        ) as *mut u8;
        if (*this).limit.is_null()
            || !set_permissions_void(
                allocator,
                (*this).limit.add(page_size) as *mut rt::c_void,
                (*this).size,
                PageAllocatorPermission::ReadWrite,
            )
        {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"StackMemory::StackSegment::StackSegment".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        (*this).limit = (*this).limit.add(page_size);
    }

    pub unsafe fn destroy(this: *mut Self) {
        let allocator = get_platform_page_allocator();
        let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
        if !((**(allocator as *const *const PageAllocatorVtable)).decommit_pages)(
            allocator,
            (*this).limit.offset((page_size as isize).wrapping_neg()) as *mut rt::c_void,
            (*this).size.wrapping_add(2usize.wrapping_mul(page_size)),
        ) {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Decommit stack memory".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
    }
}

impl StackMemory {
    pub unsafe fn iterate_wasm_fx_roots(this: *mut Self, v: *mut RootVisitor) {
        if !(*V8_FLAGS.p()).wasm_wasmfx.to_bool() {
            return;
        }
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_ptr(&raw mut (*this).current_cont as usize)),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_ptr(&raw mut (*this).func_ref as usize)),
        );
        ((**(v as *const *const RootVisitorVtable)).visit_root_pointer)(
            v,
            Root::StackRoots as i32,
            std::ptr::null::<i8>(),
            rt::same_bytes(FullObjectSlot::with_ptr(&raw mut (*this).stack_obj as usize)),
        );
        iterate_wasm_fx_arg_buffer_canonical_value_type(
            (*this).param_types,
            FunctionRef_10::new::<IterateWasmFXRootsClosure>(&IterateWasmFXRootsClosure { this_: this, v }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterateWasmFXRootsClosure {
    pub this_: *mut StackMemory,
    pub v: *mut RootVisitor,
}

impl IterateWasmFXRootsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        if (index as i32) < (*(*this).this_).num_bound_args
            && (*(*(*this).this_).param_types.index(index)).base.is_ref()
        {
            ((**((*this).v as *const *const RootVisitorVtable)).visit_root_pointer)(
                (*this).v,
                Root::StackRoots as i32,
                c"wasm cont ref bound argument".as_ptr(),
                rt::same_bytes(FullObjectSlot::with_ptr((*(*this).this_).arg_buffer.wrapping_add(offset as usize))),
            );
        }
    }
}

impl Call<usize, i32> for IterateWasmFXRootsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: usize, offset: i32) {
        IterateWasmFXRootsClosure::call(this, index, offset)
    }
}

impl StackMemory {
    pub unsafe fn iterate(this: *mut Self, v: *mut RootVisitor, isolate: *mut Isolate, thread: *mut ThreadLocalTop) {
        if Self::is_active(this) {
            rt::local!(
                it = StackFrameIterator::construct_with_t_and_first_stack_only(
                    isolate,
                    thread,
                    FirstStackOnly { _empty: 0 }
                )
            );
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let object = StackFrameIterator::frame(it) as *const StackFrame;
                ((**(object as *const *const StackFrameVtable)).iterate)(object, v);
                StackFrameIterator::advance(it);
            }
            Self::iterate_wasm_fx_roots(this, v);
        } else if Heap::is_young_generation_collector(GarbageCollector::garbage_collector(((**(v
            as *const *const RootVisitorVtable))
            .collector)(v)))
        {
            if (*this).contains_only_old_pointers {
                return;
            }
            let mut tracking_visitor = YoungPointerTrackingVisitor::new();
            rt::local!(it = StackFrameIterator::construct_with_stack(isolate, this));
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let object = StackFrameIterator::frame(it) as *const StackFrame;
                ((**(object as *const *const StackFrameVtable)).iterate)(object, v);
                let object_2 = StackFrameIterator::frame(it) as *const StackFrame;
                ((**(object_2 as *const *const StackFrameVtable)).iterate)(
                    object_2,
                    &raw mut tracking_visitor as *mut RootVisitor,
                );
                StackFrameIterator::advance(it);
            }
            Self::iterate_wasm_fx_roots(this, v);
            Self::iterate_wasm_fx_roots(this, &raw mut tracking_visitor as *mut RootVisitor);
            (*this).contains_only_old_pointers = !YoungPointerTrackingVisitor::found_young(&raw const tracking_visitor);
        } else {
            rt::local!(it = StackFrameIterator::construct_with_stack(isolate, this));
            while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
                let object = StackFrameIterator::frame(it) as *const StackFrame;
                ((**(object as *const *const StackFrameVtable)).iterate)(object, v);
                StackFrameIterator::advance(it);
            }
            Self::iterate_wasm_fx_roots(this, v);
            // Non-GC passes (e.g. Heap::verify under --verify-heap) also use
            // non-young-generation visitors. Only set contains_only_old_pointers to
            // true during an actual Major GC (Mark-Compact), after which the young
            // generation is guaranteed to be empty.
            if matches!(Heap::gc_state(Isolate::heap(isolate)), HeapState::MARK_COMPACT) {
                (*this).contains_only_old_pointers = true;
            }
        }
    }

    pub unsafe fn grow(this: *mut Self, parent_frame_fp: usize, mut min_size: usize) -> bool {
        while !(*(*this).active_segment).next_segment.is_null()
            && (*(*(*this).active_segment).next_segment).size < min_size
        {
            // If the next segment is too small to fit the evicted frame, remove it.
            let to_delete = (*(*this).active_segment).next_segment;
            (*(*this).active_segment).next_segment = (*(*(*this).active_segment).next_segment).next_segment;
            if !(*(*this).active_segment).next_segment.is_null() {
                (*(*(*this).active_segment).next_segment).prev_segment = (*this).active_segment;
            }
            if !to_delete.is_null() {
                StackMemoryStackSegment::destroy(to_delete);
                rt::operator_delete(to_delete as *mut rt::c_void);
            }
        }
        if !(*(*this).active_segment).next_segment.is_null() {
            (*this).active_segment = (*(*this).active_segment).next_segment;
        } else {
            let allocator = get_platform_page_allocator();
            let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
            let size_limit =
                round_up_x_i32((*V8_FLAGS.p()).stack_size.to_i32().wrapping_mul(KB), page_size as isize) as usize;
            let room_to_grow = round_down_usize(size_limit.wrapping_sub((*this).size), page_size as isize);
            min_size = round_up_usize(min_size, page_size as isize);
            if room_to_grow < min_size {
                if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
                    print_f(c"Stack #%d reached the grow limit %zu bytes\n".as_ptr(), rt::va!((*this).id, size_limit));
                }
                return false;
            }
            let new_size = *clamp::<usize>(
                &2usize.wrapping_mul((*(*this).active_segment).size),
                &raw const min_size,
                &raw const room_to_grow,
            );
            let new_segment = rt::operator_new(size_of::<StackMemoryStackSegment>()) as *mut StackMemoryStackSegment;
            StackMemoryStackSegment::construct(new_segment, rt::div(new_size, page_size));
            (*new_segment).prev_segment = (*this).active_segment;
            (*(*this).active_segment).next_segment = new_segment;
            (*this).active_segment = new_segment;
        }
        (*(*this).active_segment).parent_frame_fp = parent_frame_fp;
        (*this).size = (*this).size.wrapping_add((*(*this).active_segment).size);
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
            print_f(
                c"Grow stack #%d by %zu bytes (limit: %p, base: %p)\n".as_ptr(),
                rt::va!(
                    (*this).id,
                    (*(*this).active_segment).size,
                    (*(*this).active_segment).limit,
                    (*(*this).active_segment).limit.add((*(*this).active_segment).size)
                ),
            );
        }
        true
    }

    pub unsafe fn shrink(this: *mut Self) -> usize {
        let parent_frame_fp = (*(*this).active_segment).parent_frame_fp;
        (*this).size = (*this).size.wrapping_sub((*(*this).active_segment).size);
        (*(*this).active_segment).parent_frame_fp = 0;
        (*this).active_segment = (*(*this).active_segment).prev_segment;
        if FlagValues::TRACE_WASM_STACK_SWITCHING.to_bool() {
            print_f(
                c"Shrink stack #%d (limit: %p, base: %p)\n".as_ptr(),
                rt::va!(
                    (*this).id,
                    (*(*this).active_segment).limit,
                    (*(*this).active_segment).limit.add((*(*this).active_segment).size)
                ),
            );
        }
        parent_frame_fp
    }

    pub unsafe fn shrink_to(this: *mut Self, stack_address: usize) {
        while !(*this).active_segment.is_null() {
            if stack_address <= StackMemoryStackSegment::base((*this).active_segment)
                && stack_address >= (*(*this).active_segment).limit as usize
            {
                return;
            }
            Self::shrink(this);
        }
        unreachable!()
    }

    pub unsafe fn reset(this: *mut Self) {
        (*this).active_segment = (*this).first_segment;
        (*this).size = (*(*this).active_segment).size;
        Self::clear_stack_switch_info(this);
        (*this).current_cont = <Tagged<WasmContinuationObject>>::new();
        (*this).stack_obj = <Tagged<WasmStackObject>>::new();
        (*this).func_ref = <Tagged<WasmFuncRef>>::new();
        (*this).arg_buffer = NULL_ADDRESS;
        (*this).num_bound_args = 0;
        (*this).param_types = ConstVector::<CanonicalValueType>::new();
        (*this).signature_id = CanonicalTypeIndex { base: TypeIndex { index: INVALID_CANONICAL_INDEX } };
        (*this).wasm_code = std::ptr::null_mut::<WasmCode>();
        (*this).contains_only_old_pointers = false;
    }

    pub unsafe fn is_valid_continuation(this: *mut Self, cont: Tagged<WasmContinuationObject>) -> bool {
        (*this).current_cont.base.base.eq(cont.base.base)
    }
}

impl StackPool {
    /// Gets a stack from the free list if one exists, else allocates it.
    pub unsafe fn get_or_allocate(this: *mut Self) -> UniquePtrStackMemory {
        while (*V8_FLAGS.p()).wasm_stack_pool_capacity_mb.to_i32() >= 0
            && (*this).size > ((*V8_FLAGS.p()).wasm_stack_pool_capacity_mb.to_i32() as usize).wrapping_mul(MB as usize)
        {
            (*this).size = (*this).size.wrapping_sub(StackMemory::allocated_size(
                (*VectorStackMemory::back(&raw mut (*this).freelist)).arrow(),
            ));
            VectorStackMemory::pop_back_stack_memory(&raw mut (*this).freelist);
        }
        let mut stack = UniquePtrStackMemory::new();
        let _stack = rt::guard(&raw mut stack);
        if VectorStackMemory::empty(&raw const (*this).freelist) {
            UniquePtrStackMemory::assign_move_unique_ptr_move_4::<Malloced>(
                &raw mut stack,
                &mut rt::scoped(StackMemory::make()).0,
            );
        } else {
            UniquePtrStackMemory::assign_move_unique_ptr_move_4::<Malloced>(
                &raw mut stack,
                VectorStackMemory::back(&raw mut (*this).freelist),
            );
            VectorStackMemory::pop_back_stack_memory(&raw mut (*this).freelist);
            (*this).size = (*this).size.wrapping_sub(StackMemory::allocated_size(stack.arrow()));
        }
        core::mem::forget(_stack);
        stack
    }

    /// Adds a finished stack to the free list.
    pub unsafe fn add(this: *mut Self, mut stack: UniquePtrStackMemory) {
        let _stack = rt::guard(&raw mut stack);
        // Add the stack to the pool regardless of MAX_SIZE, because the stack might
        // still be in use by the unwinder.
        // Shrink the freelist lazily when we get the next stack instead.
        (*this).size = (*this).size.wrapping_add(StackMemory::allocated_size(stack.arrow()));
        StackMemory::reset(stack.arrow());
        VectorStackMemory::push_back_move(&raw mut (*this).freelist, &raw mut stack);
    }

    /// Decommit the stack memories and empty the freelist.
    pub unsafe fn release_finished_stacks(this: *mut Self) {
        (*this).size = 0;
        VectorStackMemory::clear_13(&raw mut (*this).freelist);
    }

    pub unsafe fn size(this: *const Self) -> usize {
        VectorStackMemory::size(&raw const (*this).freelist)
            .wrapping_mul(size_of::<UniquePtrStackMemory>())
            .wrapping_add((*this).size)
    }
}

impl StackMemory {
    pub unsafe fn get_parent_segment_old_fp(this: *const Self, child_fp: usize) -> usize {
        let mut segment = (*this).active_segment;
        while !segment.is_null() {
            if (*segment).limit as usize <= child_fp && child_fp <= StackMemoryStackSegment::base(segment) {
                return (*segment).parent_frame_fp;
            }
            segment = (*segment).prev_segment;
        }
        0
    }
}
